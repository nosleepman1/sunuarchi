use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::Deserialize;

use crate::agents::db_engineer::validate_or_autofix_sql;
use crate::agents::json_extract::extract_json_object;
use crate::agents::ops_manager::{enrich_sprints_and_endpoints, estimate_project_fcfa};
use crate::diagrams::generate_all_artifacts;
use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmBackend, LlmRequest, ProviderInfo, ProviderKind};
use crate::model::{AgentStepLog, AnalysisBundle, ProjectModel};
use crate::prompt_loader::{PromptLoader, DEFAULT_ARCHITECT_PROMPT, DEFAULT_ORCHESTRATOR_PROMPT};
use crate::storage::{LocalStore, ProjectRecord};

#[derive(Debug, Deserialize)]
struct OrchestratorDecision {
    in_scope: bool,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    refined_brief: String,
    #[serde(default)]
    clarification_questions: Vec<String>,
}

/// Moteur principal de SunuArchi : coordonne les 4 agents spécialisés, la sandbox SQLite,
/// les générateurs déterministes de diagrammes et la sauvegarde persistante locale.
pub struct SunuArchiEngine {
    llm: Arc<dyn LlmBackend>,
    loader: PromptLoader,
    store: Arc<Mutex<LocalStore>>,
}

impl SunuArchiEngine {
    pub fn new(llm: Arc<dyn LlmBackend>, loader: PromptLoader, store: LocalStore) -> Self {
        Self {
            llm,
            loader,
            store: Arc::new(Mutex::new(store)),
        }
    }

    pub fn available_providers(&self) -> Vec<ProviderInfo> {
        self.llm.available_providers()
    }

    pub fn list_projects(&self) -> CoreResult<Vec<ProjectRecord>> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.list_projects()
    }

    /// Retourne les artefacts versionnés sauvegardés en local pour un projet donné.
    pub fn get_project_artifacts(
        &self,
        project_id: &str,
    ) -> CoreResult<Vec<crate::storage::ArtifactRecord>> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.get_artifacts(project_id)
    }

    /// Retourne la liste des tâches Agile sauvegardées en local pour un projet donné.
    pub fn list_project_tasks(
        &self,
        project_id: &str,
    ) -> CoreResult<Vec<crate::storage::TaskRecord>> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.list_tasks(project_id)
    }

    /// Exécute la chaîne complète des 4 agents sur un besoin exprimé librement.
    pub async fn run_analysis(
        &self,
        raw_need: &str,
        preferred_provider: Option<ProviderKind>,
    ) -> CoreResult<AnalysisBundle> {
        let trimmed_need = raw_need.trim();
        if trimmed_need.len() < 8 {
            return Err(CoreError::InvalidInput(
                "Décrivez votre besoin logiciel en au moins une phrase claire.".to_string(),
            ));
        }

        let mut step_logs: Vec<AgentStepLog> = Vec::new();

        // === ÉTAPE 1 : Agent Orchestrateur (garde-fou + cadrage) ===
        let orch_start = Instant::now();
        let orch_prompt = self
            .loader
            .load_prompt("01_orchestrateur.md", DEFAULT_ORCHESTRATOR_PROMPT);
        let orch_resp = self
            .llm
            .complete(&LlmRequest {
                system_prompt: orch_prompt,
                user_prompt: format!("Besoin utilisateur :\n{trimmed_need}"),
                preferred_provider,
                temperature: 0.1,
            })
            .await?;

        let decision = parse_orchestrator_decision(&orch_resp.content, trimmed_need);
        step_logs.push(AgentStepLog {
            agent: "Orchestrateur".to_string(),
            tool: "scope_guard".to_string(),
            status: if decision.in_scope { "ok" } else { "blocked" }.to_string(),
            duration_ms: orch_start.elapsed().as_millis() as u64,
            detail: format!("Fournisseur : {} ({})", orch_resp.provider, orch_resp.model),
        });

        if !decision.in_scope {
            let msg = if decision.reason.is_empty() {
                "SunuArchi est spécialisé en Génie Logiciel (analyse, Merise/UML, SQL, sprints)."
                    .to_string()
            } else {
                decision.reason
            };
            return Err(CoreError::OutOfScope(msg));
        }

        let brief = if decision.refined_brief.trim().is_empty() {
            trimmed_need.to_string()
        } else {
            decision.refined_brief
        };

        // === ÉTAPE 2 : Agent Architecte GL (Modèle JSON unique) ===
        let (mut model, arch_provider, arch_log) =
            self.run_architect_agent(&brief, preferred_provider).await?;
        step_logs.push(arch_log);

        for q in decision.clarification_questions {
            if !model.clarification_questions.contains(&q) {
                model.clarification_questions.push(q);
            }
        }

        // === ÉTAPE 3 : Agent Gestion & Ops (Sprints + Chiffrage FCFA déterministe) ===
        let ops_start = Instant::now();
        enrich_sprints_and_endpoints(&mut model);
        let estimate = estimate_project_fcfa(&model);
        step_logs.push(AgentStepLog {
            agent: "Gestion & Ops".to_string(),
            tool: "fcfa_estimator".to_string(),
            status: "ok".to_string(),
            duration_ms: ops_start.elapsed().as_millis() as u64,
            detail: format!(
                "{} sprints · {}h ({} – {} FCFA)",
                model.sprints.len(),
                estimate.total_hours,
                estimate.min_fcfa,
                estimate.max_fcfa
            ),
        });

        // === ÉTAPE 4 : Génération déterministe Multi-Diagrammes ===
        let diag_start = Instant::now();
        let mut artifacts = generate_all_artifacts(&model);
        step_logs.push(AgentStepLog {
            agent: "Architecte GL".to_string(),
            tool: "diagram_generators".to_string(),
            status: "ok".to_string(),
            duration_ms: diag_start.elapsed().as_millis() as u64,
            detail: format!(
                "MCD SVG, Mermaid (4 vues), PlantUML (.puml), StarUML (.mdj) générés ({} entités)",
                model.entities.len()
            ),
        });

        // === ÉTAPE 5 : Agent Ingénieur BDD (Exécution SQLite + Auto-correction) ===
        let (final_ddl, sql_report, db_logs) = validate_or_autofix_sql(
            self.llm.as_ref(),
            &self.loader,
            preferred_provider,
            &artifacts.sql_ddl,
            &artifacts.sql_seed,
            3,
        )
        .await?;
        artifacts.sql_ddl = final_ddl;
        step_logs.extend(db_logs);

        // === ÉTAPE 6 : Sauvegarde locale persistante SQLite ===
        let model_json = serde_json::to_string_pretty(&model)?;
        let (project_id, session_id) = {
            let guard = self
                .store
                .lock()
                .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
            let project = guard.create_project(
                &model.name,
                &model.summary,
                &model.domain,
                estimate.min_fcfa,
                estimate.max_fcfa,
            )?;
            let session = guard.create_session(
                &project.id,
                &format!("Analyse — {}", model.name),
                &arch_provider,
            )?;
            guard.append_message(&session.id, "user", "", trimmed_need)?;
            guard.append_message(&session.id, "assistant", "Architecte GL", &model.summary)?;
            guard.save_generated_artifacts(
                &project.id,
                &model_json,
                &artifacts,
                sql_report.valid,
            )?;
            guard.save_sprints(&project.id, &model.sprints)?;
            guard.append_tool_logs(&session.id, &step_logs)?;
            (project.id, session.id)
        };

        Ok(AnalysisBundle {
            project_id,
            session_id,
            provider_used: arch_provider,
            model,
            artifacts,
            sql_report,
            estimate,
            step_logs,
        })
    }

    async fn run_architect_agent(
        &self,
        brief: &str,
        preferred_provider: Option<ProviderKind>,
    ) -> CoreResult<(ProjectModel, String, AgentStepLog)> {
        let started = Instant::now();
        let base_prompt = self
            .loader
            .load_prompt("02_architecte_gl.md", DEFAULT_ARCHITECT_PROMPT);
        let knowledge = self.loader.load_knowledge(&[
            "regles_merise_isi.md",
            "regles_uml.md",
            "bareme_projets_senegal.md",
        ]);
        let system_prompt = if knowledge.is_empty() {
            base_prompt
        } else {
            format!("{base_prompt}\n\n{knowledge}")
        };

        let mut last_error = String::new();
        for attempt in 1..=2_u32 {
            let user_prompt = if attempt == 1 {
                format!("Conçois l'architecture JSON complète pour ce besoin :\n{brief}")
            } else {
                format!(
                    "Ta réponse JSON précédente n'était pas valide ({last_error}).\n\
                     Renvoie UNIQUEMENT un objet JSON strictement conforme au schéma ProjectModel pour :\n{brief}"
                )
            };

            let resp = self
                .llm
                .complete(&LlmRequest {
                    system_prompt: system_prompt.clone(),
                    user_prompt,
                    preferred_provider,
                    temperature: 0.15,
                })
                .await?;

            let json_slice = extract_json_object(&resp.content);
            match serde_json::from_str::<ProjectModel>(json_slice) {
                Ok(model) if !model.entities.is_empty() => {
                    let log = AgentStepLog {
                        agent: "Architecte GL".to_string(),
                        tool: "json_model_builder".to_string(),
                        status: "ok".to_string(),
                        duration_ms: started.elapsed().as_millis() as u64,
                        detail: format!(
                            "{} entités, {} associations (essai {attempt}, {})",
                            model.entities.len(),
                            model.associations.len(),
                            resp.provider
                        ),
                    };
                    return Ok((model, resp.provider, log));
                }
                Ok(_) => last_error = "Le modèle JSON ne contient aucune entité".to_string(),
                Err(e) => last_error = e.to_string(),
            }
        }

        Err(CoreError::InvalidInput(format!(
            "Impossible d'obtenir un ProjectModel JSON valide : {last_error}"
        )))
    }
}

fn parse_orchestrator_decision(raw: &str, fallback_brief: &str) -> OrchestratorDecision {
    let slice = extract_json_object(raw);
    serde_json::from_str::<OrchestratorDecision>(slice).unwrap_or(OrchestratorDecision {
        in_scope: true,
        reason: String::new(),
        refined_brief: fallback_brief.to_string(),
        clarification_questions: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use async_trait::async_trait;

    use super::*;
    use crate::llm::LlmResponse;

    struct MockLlm {
        replies: Mutex<VecDeque<String>>,
    }

    impl MockLlm {
        fn with_replies(items: Vec<&str>) -> Arc<Self> {
            Arc::new(Self {
                replies: Mutex::new(items.into_iter().map(String::from).collect()),
            })
        }
    }

    #[async_trait]
    impl LlmBackend for MockLlm {
        async fn complete(&self, _request: &LlmRequest) -> CoreResult<LlmResponse> {
            let content = self
                .replies
                .lock()
                .expect("mock lock")
                .pop_front()
                .unwrap_or_default();
            Ok(LlmResponse {
                content,
                provider: "MockLLM".to_string(),
                model: "mock-v1".to_string(),
                latency_ms: 5,
            })
        }

        fn available_providers(&self) -> Vec<ProviderInfo> {
            Vec::new()
        }
    }

    #[tokio::test]
    async fn blocks_out_of_scope_requests_cleanly() {
        let mock = MockLlm::with_replies(vec![
            r#"{"in_scope": false, "reason": "Je ne donne pas de recettes de cuisine.", "refined_brief": "", "clarification_questions": []}"#,
        ]);
        let engine = SunuArchiEngine::new(
            mock,
            PromptLoader::new("."),
            LocalStore::open_in_memory().expect("db"),
        );

        let err = engine
            .run_analysis("Donne-moi la recette du thiéboudienne", None)
            .await
            .expect_err("must reject out of scope");
        assert!(matches!(err, CoreError::OutOfScope(_)));
    }

    #[tokio::test]
    async fn runs_full_four_agent_pipeline_and_persists_to_sqlite() {
        let mock = MockLlm::with_replies(vec![
            r#"{"in_scope": true, "reason": "", "refined_brief": "App de pharmacie de garde à Dakar avec paiement Wave", "clarification_questions": ["Faut-il gérer les ordonnances ?"]}"#,
            r#"{
                "name": "PharmaGardeSN",
                "summary": "Gestion des pharmacies de garde et réservations à Dakar",
                "domain": "Santé",
                "local_payments": ["Wave"],
                "actors": [{"name": "Patient", "role": "Recherche un médicament"}],
                "use_cases": [{"id": "UC1", "actor": "Patient", "title": "Réserver un médicament"}],
                "entities": [
                    {
                        "name": "Pharmacie",
                        "attributes": [
                            {"name": "id_pharmacie", "data_type": "INT", "primary_key": true},
                            {"name": "nom", "data_type": "VARCHAR(120)"},
                            {"name": "quartier", "data_type": "VARCHAR(80)"}
                        ]
                    },
                    {
                        "name": "Medicament",
                        "attributes": [
                            {"name": "id_medicament", "data_type": "INT", "primary_key": true},
                            {"name": "libelle", "data_type": "VARCHAR(120)"},
                            {"name": "prix_fcfa", "data_type": "INT"}
                        ]
                    }
                ],
                "associations": [
                    {
                        "name": "Stocker",
                        "from_entity": "Pharmacie",
                        "from_card": "0,n",
                        "to_entity": "Medicament",
                        "to_card": "0,n",
                        "attributes": ["quantite"]
                    }
                ]
            }"#,
        ]);

        let engine = SunuArchiEngine::new(
            mock,
            PromptLoader::new("."),
            LocalStore::open_in_memory().expect("db"),
        );

        let bundle = engine
            .run_analysis("Je veux une app pour les pharmacies de garde à Dakar", None)
            .await
            .expect("full pipeline must succeed");

        assert!(
            bundle.sql_report.valid,
            "errors: {:?}",
            bundle.sql_report.errors
        );
        assert_eq!(bundle.model.name, "PharmaGardeSN");
        assert_eq!(bundle.model.sprints.len(), 3);
        assert!(bundle.artifacts.merise_mcd_svg.contains("PHARMACIE"));
        assert!(bundle.artifacts.staruml_mdj.contains("UMLModel"));
        assert_eq!(engine.list_projects().expect("projects").len(), 1);
    }

    #[tokio::test]
    async fn sql_autofix_loop_recovers_broken_ddl_on_second_attempt() {
        let mock = MockLlm::with_replies(vec![
            "```sql\nCREATE TABLE client (id_client INTEGER PRIMARY KEY, nom TEXT NOT NULL);\n```",
        ]);
        let loader = PromptLoader::new(".");
        let broken_ddl = "CREATE TABL client (id_client INTEGER PRIMARY KEY);";

        let (fixed_ddl, report, logs) =
            validate_or_autofix_sql(mock.as_ref(), &loader, None, broken_ddl, "", 3)
                .await
                .expect("autofix must complete");

        assert!(report.valid);
        assert_eq!(report.attempts, 2);
        assert!(fixed_ddl.contains("CREATE TABLE client"));
        assert!(logs.iter().any(|l| l.tool == "sql_autofix"));
    }
}

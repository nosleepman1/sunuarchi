use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::Deserialize;

use crate::agents::db_engineer::validate_or_autofix_sql;
use crate::agents::json_extract::extract_json_object;
use crate::agents::ops_manager::{enrich_sprints_and_endpoints, estimate_project_fcfa};
use crate::diagrams::generate_all_artifacts;
use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmBackend, LlmRequest, ProviderInfo, ProviderKind};
use crate::model::{AgentStepLog, AnalysisBundle, GeneratedArtifacts, ProjectModel};
use crate::prompt_loader::{PromptLoader, DEFAULT_ARCHITECT_PROMPT, DEFAULT_ORCHESTRATOR_PROMPT};
use crate::storage::{validate_sql_in_sandbox, FullAnalysisPersist, LocalStore, ProjectRecord};

/// Taille maximale autorisée (en caractères) pour un besoin soumis à `run_analysis`.
const MAX_NEED_CHARS: usize = 16_000;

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

    /// Recharge à chaud la liste des fournisseurs LLM après mise à jour des clés API locales.
    pub fn reload_providers(&self) {
        self.llm.reload_config();
    }

    pub fn list_projects(&self) -> CoreResult<Vec<ProjectRecord>> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.list_projects()
    }

    /// Renomme un projet sauvegardé dans la base locale SQLite.
    ///
    /// # Errors
    /// Retourne [`CoreError::InvalidInput`] ou [`CoreError::NotFound`].
    pub fn rename_project(&self, project_id: &str, new_name: &str) -> CoreResult<ProjectRecord> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.rename_project(project_id, new_name)
    }

    /// Supprime définitivement un projet et ses artefacts/sessions associés dans SQLite.
    ///
    /// # Errors
    /// Retourne [`CoreError::NotFound`] si l'identifiant est inconnu.
    pub fn delete_project(&self, project_id: &str) -> CoreResult<()> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.delete_project(project_id)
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

    /// Reconstruit un [`AnalysisBundle`] complet depuis la base SQLite locale pour un projet donné.
    ///
    /// Charge le projet, sa session la plus récente, la dernière version de chaque artefact
    /// (`model_json`, `sql_ddl`, `sql_seed`, `merise_mcd_svg`, `mermaid_*`, `plantuml`, `staruml_mdj`)
    /// ainsi que les `tool_logs`, puis recalcule l'estimation FCFA déterministe et revalide
    /// le DDL/Seed dans la sandbox SQLite `:memory:`.
    ///
    /// # Errors
    /// Retourne [`CoreError::NotFound`] si le projet ou son `model_json` est introuvable,
    /// ou une erreur SQLite/JSON si le rechargement échoue.
    pub fn load_project_bundle(&self, project_id: &str) -> CoreResult<AnalysisBundle> {
        let (project, session_id, provider_used, mut latest_artifacts, step_logs) = {
            let guard = self
                .store
                .lock()
                .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;

            let project = guard
                .get_project(project_id)?
                .ok_or_else(|| CoreError::NotFound(format!("Projet introuvable: {project_id}")))?;

            let (session_id, provider_used, step_logs) =
                match guard.get_latest_session(project_id)? {
                    Some(session) => {
                        let logs = guard.get_tool_logs(&session.id)?;
                        (session.id, session.provider, logs)
                    }
                    None => (String::new(), "local-sqlite".to_string(), Vec::new()),
                };

            let all_artifacts = guard.get_artifacts(project_id)?;
            let mut latest: HashMap<String, (u32, String)> = HashMap::new();
            for rec in all_artifacts {
                let should_replace = latest
                    .get(&rec.kind)
                    .is_none_or(|(existing_ver, _)| rec.version > *existing_ver);
                if should_replace {
                    latest.insert(rec.kind, (rec.version, rec.content));
                }
            }

            (project, session_id, provider_used, latest, step_logs)
        };

        let (_, model_json) = latest_artifacts.remove("model_json").ok_or_else(|| {
            CoreError::NotFound(format!(
                "Artefact model_json introuvable pour le projet: {project_id}"
            ))
        })?;

        let model: ProjectModel = serde_json::from_str(&model_json)?;
        let mut take_art = |kind: &str| -> String {
            latest_artifacts
                .remove(kind)
                .map(|(_, content)| content)
                .unwrap_or_default()
        };

        let artifacts = GeneratedArtifacts {
            sql_ddl: take_art("sql_ddl"),
            sql_seed: take_art("sql_seed"),
            merise_mcd_svg: take_art("merise_mcd_svg"),
            mermaid_class: take_art("mermaid_class"),
            mermaid_er: take_art("mermaid_er"),
            mermaid_sequence: take_art("mermaid_sequence"),
            mermaid_activity: take_art("mermaid_activity"),
            plantuml: take_art("plantuml"),
            staruml_mdj: take_art("staruml_mdj"),
        };

        let estimate = estimate_project_fcfa(&model);
        let seed_opt = if artifacts.sql_seed.trim().is_empty() {
            None
        } else {
            Some(artifacts.sql_seed.as_str())
        };
        let sql_report = validate_sql_in_sandbox(&artifacts.sql_ddl, seed_opt, 1);

        Ok(AnalysisBundle {
            project_id: project.id,
            session_id,
            provider_used,
            model,
            artifacts,
            sql_report,
            estimate,
            step_logs,
        })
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
        if trimmed_need.chars().count() > MAX_NEED_CHARS {
            return Err(CoreError::InvalidInput(format!(
                "Le besoin dépasse la taille maximale autorisée ({MAX_NEED_CHARS} caractères)."
            )));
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
                json_mode: true,
                max_tokens: Some(1024),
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

        // === ÉTAPE 6 : Sauvegarde locale persistante SQLite (transaction atomique) ===
        let model_json = serde_json::to_string_pretty(&model)?;
        let (project_id, session_id) = {
            let mut guard = self
                .store
                .lock()
                .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
            guard.save_full_analysis(&FullAnalysisPersist {
                name: &model.name,
                summary: &model.summary,
                domain: &model.domain,
                budget_min_fcfa: estimate.min_fcfa,
                budget_max_fcfa: estimate.max_fcfa,
                provider: &arch_provider,
                user_need: trimmed_need,
                model_json: &model_json,
                artifacts: &artifacts,
                sql_valid: sql_report.valid,
                sprints: &model.sprints,
                step_logs: &step_logs,
            })?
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

    /// Fait évoluer de manière itérative un projet existant (`project_id`) à partir d'une
    /// consigne de modification (ex. « Ajoute une table Livreur avec suivi GPS »),
    /// régénère les diagrammes, revalide SQLite en sandbox et crée une nouvelle version
    /// d'artefacts (`version + 1`) dans `sunuarchi.db` sans perdre l'historique.
    ///
    /// # Errors
    /// Retourne [`CoreError::NotFound`] si le projet n'existe pas ou [`CoreError::InvalidInput`]
    /// si l'instruction est vide ou trop longue.
    pub async fn refine_project(
        &self,
        project_id: &str,
        instruction: &str,
        preferred_provider: Option<ProviderKind>,
    ) -> CoreResult<AnalysisBundle> {
        let trimmed = instruction.trim();
        if trimmed.len() < 4 {
            return Err(CoreError::InvalidInput(
                "Décrivez la modification souhaitée sur le projet (au moins 4 caractères)."
                    .to_string(),
            ));
        }
        if trimmed.chars().count() > MAX_NEED_CHARS {
            return Err(CoreError::InvalidInput(format!(
                "La consigne dépasse la taille maximale autorisée ({MAX_NEED_CHARS} caractères)."
            )));
        }

        let current_bundle = self.load_project_bundle(project_id)?;
        let current_model_json = serde_json::to_string(&current_bundle.model)?;
        let mut step_logs: Vec<AgentStepLog> = vec![AgentStepLog {
            agent: "Orchestrateur".to_string(),
            tool: "context_loader".to_string(),
            status: "ok".to_string(),
            duration_ms: 1,
            detail: format!(
                "Modèle existant '{}' chargé ({} entités)",
                current_bundle.model.name,
                current_bundle.model.entities.len()
            ),
        }];

        let refinement_brief = format!(
            "MODÈLE JSON EXISTANT À FAIRE ÉVOLUER :\n{current_model_json}\n\n\
             MODIFICATION DEMANDÉE PAR L'UTILISATEUR :\n{trimmed}\n\n\
             CONSIGNE : Conserve les entités et fonctionnalités pertinentes existantes, applique \
             précisément la modification demandée, mets à jour les associations, les endpoints API \
             et les sprints en conséquence, et renvoie le ProjectModel JSON complet mis à jour."
        );

        let (mut updated_model, arch_provider, arch_log) = self
            .run_architect_agent(&refinement_brief, preferred_provider)
            .await?;
        step_logs.push(arch_log);

        let ops_start = Instant::now();
        enrich_sprints_and_endpoints(&mut updated_model);
        let estimate = estimate_project_fcfa(&updated_model);
        step_logs.push(AgentStepLog {
            agent: "Gestion & Ops".to_string(),
            tool: "fcfa_estimator".to_string(),
            status: "ok".to_string(),
            duration_ms: ops_start.elapsed().as_millis() as u64,
            detail: format!(
                "Recalcul itératif : {} sprints · {}h ({} – {} FCFA)",
                updated_model.sprints.len(),
                estimate.total_hours,
                estimate.min_fcfa,
                estimate.max_fcfa
            ),
        });

        let diag_start = Instant::now();
        let mut artifacts = generate_all_artifacts(&updated_model);
        step_logs.push(AgentStepLog {
            agent: "Architecte GL".to_string(),
            tool: "diagram_generators".to_string(),
            status: "ok".to_string(),
            duration_ms: diag_start.elapsed().as_millis() as u64,
            detail: format!(
                "Artefacts régénérés ({} entités, {} associations)",
                updated_model.entities.len(),
                updated_model.associations.len()
            ),
        });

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

        let model_json = serde_json::to_string_pretty(&updated_model)?;
        let session_id = {
            let mut guard = self
                .store
                .lock()
                .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
            guard.save_refinement_analysis(
                project_id,
                &FullAnalysisPersist {
                    name: &updated_model.name,
                    summary: &updated_model.summary,
                    domain: &updated_model.domain,
                    budget_min_fcfa: estimate.min_fcfa,
                    budget_max_fcfa: estimate.max_fcfa,
                    provider: &arch_provider,
                    user_need: trimmed,
                    model_json: &model_json,
                    artifacts: &artifacts,
                    sql_valid: sql_report.valid,
                    sprints: &updated_model.sprints,
                    step_logs: &step_logs,
                },
            )?
        };

        Ok(AnalysisBundle {
            project_id: project_id.to_string(),
            session_id,
            provider_used: arch_provider,
            model: updated_model,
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
        let mut last_provider_label = String::new();
        for attempt in 1..=2_u32 {
            let user_prompt = if attempt == 1 {
                format!("Conçois l'architecture JSON complète pour ce besoin :\n{brief}")
            } else {
                format!(
                    "Ta réponse JSON précédente n'était pas valide ou a été tronquée ({last_error}).\n\
                     Renvoie UNIQUEMENT un objet JSON strictement conforme au schéma ProjectModel, complet et bien fermé.\n\
                     Sois concis (6 à 8 entités principales, 3 sprints de 2 à 3 tâches, sans texte superflu) pour :\n{brief}"
                )
            };

            let attempt_provider = if attempt == 2
                && preferred_provider.is_none()
                && last_provider_label.to_ascii_lowercase().contains("groq")
                && self
                    .llm
                    .available_providers()
                    .iter()
                    .any(|p| p.kind == ProviderKind::DeepSeek && p.configured)
            {
                Some(ProviderKind::DeepSeek)
            } else {
                preferred_provider
            };

            let resp = self
                .llm
                .complete(&LlmRequest {
                    system_prompt: system_prompt.clone(),
                    user_prompt,
                    preferred_provider: attempt_provider,
                    temperature: 0.15,
                    json_mode: true,
                    max_tokens: Some(8192),
                })
                .await?;

            last_provider_label = resp.provider.clone();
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

    #[tokio::test]
    async fn load_project_bundle_roundtrips_saved_analysis_and_rejects_unknown_id() {
        let mock = MockLlm::with_replies(vec![
            r#"{"in_scope": true, "reason": "", "refined_brief": "Application de gestion d'école privée à Dakar", "clarification_questions": []}"#,
            r#"{
                "name": "SunuEcoleSN",
                "summary": "Suivi des élèves, inscriptions et paiements Wave",
                "domain": "Éducation",
                "local_payments": ["Wave", "Orange Money"],
                "actors": [{"name": "Directeur", "role": "Gère les inscriptions"}],
                "use_cases": [{"id": "UC1", "actor": "Directeur", "title": "Inscrire un élève"}],
                "entities": [
                    {
                        "name": "Eleve",
                        "attributes": [
                            {"name": "id_eleve", "data_type": "INT", "primary_key": true},
                            {"name": "nom", "data_type": "VARCHAR(120)"}
                        ]
                    },
                    {
                        "name": "Inscription",
                        "attributes": [
                            {"name": "id_inscription", "data_type": "INT", "primary_key": true},
                            {"name": "montant_fcfa", "data_type": "INT"}
                        ]
                    }
                ],
                "associations": [
                    {
                        "name": "Effectuer",
                        "from_entity": "Eleve",
                        "from_card": "1,n",
                        "to_entity": "Inscription",
                        "to_card": "1,1",
                        "attributes": []
                    }
                ]
            }"#,
        ]);

        let engine = SunuArchiEngine::new(
            mock,
            PromptLoader::new("."),
            LocalStore::open_in_memory().expect("db"),
        );

        let err = engine
            .load_project_bundle("projet-inexistant")
            .expect_err("unknown project id must fail");
        match err {
            CoreError::NotFound(msg) => assert!(msg.contains("Projet introuvable")),
            other => panic!("expected NotFound, got {other:?}"),
        }

        let oversized_err = engine
            .run_analysis(&"a".repeat(MAX_NEED_CHARS + 1), None)
            .await
            .expect_err("oversized need must be rejected");
        assert!(matches!(oversized_err, CoreError::InvalidInput(_)));

        let created = engine
            .run_analysis(
                "Je veux une application de gestion d'école privée à Dakar",
                None,
            )
            .await
            .expect("analysis must succeed");

        let reloaded = engine
            .load_project_bundle(&created.project_id)
            .expect("reload bundle must succeed");

        assert_eq!(reloaded.project_id, created.project_id);
        assert_eq!(reloaded.session_id, created.session_id);
        assert_eq!(reloaded.provider_used, created.provider_used);
        assert_eq!(reloaded.model, created.model);
        assert_eq!(reloaded.artifacts, created.artifacts);
        assert_eq!(reloaded.estimate, created.estimate);
        assert_eq!(reloaded.step_logs, created.step_logs);
        assert!(reloaded.sql_report.valid);
        assert_eq!(
            reloaded.sql_report.tables_created,
            created.sql_report.tables_created
        );
    }

    #[tokio::test]
    async fn refine_project_evolves_model_and_increments_sqlite_versions() {
        let mock = MockLlm::with_replies(vec![
            r#"{"in_scope": true, "reason": "", "refined_brief": "Boutique Dakar", "clarification_questions": []}"#,
            r#"{
                "name": "SunuBoutique",
                "summary": "V1 boutique simple",
                "domain": "Commerce",
                "local_payments": ["Wave"],
                "entities": [
                    {"name": "Produit", "attributes": [{"name": "id", "data_type": "INTEGER", "primary_key": true}, {"name": "nom", "data_type": "VARCHAR(120)"}]}
                ],
                "associations": [],
                "sprints": []
            }"#,
            r#"{
                "name": "SunuBoutique",
                "summary": "V2 avec module Livreur GPS",
                "domain": "Commerce",
                "local_payments": ["Wave"],
                "entities": [
                    {"name": "Produit", "attributes": [{"name": "id", "data_type": "INTEGER", "primary_key": true}, {"name": "nom", "data_type": "VARCHAR(120)"}]},
                    {"name": "Livreur", "attributes": [{"name": "id", "data_type": "INTEGER", "primary_key": true}, {"name": "telephone", "data_type": "VARCHAR(30)"}]}
                ],
                "associations": [],
                "sprints": []
            }"#,
        ]);

        let engine = SunuArchiEngine::new(
            mock,
            PromptLoader::new("."),
            LocalStore::open_in_memory().expect("db"),
        );

        let v1 = engine
            .run_analysis("Application boutique simple à Dakar avec Wave", None)
            .await
            .expect("v1");
        assert_eq!(v1.model.entities.len(), 1);

        let v2 = engine
            .refine_project(
                &v1.project_id,
                "Ajoute une entité Livreur avec téléphone",
                None,
            )
            .await
            .expect("v2 refine");
        assert_eq!(v2.project_id, v1.project_id);
        assert_eq!(v2.model.entities.len(), 2);
        assert!(v2.sql_report.valid);
        assert_eq!(
            engine
                .get_project_artifacts(&v1.project_id)
                .expect("artifacts")
                .len(),
            20
        );

        let renamed = engine
            .rename_project(&v1.project_id, "SunuBoutique Pro")
            .expect("rename");
        assert_eq!(renamed.name, "SunuBoutique Pro");

        engine.delete_project(&v1.project_id).expect("delete");
        assert!(engine.list_projects().expect("list").is_empty());
    }
}

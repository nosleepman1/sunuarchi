use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use chrono::Utc;
use serde::Deserialize;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::agents::backlog_architect::assign_team_to_backlog;
use crate::agents::context_graph::build_pruned_project_context;
use crate::agents::db_engineer::validate_or_autofix_sql;
use crate::agents::deep_architect::{
    classify_brief_complexity, run_deep_architect_pipeline, select_reasoning_provider,
    ComplexityTier,
};
use crate::agents::discovery::{run_discovery_round, DiscoveryAnswer, DiscoveryRound};
use crate::agents::json_extract::extract_json_object;
use crate::agents::ops_manager::{enrich_sprints_and_endpoints, estimate_project_fcfa};
use crate::agents::stream::{ActiveRunSnapshot, RunMode, StreamEvent};
use crate::agents::tech_architect::build_tech_architecture_for_model;
use crate::diagrams::generate_all_artifacts;
use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmBackend, LlmRequest, ProviderInfo, ProviderKind};
use crate::model::{AgentStepLog, AnalysisBundle, GeneratedArtifacts, ProjectModel, TeamMember};
use crate::prompt_loader::{PromptLoader, DEFAULT_ARCHITECT_PROMPT, DEFAULT_ORCHESTRATOR_PROMPT};
use crate::storage::{
    validate_sql_in_sandbox, FullAnalysisPersist, LocalStore, ProjectRecord, SessionRecord,
};
use crate::workspace_fs::{
    materialize_project_workspace, validate_safe_workspace_path, MaterializeWorkspaceResult,
};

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
/// les générateurs déterministes de diagrammes, la persistance locale et le bus temps réel.
pub struct SunuArchiEngine {
    llm: Arc<dyn LlmBackend>,
    loader: PromptLoader,
    store: Arc<Mutex<LocalStore>>,
    stream_tx: broadcast::Sender<StreamEvent>,
    active_run: Arc<Mutex<Option<ActiveRunSnapshot>>>,
    run_gate: Arc<tokio::sync::Mutex<()>>,
}

impl SunuArchiEngine {
    pub fn new(llm: Arc<dyn LlmBackend>, loader: PromptLoader, store: LocalStore) -> Self {
        let (stream_tx, _) = broadcast::channel(128);
        Self {
            llm,
            loader,
            store: Arc::new(Mutex::new(store)),
            stream_tx,
            active_run: Arc::new(Mutex::new(None)),
            run_gate: Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    /// Abonne un client (Desktop Tauri ou SSE Remote mobile) au flux temps réel des agents.
    pub fn subscribe_stream(&self) -> broadcast::Receiver<StreamEvent> {
        self.stream_tx.subscribe()
    }

    /// Retourne l'instantané de l'exécution actuellement en cours (si présente).
    pub fn active_run_snapshot(&self) -> Option<ActiveRunSnapshot> {
        self.active_run.lock().ok().and_then(|g| g.clone())
    }

    fn emit_event(&self, event: StreamEvent) {
        if let Ok(mut guard) = self.active_run.lock() {
            match &event {
                StreamEvent::RunStarted {
                    run_id,
                    mode,
                    project_id,
                    prompt,
                    ..
                } => {
                    *guard = Some(ActiveRunSnapshot {
                        run_id: run_id.clone(),
                        mode: *mode,
                        project_id: project_id.clone(),
                        prompt: prompt.clone(),
                        current_stage: None,
                        completed_steps: Vec::new(),
                    });
                }
                StreamEvent::StageStarted { label, .. } => {
                    if let Some(snap) = guard.as_mut() {
                        snap.current_stage = Some(label.clone());
                    }
                }
                StreamEvent::StageCompleted { step, .. } => {
                    if let Some(snap) = guard.as_mut() {
                        snap.completed_steps.push(step.clone());
                    }
                }
                StreamEvent::RunCompleted { .. } | StreamEvent::RunFailed { .. } => {
                    *guard = None;
                }
            }
        }
        let _ = self.stream_tx.send(event);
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

    /// Crée un conteneur de Projet vide lié à un dossier local optionnel (`workspace_dir`)
    /// dans lequel plusieurs conversations / analyses pourront partager le même contexte.
    pub fn create_project_container(
        &self,
        name: &str,
        summary: &str,
        domain: &str,
        workspace_dir: Option<&str>,
    ) -> CoreResult<ProjectRecord> {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            return Err(CoreError::InvalidInput(
                "Le nom du projet ne peut pas être vide.".to_string(),
            ));
        }
        let validated_ws = match workspace_dir.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => {
                let path = validate_safe_workspace_path(Path::new(raw))?;
                std::fs::create_dir_all(&path)?;
                Some(path.to_string_lossy().to_string())
            }
            None => None,
        };
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.create_project_with_workspace(
            clean_name,
            summary.trim(),
            domain.trim(),
            0,
            0,
            validated_ws.as_deref(),
        )
    }

    /// Associe un répertoire local du PC (`workspace_dir`) à un projet existant.
    pub fn set_project_workspace(
        &self,
        project_id: &str,
        workspace_dir: Option<&str>,
    ) -> CoreResult<ProjectRecord> {
        let validated_ws = match workspace_dir.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => {
                let path = validate_safe_workspace_path(Path::new(raw))?;
                std::fs::create_dir_all(&path)?;
                Some(path.to_string_lossy().to_string())
            }
            None => None,
        };
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.set_project_workspace(project_id, validated_ws.as_deref())
    }

    /// Liste toutes les conversations (sessions) rattachées à un projet.
    pub fn list_project_conversations(&self, project_id: &str) -> CoreResult<Vec<SessionRecord>> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
        guard.list_sessions(project_id)
    }

    /// Matérialise tout le dossier de travail (`CLAUDE.md`, `AGENTS.md`, `.agent/`, `prisma/`,
    /// `openapi.yaml`, `sql/`, `docs/architecture/`) dans le répertoire lié au projet ou dans `override_dir`.
    pub fn materialize_project_to_workspace(
        &self,
        project_id: &str,
        override_dir: Option<&str>,
    ) -> CoreResult<MaterializeWorkspaceResult> {
        let bundle = self.load_project_bundle(project_id)?;
        let target_str = match override_dir.map(str::trim).filter(|s| !s.is_empty()) {
            Some(dir) => {
                let _ = self.set_project_workspace(project_id, Some(dir))?;
                dir.to_string()
            }
            None => {
                let guard = self
                    .store
                    .lock()
                    .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
                let proj = guard.get_project(project_id)?.ok_or_else(|| {
                    CoreError::NotFound(format!("Projet introuvable: {project_id}"))
                })?;
                proj.workspace_dir.ok_or_else(|| {
                    CoreError::InvalidInput(
                        "Aucun dossier de travail associé à ce projet. Sélectionnez un dossier d'abord."
                            .to_string(),
                    )
                })?
            }
        };
        materialize_project_workspace(&bundle, Path::new(&target_str))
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

    /// Lance un tour de cadrage interactif (questions structurées style Claude Code avec
    /// option recommandée, alternatives et réponse libre) avant l'exécution du pipeline complet.
    pub async fn discover_requirements(
        &self,
        raw_need: &str,
        previous_answers: &[DiscoveryAnswer],
        preferred_provider: Option<ProviderKind>,
    ) -> CoreResult<DiscoveryRound> {
        run_discovery_round(self.llm.as_ref(), raw_need, previous_answers, preferred_provider).await
    }

    /// Génère ou adapte le blueprint d'architecture technique, stack, cache Redis, ADR et
    /// hébergement Cloud (Agent 05) pour un projet existant, avec une préférence de stack
    /// optionnelle (ex. `"Next.js + NestJS + PostgreSQL + Redis"` ou `"Laravel + Vue"`).
    pub async fn generate_tech_architecture(
        &self,
        project_id: &str,
        stack_preference: Option<&str>,
        preferred_provider: Option<ProviderKind>,
    ) -> CoreResult<AnalysisBundle> {
        let mut bundle = self.load_project_bundle(project_id)?;
        let started = Instant::now();
        let arch = build_tech_architecture_for_model(
            self.llm.as_ref(),
            &bundle.model,
            stack_preference,
            preferred_provider,
        )
        .await?;

        let log = AgentStepLog {
            agent: "Architecte Tech & Cloud".to_string(),
            tool: "tech_stack_architect".to_string(),
            status: "ok".to_string(),
            duration_ms: started.elapsed().as_millis() as u64,
            detail: format!(
                "{} · {} couches · {} ADR",
                arch.architecture_style,
                arch.layers.len(),
                arch.adrs.len()
            ),
        };
        bundle.model.tech_architecture = Some(arch);
        bundle.step_logs.push(log);

        let model_json = serde_json::to_string_pretty(&bundle.model)?;
        let session_id = {
            let mut guard = self
                .store
                .lock()
                .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
            let reason = match stack_preference.map(str::trim).filter(|s| !s.is_empty()) {
                Some(pref) => format!("Architecture technique adaptée ({pref})"),
                None => "Génération Architecture Technique & Stack (Agent 05)".to_string(),
            };
            guard.save_refinement_analysis(
                project_id,
                &FullAnalysisPersist {
                    name: &bundle.model.name,
                    summary: &bundle.model.summary,
                    domain: &bundle.model.domain,
                    budget_min_fcfa: bundle.estimate.min_fcfa,
                    budget_max_fcfa: bundle.estimate.max_fcfa,
                    provider: &bundle.provider_used,
                    user_need: &reason,
                    model_json: &model_json,
                    artifacts: &bundle.artifacts,
                    sql_valid: bundle.sql_report.valid,
                    sprints: &bundle.model.sprints,
                    step_logs: &bundle.step_logs,
                },
            )?
        };
        bundle.session_id = session_id;
        Ok(bundle)
    }

    /// Met à jour l'équipe projet (`team_members`), réassigne les tickets par rôle/email
    /// (avec possibilité de surcharges manuelles `ticket_key -> email`) et persiste la nouvelle
    /// version du modèle dans SQLite.
    pub fn assign_team_to_project(
        &self,
        project_id: &str,
        team_members: Vec<TeamMember>,
        manual_overrides: &HashMap<String, String>,
        auto_assign: bool,
    ) -> CoreResult<AnalysisBundle> {
        let mut bundle = self.load_project_bundle(project_id)?;
        bundle.model.team_members = team_members.clone();
        if auto_assign && !team_members.is_empty() {
            assign_team_to_backlog(&mut bundle.model.sprints, &team_members);
        }
        if !manual_overrides.is_empty() {
            for sprint in &mut bundle.model.sprints {
                for task in &mut sprint.tasks {
                    if let Some(email) = manual_overrides.get(&task.key) {
                        task.assignee_email = email.trim().to_string();
                    }
                }
            }
        }
        bundle.estimate = estimate_project_fcfa(&bundle.model);
        let model_json = serde_json::to_string_pretty(&bundle.model)?;
        let session_id = {
            let mut guard = self
                .store
                .lock()
                .map_err(|_| CoreError::Config("Verrou SQLite indisponible".to_string()))?;
            guard.save_refinement_analysis(
                project_id,
                &FullAnalysisPersist {
                    name: &bundle.model.name,
                    summary: &bundle.model.summary,
                    domain: &bundle.model.domain,
                    budget_min_fcfa: bundle.estimate.min_fcfa,
                    budget_max_fcfa: bundle.estimate.max_fcfa,
                    provider: &bundle.provider_used,
                    user_need: "Mise à jour équipe & assignations tickets",
                    model_json: &model_json,
                    artifacts: &bundle.artifacts,
                    sql_valid: bundle.sql_report.valid,
                    sprints: &bundle.model.sprints,
                    step_logs: &bundle.step_logs,
                },
            )?
        };
        bundle.session_id = session_id;
        Ok(bundle)
    }

    /// Exécute la chaîne complète des 4 agents sur un besoin exprimé librement.
    pub async fn run_analysis(
        &self,
        raw_need: &str,
        preferred_provider: Option<ProviderKind>,
    ) -> CoreResult<AnalysisBundle> {
        self.run_analysis_from_source(raw_need, preferred_provider, "desktop")
            .await
    }

    /// Exécute la chaîne des agents en diffusant chaque étape en temps réel sur le bus stream.
    pub async fn run_analysis_from_source(
        &self,
        raw_need: &str,
        preferred_provider: Option<ProviderKind>,
        source: &str,
    ) -> CoreResult<AnalysisBundle> {
        self.run_analysis_with_team(raw_need, preferred_provider, source, &[])
            .await
    }

    /// Exécute la chaîne des agents en injectant un roster d'équipe pour auto-assignation email.
    pub async fn run_analysis_with_team(
        &self,
        raw_need: &str,
        preferred_provider: Option<ProviderKind>,
        source: &str,
        team_members: &[TeamMember],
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

        let _run_guard = self.run_gate.try_lock().map_err(|_| {
            CoreError::InvalidInput(
                "Une analyse est déjà en cours sur cet ordinateur. Patientez quelques secondes."
                    .to_string(),
            )
        })?;

        let run_id = Uuid::new_v4().to_string();
        self.emit_event(StreamEvent::RunStarted {
            run_id: run_id.clone(),
            mode: RunMode::Analyze,
            project_id: None,
            prompt: trimmed_need.chars().take(400).collect(),
            source: source.to_string(),
            started_at: Utc::now().to_rfc3339(),
        });

        let result = self
            .execute_analysis_inner(&run_id, trimmed_need, preferred_provider, team_members)
            .await;

        match result {
            Ok(bundle) => {
                self.emit_event(StreamEvent::RunCompleted {
                    run_id,
                    bundle: Box::new(bundle.clone()),
                });
                Ok(bundle)
            }
            Err(err) => {
                self.emit_event(StreamEvent::RunFailed {
                    run_id,
                    message: err.to_string(),
                });
                Err(err)
            }
        }
    }

    async fn execute_analysis_inner(
        &self,
        run_id: &str,
        trimmed_need: &str,
        preferred_provider: Option<ProviderKind>,
        team_members: &[TeamMember],
    ) -> CoreResult<AnalysisBundle> {
        let mut step_logs: Vec<AgentStepLog> = Vec::new();

        // === ÉTAPE 1 : Agent Orchestrateur (garde-fou + cadrage) ===
        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Orchestrateur".to_string(),
            tool: "scope_guard".to_string(),
            label: "Orchestrateur · garde-fou & cadrage GL".to_string(),
        });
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
        let orch_log = AgentStepLog {
            agent: "Orchestrateur".to_string(),
            tool: "scope_guard".to_string(),
            status: if decision.in_scope { "ok" } else { "blocked" }.to_string(),
            duration_ms: orch_start.elapsed().as_millis() as u64,
            detail: format!("Fournisseur : {} ({})", orch_resp.provider, orch_resp.model),
        };
        step_logs.push(orch_log.clone());
        self.emit_event(StreamEvent::StageCompleted {
            run_id: run_id.to_string(),
            step: orch_log,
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

        // === ÉTAPE 2 : Agent Architecte GL (Simple 1-passe vs Deep Architect Multi-Passes) ===
        let tier = classify_brief_complexity(trimmed_need);
        let (mut model, arch_provider) = if tier == ComplexityTier::Simple {
            self.emit_event(StreamEvent::StageStarted {
                run_id: run_id.to_string(),
                agent: "Architecte GL".to_string(),
                tool: "project_model_generator".to_string(),
                label: "Architecte GL · modèle JSON Merise & UML".to_string(),
            });
            let (m, provider, arch_log) =
                self.run_architect_agent(&brief, preferred_provider).await?;
            step_logs.push(arch_log.clone());
            self.emit_event(StreamEvent::StageCompleted {
                run_id: run_id.to_string(),
                step: arch_log,
            });
            (m, provider)
        } else {
            let deep = run_deep_architect_pipeline(
                self.llm.as_ref(),
                &self.loader,
                run_id,
                trimmed_need,
                &brief,
                tier,
                team_members,
                preferred_provider,
                |ev| self.emit_event(ev),
            )
            .await?;
            step_logs.extend(deep.step_logs);
            (deep.model, deep.provider_used)
        };

        if !team_members.is_empty() && model.team_members.is_empty() {
            model.team_members = team_members.to_vec();
        }

        for q in decision.clarification_questions {
            if !model.clarification_questions.contains(&q) {
                model.clarification_questions.push(q);
            }
        }

        // === ÉTAPE 3 : Agent Gestion & Ops (Sprints + Chiffrage FCFA déterministe) ===
        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Gestion & Ops".to_string(),
            tool: "fcfa_estimator".to_string(),
            label: "Gestion & Ops · sprints & chiffrage FCFA".to_string(),
        });
        let ops_start = Instant::now();
        enrich_sprints_and_endpoints(&mut model);
        if !model.team_members.is_empty() {
            assign_team_to_backlog(&mut model.sprints, &model.team_members);
        }
        let estimate = estimate_project_fcfa(&model);
        let ops_log = AgentStepLog {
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
        };
        step_logs.push(ops_log.clone());
        self.emit_event(StreamEvent::StageCompleted {
            run_id: run_id.to_string(),
            step: ops_log,
        });

        // === ÉTAPE 4 : Génération déterministe Multi-Diagrammes ===
        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Architecte GL".to_string(),
            tool: "diagram_generators".to_string(),
            label: "Architecte GL · rendu MCD SVG, Mermaid, PlantUML & StarUML".to_string(),
        });
        let diag_start = Instant::now();
        let mut artifacts = generate_all_artifacts(&model);
        let diag_log = AgentStepLog {
            agent: "Architecte GL".to_string(),
            tool: "diagram_generators".to_string(),
            status: "ok".to_string(),
            duration_ms: diag_start.elapsed().as_millis() as u64,
            detail: format!(
                "MCD SVG, Mermaid (4 vues), PlantUML (.puml), StarUML (.mdj) générés ({} entités)",
                model.entities.len()
            ),
        };
        step_logs.push(diag_log.clone());
        self.emit_event(StreamEvent::StageCompleted {
            run_id: run_id.to_string(),
            step: diag_log,
        });

        // === ÉTAPE 5 : Agent Ingénieur BDD (Exécution SQLite + Auto-correction) ===
        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Ingénieur BDD".to_string(),
            tool: "sqlite_sandbox".to_string(),
            label: "Ingénieur BDD · validation sandbox SQLite (PRAGMA foreign_keys = ON)".to_string(),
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
        for log in &db_logs {
            self.emit_event(StreamEvent::StageCompleted {
                run_id: run_id.to_string(),
                step: log.clone(),
            });
        }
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
        self.refine_project_from_source(project_id, instruction, preferred_provider, "desktop")
            .await
    }

    /// Itération multi-tours diffusant chaque étape en temps réel sur le bus stream.
    pub async fn refine_project_from_source(
        &self,
        project_id: &str,
        instruction: &str,
        preferred_provider: Option<ProviderKind>,
        source: &str,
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

        let _run_guard = self.run_gate.try_lock().map_err(|_| {
            CoreError::InvalidInput(
                "Une analyse est déjà en cours sur cet ordinateur. Patientez quelques secondes."
                    .to_string(),
            )
        })?;

        let run_id = Uuid::new_v4().to_string();
        self.emit_event(StreamEvent::RunStarted {
            run_id: run_id.clone(),
            mode: RunMode::Refine,
            project_id: Some(project_id.to_string()),
            prompt: trimmed.chars().take(400).collect(),
            source: source.to_string(),
            started_at: Utc::now().to_rfc3339(),
        });

        let result = self
            .execute_refine_inner(&run_id, project_id, trimmed, preferred_provider)
            .await;

        match result {
            Ok(bundle) => {
                self.emit_event(StreamEvent::RunCompleted {
                    run_id,
                    bundle: Box::new(bundle.clone()),
                });
                Ok(bundle)
            }
            Err(err) => {
                self.emit_event(StreamEvent::RunFailed {
                    run_id,
                    message: err.to_string(),
                });
                Err(err)
            }
        }
    }

    async fn execute_refine_inner(
        &self,
        run_id: &str,
        project_id: &str,
        trimmed: &str,
        preferred_provider: Option<ProviderKind>,
    ) -> CoreResult<AnalysisBundle> {
        let current_bundle = self.load_project_bundle(project_id)?;
        let pruned = build_pruned_project_context(&current_bundle.model, trimmed, 6_500);
        let ctx_log = AgentStepLog {
            agent: "Orchestrateur".to_string(),
            tool: "context_graph_ppr".to_string(),
            status: "ok".to_string(),
            duration_ms: 2,
            detail: format!(
                "Context Graph '{}' · {} entités détaillées + {} squelettes (-{} % tokens)",
                current_bundle.model.name,
                pruned.full_entities.len(),
                pruned.skeleton_entities.len(),
                pruned.saved_percent
            ),
        };
        let mut step_logs: Vec<AgentStepLog> = vec![ctx_log.clone()];
        self.emit_event(StreamEvent::StageCompleted {
            run_id: run_id.to_string(),
            step: ctx_log,
        });

        let refinement_brief = format!(
            "CONTEXTE ÉLAGUÉ DU PROJET EXISTANT (Graphe PPR — toutes les entités ci-dessous doivent être préservées) :\n{}\n\n\
             MODIFICATION DEMANDÉE PAR L'UTILISATEUR :\n{trimmed}\n\n\
             CONSIGNE : Préserve l'ensemble des entités existantes (détaillées et squelettes), applique \
             précisément la modification demandée, mets à jour les associations, les endpoints API \
             et les sprints en conséquence, et renvoie le ProjectModel JSON complet mis à jour.",
            pruned.context_text
        );

        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Architecte GL".to_string(),
            tool: "project_model_generator".to_string(),
            label: "Architecte GL · mise à jour incrémentale du modèle".to_string(),
        });
        let (mut updated_model, arch_provider, arch_log) = self
            .run_architect_agent(&refinement_brief, preferred_provider)
            .await?;
        step_logs.push(arch_log.clone());
        self.emit_event(StreamEvent::StageCompleted {
            run_id: run_id.to_string(),
            step: arch_log,
        });

        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Gestion & Ops".to_string(),
            tool: "fcfa_estimator".to_string(),
            label: "Gestion & Ops · recalcul sprints & chiffrage FCFA".to_string(),
        });
        let ops_start = Instant::now();
        enrich_sprints_and_endpoints(&mut updated_model);
        let estimate = estimate_project_fcfa(&updated_model);
        let ops_log = AgentStepLog {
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
        };
        step_logs.push(ops_log.clone());
        self.emit_event(StreamEvent::StageCompleted {
            run_id: run_id.to_string(),
            step: ops_log,
        });

        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Architecte GL".to_string(),
            tool: "diagram_generators".to_string(),
            label: "Architecte GL · régénération des 8 diagrammes".to_string(),
        });
        let diag_start = Instant::now();
        let mut artifacts = generate_all_artifacts(&updated_model);
        let diag_log = AgentStepLog {
            agent: "Architecte GL".to_string(),
            tool: "diagram_generators".to_string(),
            status: "ok".to_string(),
            duration_ms: diag_start.elapsed().as_millis() as u64,
            detail: format!(
                "Artefacts régénérés ({} entités, {} associations)",
                updated_model.entities.len(),
                updated_model.associations.len()
            ),
        };
        step_logs.push(diag_log.clone());
        self.emit_event(StreamEvent::StageCompleted {
            run_id: run_id.to_string(),
            step: diag_log,
        });

        self.emit_event(StreamEvent::StageStarted {
            run_id: run_id.to_string(),
            agent: "Ingénieur BDD".to_string(),
            tool: "sqlite_sandbox".to_string(),
            label: "Ingénieur BDD · revalidation sandbox SQLite".to_string(),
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
        for log in &db_logs {
            self.emit_event(StreamEvent::StageCompleted {
                run_id: run_id.to_string(),
                step: log.clone(),
            });
        }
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
        let base_knowledge = self.loader.load_knowledge(&[
            "regles_merise_isi.md",
            "regles_uml.md",
            "bareme_projets_senegal.md",
        ]);
        let domain_playbook = self.loader.load_domain_playbook(brief);
        let knowledge = if domain_playbook.is_empty() {
            base_knowledge
        } else if base_knowledge.is_empty() {
            domain_playbook
        } else {
            format!("{base_knowledge}\n\n{domain_playbook}")
        };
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
                     Conserve toutes les entités pertinentes du besoin en gardant des attributs concis (3 à 5 attributs clés, `methods: []`, sans texte superflu) pour :\n{brief}"
                )
            };

            let attempt_provider = if attempt == 2 {
                select_reasoning_provider(self.llm.as_ref(), preferred_provider)
            } else if preferred_provider.is_none()
                && last_provider_label.to_ascii_lowercase().contains("groq")
            {
                select_reasoning_provider(self.llm.as_ref(), None)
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

    #[tokio::test]
    async fn runs_deep_multi_pass_pipeline_for_enterprise_social_rental_brief() {
        let mock = MockLlm::with_replies(vec![
            // Passe 1 : Orchestrateur
            r#"{"in_scope": true, "reason": "", "refined_brief": "Réseau social immobilier et gestion locative complète", "clarification_questions": ["Faut-il un dépôt de garantie escrow ?"]}"#,
            // Passe 2A : Domain Decomposer
            r#"{
                "project_name": "SunuImmoSocial",
                "summary": "Réseau social immobilier avec modération, recommandation, messagerie, baux, cautions, paiements et signalements photo.",
                "domain": "PropTech & Réseau Social",
                "local_payments": ["Wave", "Orange Money"],
                "actors": [
                    {"name": "Proprietaire", "role": "Publie des biens et gère les baux"},
                    {"name": "Locataire", "role": "Interagit, loue, paie et signale des incidents"},
                    {"name": "Administrateur", "role": "Modère les contenus et pilote la recommandation"}
                ],
                "modules": [
                    {"name": "Social & Biens", "responsibility": "Publication de biens et interactions", "expected_entities": ["Utilisateur", "BienImmobilier", "Publication", "Reaction"]},
                    {"name": "Contrats & Incidents", "responsibility": "Baux, paiements et signalements photo", "expected_entities": ["ContratBail", "Paiement", "SignalementIncident", "PhotoIncident"]}
                ]
            }"#,
            // Passe 2B : Data Model Architect
            r#"{
                "entities": [
                    {"name": "Utilisateur", "attributes": [{"name": "id_utilisateur", "data_type": "INT", "primary_key": true}, {"name": "nom", "data_type": "VARCHAR(120)"}]},
                    {"name": "BienImmobilier", "attributes": [{"name": "id_bien", "data_type": "INT", "primary_key": true}, {"name": "titre", "data_type": "VARCHAR(150)"}]},
                    {"name": "Publication", "attributes": [{"name": "id_publication", "data_type": "INT", "primary_key": true}, {"name": "contenu", "data_type": "TEXT"}]},
                    {"name": "ContratBail", "attributes": [{"name": "id_bail", "data_type": "INT", "primary_key": true}, {"name": "loyer_fcfa", "data_type": "INT"}]},
                    {"name": "SignalementIncident", "attributes": [{"name": "id_signalement", "data_type": "INT", "primary_key": true}, {"name": "description", "data_type": "TEXT"}]}
                ],
                "associations": [
                    {"name": "Publier", "from_entity": "Utilisateur", "from_card": "0,n", "to_entity": "Publication", "to_card": "1,1", "attributes": []},
                    {"name": "Concerner", "from_entity": "BienImmobilier", "from_card": "0,n", "to_entity": "Publication", "to_card": "1,1", "attributes": []},
                    {"name": "Louer", "from_entity": "BienImmobilier", "from_card": "0,n", "to_entity": "ContratBail", "to_card": "1,1", "attributes": []},
                    {"name": "Signaler", "from_entity": "ContratBail", "from_card": "0,n", "to_entity": "SignalementIncident", "to_card": "1,1", "attributes": []}
                ]
            }"#,
            // Passe 2C : Coverage Critic (ajoute 2 entités manquantes : PhotoIncident + Caution)
            r#"{
                "missing_entities": [
                    {"name": "PhotoIncident", "attributes": [{"name": "id_photo", "data_type": "INT", "primary_key": true}, {"name": "url_photo", "data_type": "VARCHAR(255)"}]},
                    {"name": "Caution", "attributes": [{"name": "id_caution", "data_type": "INT", "primary_key": true}, {"name": "montant_fcfa", "data_type": "INT"}]}
                ],
                "missing_associations": [
                    {"name": "Illustrer", "from_entity": "SignalementIncident", "from_card": "0,n", "to_entity": "PhotoIncident", "to_card": "1,1", "attributes": []},
                    {"name": "Garantir", "from_entity": "ContratBail", "from_card": "0,1", "to_entity": "Caution", "to_card": "1,1", "attributes": []}
                ],
                "audit_notes": ["Ajout des preuves photo d'incident et de la caution"]
            }"#,
            // Passe 2D : App & UML Architect
            r#"{
                "use_cases": [
                    {"id": "UC01", "actor": "Proprietaire", "title": "Publier un bien sur le fil social", "includes": []},
                    {"id": "UC02", "actor": "Locataire", "title": "Signaler un incident avec photo", "includes": []}
                ],
                "sequence_flows": [
                    {"from": "Locataire", "to": "API", "message": "POST /api/signalements + photo"},
                    {"from": "API", "to": "Proprietaire", "message": "Notification temps réel incident"}
                ],
                "api_endpoints": [
                    {"method": "POST", "path": "/api/publications", "summary": "Publier un bien"},
                    {"method": "POST", "path": "/api/signalements", "summary": "Déclarer un incident photo"}
                ],
                "clarification_questions": ["Durée maximale de rétention des photos ?"]
            }"#,
            // Passe 2E : Backlog Pro Architect
            r#"{
                "sprints": [
                    {
                        "number": 1,
                        "goal": "Socle utilisateurs, biens & fil social",
                        "tasks": [
                            {
                                "key": "SOC-01",
                                "epic": "Social & Biens",
                                "task_type": "backend",
                                "title": "CRUD Biens & Publications",
                                "user_story": "En tant que propriétaire...",
                                "priority": "P0",
                                "hours": 8,
                                "story_points": 5,
                                "role": "Backend",
                                "subtasks": ["Créer migrations", "Implémenter POST /api/publications"],
                                "dependencies": [],
                                "acceptance_criteria": ["Publication visible sur le fil"]
                            }
                        ]
                    },
                    {
                        "number": 2,
                        "goal": "Contrats, cautions & signalements photo",
                        "tasks": [
                            {
                                "key": "INC-01",
                                "epic": "Contrats & Incidents",
                                "task_type": "backend",
                                "title": "Module Signalement photo",
                                "user_story": "En tant que locataire...",
                                "priority": "P0",
                                "hours": 10,
                                "story_points": 5,
                                "role": "Fullstack",
                                "subtasks": ["Upload photo sécurisé", "Notifier le bailleur"],
                                "dependencies": ["SOC-01"],
                                "acceptance_criteria": ["Upload photo + alerte bailleur"]
                            }
                        ]
                    }
                ]
            }"#,
        ]);

        let engine = SunuArchiEngine::new(
            mock,
            PromptLoader::new("."),
            LocalStore::open_in_memory().expect("db"),
        );

        let enterprise_brief = "Je veux une application de gestion locative qui se comporte comme \
            un réseau social : les propriétaires publient leurs biens, les utilisateurs réagissent \
            avec likes et commentaires, un admin modère et gère la recommandation, on ouvre une \
            discussion avec le propriétaire pour location ou vente, on gère contrat, bail, paiements, \
            caution, et le locataire signale les incidents avec photo envoyée au bailleur.";

        let bundle = engine
            .run_analysis(enterprise_brief, None)
            .await
            .expect("deep multi-pass analysis must succeed");

        assert!(bundle.sql_report.valid, "SQL errors: {:?}", bundle.sql_report.errors);
        assert_eq!(bundle.model.name, "SunuImmoSocial");
        // 5 entités de Passe 2B + 2 entités ajoutées par Coverage Critic = 7 entités
        assert_eq!(bundle.model.entities.len(), 7);
        assert_eq!(bundle.model.associations.len(), 6);
        assert!(bundle.step_logs.iter().any(|l| l.tool == "domain_decomposer"));
        assert!(bundle.step_logs.iter().any(|l| l.tool == "data_model_architect"));
        assert!(bundle.step_logs.iter().any(|l| l.tool == "coverage_critic"));
        assert!(bundle.step_logs.iter().any(|l| l.tool == "app_agile_architect"));
        assert!(bundle.artifacts.sql_ddl.contains("CREATE TABLE photoincident"));
        assert!(bundle.artifacts.sql_ddl.contains("CREATE TABLE caution"));
    }
}

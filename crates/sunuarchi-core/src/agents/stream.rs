//! Événements temps réel diffusés pendant l'exécution des 4 agents SunuArchi.
//!
//! Ces événements alimentent simultanément l'interface Desktop Tauri (`sunuarchi://stream`)
//! et les clients mobiles distants connectés en SSE (`GET /remote/events`).

use serde::{Deserialize, Serialize};

use crate::model::{AgentStepLog, AnalysisBundle};

/// Mode d'exécution diffusé au début d'un cycle multi-agents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunMode {
    /// Nouvelle analyse complète à partir d'un besoin initial.
    Analyze,
    /// Itération incrémentale sur un projet existant (`v1 → vN`).
    Refine,
}

/// Événement temps réel émis sur le bus interne `tokio::sync::broadcast`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamEvent {
    /// Début d'un cycle d'analyse ou d'affinage.
    RunStarted {
        /// Identifiant unique de cette exécution.
        run_id: String,
        /// Mode (`analyze` ou `refine`).
        mode: RunMode,
        /// Identifiant du projet cible si `mode == Refine`.
        project_id: Option<String>,
        /// Extrait du besoin ou de la consigne utilisateur.
        prompt: String,
        /// Origine de l'exécution (`"desktop"`, `"remote"`, `"api"`).
        source: String,
        /// Horodatage RFC3339.
        started_at: String,
    },
    /// Un agent vient de démarrer une étape précise.
    StageStarted {
        /// Identifiant de l'exécution.
        run_id: String,
        /// Nom de l'agent (`Orchestrateur`, `Architecte GL`, `Gestion & Ops`, `Ingénieur BDD`).
        agent: String,
        /// Outil ou étape technique.
        tool: String,
        /// Libellé lisible affiché en direct sur PC et mobile.
        label: String,
    },
    /// Une étape d'agent vient de se terminer avec sa durée mesurée.
    StageCompleted {
        /// Identifiant de l'exécution.
        run_id: String,
        /// Journal complet de l'étape.
        step: AgentStepLog,
    },
    /// Exécution terminée avec succès : le dossier complet est disponible.
    RunCompleted {
        /// Identifiant de l'exécution.
        run_id: String,
        /// Dossier d'architecture complet (modèle, diagrammes, SQL, sprints, logs).
        bundle: Box<AnalysisBundle>,
    },
    /// Exécution interrompue par une erreur métier ou réseau.
    RunFailed {
        /// Identifiant de l'exécution.
        run_id: String,
        /// Message d'erreur lisible (sans aucun secret).
        message: String,
    },
}

/// Instantané de l'exécution active (permet à un téléphone rejoignant en cours de route
/// de voir immédiatement les étapes déjà terminées et celle en cours).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveRunSnapshot {
    /// Identifiant de l'exécution en cours.
    pub run_id: String,
    /// Mode (`analyze` ou `refine`).
    pub mode: RunMode,
    /// Projet ciblé si itération.
    pub project_id: Option<String>,
    /// Brief ou consigne soumis.
    pub prompt: String,
    /// Étape actuellement en cours d'exécution.
    pub current_stage: Option<String>,
    /// Étapes déjà complétées dans cette exécution.
    pub completed_steps: Vec<AgentStepLog>,
}

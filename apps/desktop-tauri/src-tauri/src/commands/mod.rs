//! Commandes IPC Tauri exposées au frontend TypeScript/React.
//!
//! Chaque domaine fonctionnel est isolé dans son propre sous-module :
//! - [`analysis`] : orchestration des 4 agents IA.
//! - [`projects`] : consultation de la base SQLite locale et des fournisseurs LLM.
//! - [`settings`] : gestion sécurisée des clés API locales (`.env` AppData) et rechargement à chaud.
//! - [`sync`] : connecteurs Trello, ClickUp, GitHub Issues, Slack, Gmail + export disque.
//! - [`voice`] : transcription vocale Whisper.

pub mod analysis;
pub mod projects;
pub mod settings;
pub mod sync;
pub mod voice;

pub use analysis::analyze_need;
pub use projects::{
    get_project_artifacts, get_providers, list_project_tasks, list_projects, load_project_bundle,
};
pub use settings::{get_api_settings, save_api_settings, ApiSettingItem, SettingsSnapshot};
pub use sync::{export_artifacts_to_disk, get_connectors_status, sync_connectors, ExportSummary};
pub use voice::transcribe_voice;

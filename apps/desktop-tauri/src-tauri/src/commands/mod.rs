//! Commandes IPC Tauri exposées au frontend TypeScript/React.
//!
//! Chaque domaine fonctionnel est isolé dans son propre sous-module :
//! - [`analysis`] : orchestration des 4 agents IA et itération multi-tours.
//! - [`oauth`] : connexion OAuth 1-clic locale (GitHub Device Flow & Trello loopback).
//! - [`projects`] : consultation, renommage et suppression dans la base SQLite locale.
//! - [`settings`] : gestion sécurisée des clés API locales (`.env` AppData) et diagnostics live.
//! - [`sync`] : connecteurs Trello, ClickUp, GitHub Issues, Slack, Gmail + export disque.
//! - [`voice`] : transcription vocale Whisper.

pub mod analysis;
pub mod oauth;
pub mod projects;
pub mod settings;
pub mod sync;
pub mod voice;

pub use analysis::{analyze_need, refine_project};
pub use oauth::{
    list_github_repos, poll_github_device_flow, start_github_device_flow, start_trello_local_oauth,
    GitHubDeviceFlowStart, GitHubDevicePollResult, GitHubRepoChoice, TrelloLocalOAuthSession,
};
pub use projects::{
    delete_project, get_project_artifacts, get_providers, list_project_tasks, list_projects,
    load_project_bundle, rename_project,
};
pub use settings::{
    check_ollama_local, get_api_settings, save_api_settings, test_llm_provider, ApiSettingItem,
    SettingsSnapshot,
};
pub use sync::{export_artifacts_to_disk, get_connectors_status, sync_connectors, ExportSummary};
pub use voice::transcribe_voice;

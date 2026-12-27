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
pub mod remote;
pub mod settings;
pub mod sync;
pub mod voice;
pub mod workspace;

pub use analysis::{
    analyze_need, assign_team_to_project, discover_requirements, generate_tech_architecture,
    refine_project,
};
pub use oauth::{
    list_github_repos, poll_github_device_flow, start_github_device_flow, start_trello_local_oauth,
    GitHubDeviceFlowStart, GitHubDevicePollResult, GitHubRepoChoice, TrelloLocalOAuthSession,
};
pub use projects::{
    delete_project, get_project_artifacts, get_providers, list_project_tasks, list_projects,
    load_project_bundle, rename_project,
};
pub use remote::{
    get_remote_status, revoke_remote_sessions, start_remote_server, start_remote_tunnel,
    stop_remote_server, stop_remote_tunnel,
};
pub use settings::{
    check_ollama_local, get_api_settings, save_api_settings, test_llm_provider, ApiSettingItem,
    SettingsSnapshot,
};
pub use sync::{
    build_ready_to_code_pack, export_artifacts_to_disk, export_ready_to_code_pack,
    get_connectors_status, sync_connectors, ExportSummary,
};
pub use voice::transcribe_voice;
pub use workspace::{
    browse_pc_directories, create_pc_workspace_folder, create_project_container,
    generate_native_pdf, list_project_conversations, materialize_project_workspace,
    open_path_in_explorer, set_project_workspace,
};

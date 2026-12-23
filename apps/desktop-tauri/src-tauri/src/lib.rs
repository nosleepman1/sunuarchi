//! `sunuarchi-desktop` — Backend natif **Tauri v2** de l'application Desktop **SunuArchi**.
//!
//! Ce crate relie directement en mémoire l'interface utilisateur TypeScript/React au cœur
//! 100 % Rust [`sunuarchi_core`] sans serveur HTTP intermédiaire :
//!
//! - [`state::DesktopState`] : contient [`sunuarchi_core::SunuArchiEngine`], la base SQLite
//!   embarquée dans `%LOCALAPPDATA%` (en mode installé) ou le monorepo (en dev), le `.env` local
//!   et le dossier d'export.
//! - [`commands`] : commandes IPC modulaires (analyse multi-agents, projets/historique,
//!   paramètres/clés API rechargés à chaud, synchronisation Trello/ClickUp/GitHub/Slack/Gmail,
//!   export disque, vocal Whisper).

pub mod commands;
pub mod state;

use state::DesktopState;
use tauri::Manager;

/// Démarre l'application Desktop Tauri v2 avec l'état partagé [`DesktopState`]
/// résolu dans les répertoires natifs OS (`app_local_data_dir`, `resource_dir`)
/// et toutes les commandes IPC enregistrées.
///
/// # Panics
/// Termine le processus avec un message explicite si le moteur SQLite local ou
/// le runtime Tauri ne peuvent pas démarrer.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_local_data_dir().ok();
            let resource_dir = app.path().resource_dir().ok();
            let desktop_state = DesktopState::initialize_with_paths(app_data_dir, resource_dir)
                .map_err(|err| Box::new(err) as Box<dyn std::error::Error>)?;
            app.manage(desktop_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::analysis::analyze_need,
            commands::projects::get_providers,
            commands::projects::list_projects,
            commands::projects::get_project_artifacts,
            commands::projects::list_project_tasks,
            commands::projects::load_project_bundle,
            commands::settings::get_api_settings,
            commands::settings::save_api_settings,
            commands::sync::get_connectors_status,
            commands::sync::sync_connectors,
            commands::sync::export_artifacts_to_disk,
            commands::voice::transcribe_voice,
        ])
        .run(tauri::generate_context!())
        .expect("Erreur lors de l'exécution de SunuArchi Desktop");
}

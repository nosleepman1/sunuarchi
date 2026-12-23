//! Commandes IPC de consultation des projets SQLite, artefacts versionnés et fournisseurs LLM.

use sunuarchi_core::{AnalysisBundle, ArtifactRecord, ProjectRecord, ProviderInfo, TaskRecord};
use tauri::State;

use crate::state::DesktopState;

/// Retourne la liste des fournisseurs LLM disponibles dans le routeur (cloud + Ollama hors-ligne).
#[tauri::command]
pub fn get_providers(state: State<'_, DesktopState>) -> Vec<ProviderInfo> {
    state.engine.available_providers()
}

/// Liste tous les projets sauvegardés localement dans `sunuarchi.db` (du plus récent au plus ancien).
///
/// # Errors
/// Retourne une erreur si la lecture SQLite échoue.
#[tauri::command]
pub fn list_projects(state: State<'_, DesktopState>) -> Result<Vec<ProjectRecord>, String> {
    state.engine.list_projects().map_err(|err| err.to_string())
}

/// Charge tous les artefacts versionnés (MCD SVG, UML Mermaid, SQL, PlantUML, StarUML `.mdj`) d'un projet.
///
/// # Errors
/// Retourne une erreur si la lecture SQLite échoue.
#[tauri::command]
pub fn get_project_artifacts(
    state: State<'_, DesktopState>,
    project_id: String,
) -> Result<Vec<ArtifactRecord>, String> {
    state
        .engine
        .get_project_artifacts(&project_id)
        .map_err(|err| err.to_string())
}

/// Charge les tâches Agile persistées pour un projet donné.
///
/// # Errors
/// Retourne une erreur si la lecture SQLite échoue.
#[tauri::command]
pub fn list_project_tasks(
    state: State<'_, DesktopState>,
    project_id: String,
) -> Result<Vec<TaskRecord>, String> {
    state
        .engine
        .list_project_tasks(&project_id)
        .map_err(|err| err.to_string())
}

/// Recharge un [`AnalysisBundle`] complet (modèle, diagrammes, validation SQLite,
/// estimation FCFA et journaux d'agents) depuis la base locale `sunuarchi.db`.
///
/// # Errors
/// Retourne une erreur si le projet est introuvable ou si la lecture SQLite échoue.
#[tauri::command]
pub fn load_project_bundle(
    state: State<'_, DesktopState>,
    project_id: String,
) -> Result<AnalysisBundle, String> {
    state
        .engine
        .load_project_bundle(&project_id)
        .map_err(|err| err.to_string())
}

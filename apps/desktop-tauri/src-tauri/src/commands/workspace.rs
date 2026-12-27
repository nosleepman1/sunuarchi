//! Commandes IPC de gestion du dossier de travail PC (**Workspace**), multi-conversations
//! par projet, matérialisation `.agent` / `CLAUDE.md` et génération **PDF native**.

use std::path::PathBuf;

use sunuarchi_core::{
    browse_directories, create_workspace_folder, generate_native_pdf_file, open_path_in_os,
    BrowseDirectoryResult, MaterializeWorkspaceResult, NativePdfResult, ProjectRecord,
    SessionRecord,
};
use tauri::State;

use crate::state::DesktopState;

/// Explore de manière sécurisée un dossier du PC (en bloquant les répertoires système).
///
/// # Errors
/// Retourne une erreur si le chemin cible est protégé ou inaccessible.
#[tauri::command]
pub fn browse_pc_directories(path: Option<String>) -> Result<BrowseDirectoryResult, String> {
    browse_directories(path.as_deref()).map_err(|err| err.to_string())
}

/// Crée un nouveau sous-dossier de travail dans un répertoire parent autorisé du PC.
///
/// # Errors
/// Retourne une erreur si le nom est invalide ou le parent protégé.
#[tauri::command]
pub fn create_pc_workspace_folder(
    parent_dir: String,
    folder_name: String,
) -> Result<String, String> {
    create_workspace_folder(&parent_dir, &folder_name).map_err(|err| err.to_string())
}

/// Crée un conteneur Projet lié à un dossier local du PC (`workspace_dir`).
///
/// # Errors
/// Retourne une erreur si le nom ou le dossier de travail est invalide.
#[tauri::command]
pub fn create_project_container(
    state: State<'_, DesktopState>,
    name: String,
    summary: Option<String>,
    domain: Option<String>,
    workspace_dir: Option<String>,
) -> Result<ProjectRecord, String> {
    state
        .engine
        .create_project_container(
            &name,
            summary.as_deref().unwrap_or(""),
            domain.as_deref().unwrap_or("Génie Logiciel"),
            workspace_dir.as_deref(),
        )
        .map_err(|err| err.to_string())
}

/// Associe ou met à jour le dossier local du PC (`workspace_dir`) d'un projet existant.
///
/// # Errors
/// Retourne une erreur si le projet est introuvable ou si le chemin est protégé.
#[tauri::command]
pub fn set_project_workspace(
    state: State<'_, DesktopState>,
    project_id: String,
    workspace_dir: Option<String>,
) -> Result<ProjectRecord, String> {
    state
        .engine
        .set_project_workspace(&project_id, workspace_dir.as_deref())
        .map_err(|err| err.to_string())
}

/// Liste l'historique des conversations (sessions) rattachées à un projet donné.
///
/// # Errors
/// Retourne une erreur si la lecture SQLite échoue.
#[tauri::command]
pub fn list_project_conversations(
    state: State<'_, DesktopState>,
    project_id: String,
) -> Result<Vec<SessionRecord>, String> {
    state
        .engine
        .list_project_conversations(&project_id)
        .map_err(|err| err.to_string())
}

/// Matérialise dans le dossier local du projet tous les fichiers **Ready-to-Code**
/// (`AGENTS.md`, `CLAUDE.md`, `ARCHITECTURE.md`, `BACKLOG.md`, `prisma/`, `openapi.yaml`,
/// `sql/`, `.agent/`, `docs/architecture/`).
///
/// # Errors
/// Retourne une erreur si aucun dossier n'est lié ou si l'écriture échoue.
#[tauri::command]
pub fn materialize_project_workspace(
    state: State<'_, DesktopState>,
    project_id: String,
    target_dir: Option<String>,
) -> Result<MaterializeWorkspaceResult, String> {
    state
        .engine
        .materialize_project_to_workspace(&project_id, target_dir.as_deref())
        .map_err(|err| err.to_string())
}

/// Compile un document HTML (Devis commercial ou Dossier technique) en vrai fichier `.pdf`
/// via Edge/Chrome Headless, dans `workspace_dir/docs` ou `exports/pdf/`, et l'ouvre dans l'OS.
///
/// # Errors
/// Retourne une erreur si le HTML est vide ou si le répertoire cible est protégé.
#[tauri::command]
pub async fn generate_native_pdf(
    state: State<'_, DesktopState>,
    html: String,
    filename: String,
    workspace_dir: Option<String>,
    open_after: Option<bool>,
) -> Result<NativePdfResult, String> {
    let output_dir = match workspace_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(ws) => PathBuf::from(ws).join("docs"),
        None => state.export_dir.join("pdf"),
    };
    let should_open = open_after.unwrap_or(true);
    tokio::task::spawn_blocking(move || {
        generate_native_pdf_file(&html, &filename, &output_dir, should_open)
    })
    .await
    .map_err(|err| format!("Erreur tâche génération PDF : {err}"))?
    .map_err(|err| err.to_string())
}

/// Ouvre un dossier projet ou un fichier PDF directement dans l'explorateur Windows / OS.
///
/// # Errors
/// Retourne une erreur si le chemin est protégé ou n'existe pas.
#[tauri::command]
pub fn open_path_in_explorer(path: String) -> Result<(), String> {
    open_path_in_os(std::path::Path::new(&path)).map_err(|err| err.to_string())
}

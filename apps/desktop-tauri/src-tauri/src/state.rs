//! État partagé du backend Desktop Tauri (`DesktopState`).
//!
//! Encapsule le moteur [`SunuArchiEngine`] (4 agents IA + routeur Multi-LLMs + SQLite)
//! ainsi que les répertoires locaux d'export et de résolution du monorepo.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use sunuarchi_core::{CoreResult, LocalStore, MultiLlmRouter, PromptLoader, SunuArchiEngine};

/// État global injecté par Tauri dans chaque commande IPC via `tauri::State<'_, DesktopState>`.
pub struct DesktopState {
    /// Moteur multi-agents 100 % Rust partagé en mémoire.
    pub engine: SunuArchiEngine,
    /// Dossier local où sont écrits les exports de diagrammes et fichiers Dry-Run.
    pub export_dir: PathBuf,
    /// Racine du monorepo détectée (pour charger `prompts/*.md` et `knowledge/*.md`).
    pub workspace_root: PathBuf,
}

impl DesktopState {
    /// Initialise l'état Desktop en résolvant automatiquement la racine du monorepo,
    /// le fichier SQLite local (`SUNUARCHI_DB_PATH`) et le routeur Multi-LLMs depuis `.env`.
    ///
    /// # Errors
    /// Retourne une erreur si ni la base SQLite sur disque ni la base mémoire ne peuvent être ouvertes.
    pub fn initialize() -> CoreResult<Self> {
        let workspace_root = detect_workspace_root();
        let db_path = std::env::var("SUNUARCHI_DB_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| workspace_root.join("sunuarchi.db"));

        let store = match LocalStore::open(&db_path) {
            Ok(db) => db,
            Err(_) => LocalStore::open_in_memory()?,
        };

        let router = Arc::new(MultiLlmRouter::from_env());
        let engine = SunuArchiEngine::new(router, PromptLoader::new(&workspace_root), store);
        let export_dir = workspace_root.join("exports");

        Ok(Self {
            engine,
            export_dir,
            workspace_root,
        })
    }

    /// Construit un [`DesktopState`] isolé en mémoire, dédié aux tests unitaires et d'intégration.
    pub fn for_testing(
        engine: SunuArchiEngine,
        workspace_root: PathBuf,
        export_dir: PathBuf,
    ) -> Self {
        Self {
            engine,
            export_dir,
            workspace_root,
        }
    }
}

/// Remonte les dossiers parents depuis le répertoire courant pour trouver la racine contenant
/// `prompts/` ou `Cargo.toml` (utile quand Tauri est lancé depuis `apps/desktop-tauri/`).
fn detect_workspace_root() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut cursor: Option<&Path> = Some(cwd.as_path());
    while let Some(dir) = cursor {
        if dir.join("prompts").is_dir() && dir.join("contracts").is_dir() {
            return dir.to_path_buf();
        }
        cursor = dir.parent();
    }
    cwd
}

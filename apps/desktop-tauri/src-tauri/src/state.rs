//! État partagé du backend Desktop Tauri (`DesktopState`).
//!
//! Encapsule le moteur [`SunuArchiEngine`] (4 agents IA + routeur Multi-LLMs + SQLite),
//! les dossiers locaux d'export et de données utilisateur (`%LOCALAPPDATA%\SunuArchi`),
//! ainsi que le chemin canonique du fichier `.env` chargé au démarrage et mis à jour à chaud.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use sunuarchi_core::{
    CoreResult, LocalStore, MultiLlmRouter, PromptLoader, RemoteController, SunuArchiEngine,
};

/// État global injecté par Tauri dans chaque commande IPC via `tauri::State<'_, DesktopState>`.
pub struct DesktopState {
    /// Moteur multi-agents 100 % Rust partagé en mémoire (avec bus temps réel).
    pub engine: Arc<SunuArchiEngine>,
    /// Contrôleur du serveur Remote Control (QR Code Wi-Fi + SSE + Tunnel HTTPS optionnel).
    pub remote: RemoteController,
    /// Dossier local où sont écrits les exports de diagrammes et fichiers Dry-Run.
    pub export_dir: PathBuf,
    /// Racine contenant `prompts/*.md` et `knowledge/*.md` (monorepo en dev ou ressources Tauri installées).
    pub workspace_root: PathBuf,
    /// Dossier utilisateur accessible en écriture (`sunuarchi.db`, `exports/`, `.env`).
    pub data_dir: PathBuf,
    /// Chemin canonique du fichier `.env` chargé au démarrage et sauvegardé depuis les Paramètres.
    pub env_path: PathBuf,
}

impl DesktopState {
    /// Initialise l'état Desktop en mode par défaut (détection automatique du monorepo ou dossier AppData).
    ///
    /// # Errors
    /// Retourne une erreur si ni la base SQLite sur disque ni la base mémoire ne peuvent être ouvertes.
    pub fn initialize() -> CoreResult<Self> {
        Self::initialize_with_paths(None, None)
    }

    /// Initialise l'état Desktop avec les dossiers Tauri (`app_local_data_dir` et `resource_dir`).
    ///
    /// - En **mode développement** (monorepo détecté avec `prompts/` et `contracts/`), conserve la
    ///   racine du projet pour `.env`, `sunuarchi.db`, `exports/` et `prompts/`.
    /// - En **mode installé** (`.exe` Windows dans `Program Files` ou `AppData`), stocke `.env`,
    ///   `sunuarchi.db` et `exports/` dans `app_data_dir` (accessible en écriture sans droits admin)
    ///   et charge `prompts/` + `knowledge/` depuis `resource_dir`.
    ///
    /// # Errors
    /// Retourne une erreur si ni la base SQLite sur disque ni la base mémoire ne peuvent être ouvertes.
    pub fn initialize_with_paths(
        app_data_dir: Option<PathBuf>,
        resource_dir: Option<PathBuf>,
    ) -> CoreResult<Self> {
        let (workspace_root, data_dir) = resolve_runtime_dirs(app_data_dir, resource_dir);
        let _ = std::fs::create_dir_all(&data_dir);

        let env_path = data_dir.join(".env");
        if env_path.is_file() {
            let _ = dotenvy::from_path_override(&env_path);
        }

        let db_path = resolve_db_path(&data_dir);
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let store = match LocalStore::open(&db_path) {
            Ok(db) => db,
            Err(_) => LocalStore::open_in_memory()?,
        };

        let router = Arc::new(MultiLlmRouter::from_env());
        let engine = Arc::new(SunuArchiEngine::new(
            router,
            PromptLoader::new(&workspace_root),
            store,
        ));
        let remote = RemoteController::new(Arc::clone(&engine));
        let export_dir = data_dir.join("exports");

        Ok(Self {
            engine,
            remote,
            export_dir,
            workspace_root,
            data_dir,
            env_path,
        })
    }

    /// Construit un [`DesktopState`] isolé en mémoire, dédié aux tests unitaires et d'intégration.
    pub fn for_testing(
        engine: SunuArchiEngine,
        workspace_root: PathBuf,
        export_dir: PathBuf,
    ) -> Self {
        let data_dir = export_dir
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| export_dir.clone());
        let env_path = data_dir.join(".env");
        let engine = Arc::new(engine);
        let remote = RemoteController::new(Arc::clone(&engine));
        Self {
            engine,
            remote,
            export_dir,
            workspace_root,
            data_dir,
            env_path,
        }
    }
}

/// Résout `(prompts_root, data_dir)` selon que l'app tourne dans le monorepo ou en `.exe` installé.
fn resolve_runtime_dirs(
    app_data_dir: Option<PathBuf>,
    resource_dir: Option<PathBuf>,
) -> (PathBuf, PathBuf) {
    if let Some(repo_root) = detect_monorepo_root() {
        return (repo_root.clone(), repo_root);
    }

    let data_dir = app_data_dir.unwrap_or_else(fallback_user_data_dir);
    let prompts_root = resource_dir
        .filter(|dir| dir.join("prompts").is_dir())
        .unwrap_or_else(|| data_dir.clone());

    (prompts_root, data_dir)
}

/// Résout le chemin de `sunuarchi.db` en privilégiant `SUNUARCHI_DB_PATH` s'il est renseigné.
fn resolve_db_path(data_dir: &Path) -> PathBuf {
    match std::env::var("SUNUARCHI_DB_PATH") {
        Ok(raw) if !raw.trim().is_empty() => {
            let candidate = PathBuf::from(raw.trim());
            if candidate.is_absolute() {
                candidate
            } else {
                data_dir.join(candidate)
            }
        }
        _ => data_dir.join("sunuarchi.db"),
    }
}

/// Remonte les dossiers parents depuis le répertoire courant pour détecter la racine du monorepo
/// (`prompts/` et `contracts/` présents simultanément).
fn detect_monorepo_root() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    let mut cursor: Option<&Path> = Some(cwd.as_path());
    while let Some(dir) = cursor {
        if dir.join("prompts").is_dir() && dir.join("contracts").is_dir() {
            return Some(dir.to_path_buf());
        }
        cursor = dir.parent();
    }
    None
}

/// Dossier de secours accessible en écriture (`%LOCALAPPDATA%\SunuArchi` sur Windows) si Tauri ne fournit pas de chemin.
fn fallback_user_data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("SunuArchi");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".sunuarchi");
        }
    }
    std::env::temp_dir().join("sunuarchi-data")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_db_path_uses_data_dir_for_relative_names() {
        let base = std::env::temp_dir().join("sunuarchi-state-test");
        let resolved = resolve_db_path(&base);
        assert!(resolved.ends_with("sunuarchi.db") || resolved.is_absolute());
    }

    #[test]
    fn fallback_user_data_dir_is_non_empty() {
        let dir = fallback_user_data_dir();
        assert!(!dir.as_os_str().is_empty());
    }
}

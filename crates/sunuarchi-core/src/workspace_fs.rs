//! Gestion sécurisée du dossier de travail local (**Workspace**) par projet SunuArchi.
//!
//! Permet depuis le Desktop ou le téléphone (Remote) de :
//! - Parcourir les dossiers autorisés sur le PC hôte sans jamais exposer les répertoires système.
//! - Créer un nouveau dossier de travail dédié à un projet.
//! - Matérialiser directement dans ce dossier tout l'environnement **Ready-to-Code**
//!   (`AGENTS.md`, `CLAUDE.md`, `ARCHITECTURE.md`, `BACKLOG.md`, `prisma/`, `openapi.yaml`,
//!   `sql/`, `.agent/`, `docs/architecture/`) prêt à ouvrir dans Antigravity, Claude Code ou Cursor.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::diagrams::generate_ready_to_code_pack;
use crate::error::{CoreError, CoreResult};
use crate::model::{sanitize_ident, AnalysisBundle};

/// Entrée d'un dossier retournée par [`browse_directories`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}

/// Résultat d'exploration d'un répertoire local du PC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseDirectoryResult {
    pub current_path: String,
    pub parent_path: Option<String>,
    pub entries: Vec<DirectoryEntry>,
    pub quick_roots: Vec<DirectoryEntry>,
}

/// Résumé d'une matérialisation complète de workspace projet sur disque.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterializeWorkspaceResult {
    pub workspace_dir: String,
    pub files_written: Vec<String>,
    pub total_bytes: usize,
}

/// Retourne le répertoire de départ par défaut pour parcourir les projets du PC.
pub fn default_projects_root() -> PathBuf {
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let h = PathBuf::from(home.trim());
        for candidate in ["Projects", "PROJECTS", "Documents", "Desktop"] {
            let p = h.join(candidate);
            if p.is_dir() {
                return p;
            }
        }
        if h.is_dir() {
            return h;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn quick_root_entries() -> Vec<DirectoryEntry> {
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(DirectoryEntry {
            name: "Dossier courant".to_string(),
            path: cwd.to_string_lossy().to_string(),
            is_dir: true,
        });
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let h = PathBuf::from(home.trim());
        if h.is_dir() {
            roots.push(DirectoryEntry {
                name: "Accueil utilisateur".to_string(),
                path: h.to_string_lossy().to_string(),
                is_dir: true,
            });
            for sub in ["Desktop", "Documents", "Projects"] {
                let p = h.join(sub);
                if p.is_dir() {
                    roots.push(DirectoryEntry {
                        name: sub.to_string(),
                        path: p.to_string_lossy().to_string(),
                        is_dir: true,
                    });
                }
            }
        }
    }
    roots
}

/// Vérifie qu'un chemin cible n'est pas un répertoire système critique (Windows / POSIX).
pub fn validate_safe_workspace_path(path: &Path) -> CoreResult<PathBuf> {
    let raw = path.to_string_lossy().trim().to_string();
    if raw.is_empty() || raw.contains('\0') {
        return Err(CoreError::InvalidInput(
            "Chemin de dossier de travail vide ou invalide.".to_string(),
        ));
    }
    let lower = raw.replace('/', "\\").to_lowercase();
    let forbidden_prefixes = [
        "c:\\windows",
        "c:\\program files",
        "c:\\programdata",
        "\\etc",
        "\\usr",
        "\\bin",
        "\\sbin",
        "\\var",
        "\\sys",
        "\\proc",
    ];
    for prefix in forbidden_prefixes {
        if lower == prefix || lower.starts_with(&format!("{prefix}\\")) {
            return Err(CoreError::InvalidInput(
                "Accès refusé à un répertoire système protégé.".to_string(),
            ));
        }
    }
    Ok(PathBuf::from(raw))
}

/// Liste les sous-dossiers d'un chemin du PC (limité aux répertoires pour la sécurité).
pub fn browse_directories(requested: Option<&str>) -> CoreResult<BrowseDirectoryResult> {
    let target = match requested.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => validate_safe_workspace_path(Path::new(raw))?,
        None => default_projects_root(),
    };

    if !target.is_dir() {
        return Err(CoreError::NotFound(format!(
            "Dossier introuvable : {}",
            target.display()
        )));
    }

    let canonical = target.canonicalize().unwrap_or(target);
    let clean_current = strip_windows_verbatim_prefix(&canonical);
    let parent_path = clean_current
        .parent()
        .map(|p| p.to_string_lossy().to_string());

    let mut entries = Vec::new();
    let rd = std::fs::read_dir(&clean_current)?;
    for item in rd.flatten() {
        let p = item.path();
        if !p.is_dir() {
            continue;
        }
        let name = item.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name.eq_ignore_ascii_case("node_modules") || name == "target" {
            continue;
        }
        entries.push(DirectoryEntry {
            name,
            path: p.to_string_lossy().to_string(),
            is_dir: true,
        });
    }
    entries.sort_by_key(|a| a.name.to_lowercase());
    entries.truncate(120);

    Ok(BrowseDirectoryResult {
        current_path: clean_current.to_string_lossy().to_string(),
        parent_path,
        entries,
        quick_roots: quick_root_entries(),
    })
}

/// Crée un nouveau sous-dossier projet sûr dans `parent_dir`.
pub fn create_workspace_folder(parent_dir: &str, folder_name: &str) -> CoreResult<String> {
    let parent = validate_safe_workspace_path(Path::new(parent_dir))?;
    if !parent.is_dir() {
        return Err(CoreError::NotFound(format!(
            "Dossier parent introuvable : {}",
            parent.display()
        )));
    }
    let clean_name = sanitize_folder_name(folder_name)?;
    let full = parent.join(&clean_name);
    validate_safe_workspace_path(&full)?;
    std::fs::create_dir_all(&full)?;
    let canonical = full.canonicalize().unwrap_or(full);
    Ok(strip_windows_verbatim_prefix(&canonical)
        .to_string_lossy()
        .to_string())
}

fn sanitize_folder_name(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.contains('\0')
    {
        return Err(CoreError::InvalidInput(
            "Nom de dossier invalide (sans /, \\, : ni ..).".to_string(),
        ));
    }
    let cleaned: String = trimmed
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let final_name = cleaned.trim().trim_matches('.').to_string();
    if final_name.is_empty() {
        return Err(CoreError::InvalidInput(
            "Nom de dossier invalide après nettoyage.".to_string(),
        ));
    }
    Ok(final_name)
}

fn strip_windows_verbatim_prefix(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path.to_path_buf()
    }
}

/// Matérialise tout le projet dans `target_dir` : Ready-to-Code (`AGENTS.md`, `CLAUDE.md`,
/// `ARCHITECTURE.md`, `BACKLOG.md`, `prisma/schema.prisma`, `openapi.yaml`, `sql/`),
/// règles `.agent/` (Antigravity / Claude Code / Codex) et diagrammes `docs/architecture/`.
pub fn materialize_project_workspace(
    bundle: &AnalysisBundle,
    target_dir: &Path,
) -> CoreResult<MaterializeWorkspaceResult> {
    let root = validate_safe_workspace_path(target_dir)?;
    std::fs::create_dir_all(&root)?;

    let mut files_written = Vec::new();
    let mut total_bytes = 0_usize;

    let mut write_rel = |rel: &str, content: &str| -> CoreResult<()> {
        let dest = root.join(rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&dest, content)?;
        total_bytes += content.len();
        files_written.push(rel.replace('\\', "/"));
        Ok(())
    };

    // 1. Pack Ready-to-Code (AGENTS.md, CLAUDE.md, ARCHITECTURE.md, prisma/, openapi.yaml, BACKLOG.md, sql/)
    let pack = generate_ready_to_code_pack(bundle);
    for file in &pack.files {
        write_rel(&file.path, &file.content)?;
    }

    // 2. Dossier .agent/ (règles d'architecture prêtes pour Antigravity, Claude Code & Codex)
    let stack_summary = bundle
        .model
        .tech_architecture
        .as_ref()
        .map(|a| {
            let layers: Vec<String> = a
                .layers
                .iter()
                .map(|l| format!("- **{}** : {} ({})", l.layer, l.technology, l.purpose))
                .collect();
            format!(
                "### Architecture recommandée\n- **Style :** {}\n- **Cache / Redis :** {}\n\n### Stack\n{}",
                a.architecture_style,
                a.caching_strategy,
                layers.join("\n")
            )
        })
        .unwrap_or_else(|| "- Architecture à confirmer via l'Agent 05 SunuArchi.".to_string());

    let agent_rule = format!(
        "# Règles d'architecture SunuArchi — {}\n\n\
         Ce dossier de travail a été initialisé automatiquement par **SunuArchi**.\n\
         Avant toute modification de schéma ou de route API, respecter impérativement :\n\
         1. Le modèle de données 3FN défini dans `prisma/schema.prisma` et validé dans `sql/schema.sql`.\n\
         2. Le contrat REST défini dans `openapi.yaml`.\n\
         3. L'ordre de livraison et les critères d'acceptation définis dans `BACKLOG.md`.\n\n\
         {}\n",
        bundle.model.name, stack_summary
    );
    write_rel(".agent/rules/sunuarchi-architecture.md", &agent_rule)?;
    write_rel(
        ".agent/README.md",
        &format!(
            "# Workspace SunuArchi — {}\n\n\
             - `AGENTS.md` / `CLAUDE.md` : instructions prêtes pour Antigravity, Claude Code, Codex.\n\
             - `ARCHITECTURE.md` : blueprint technique, cache Redis, ADR & budget Cloud.\n\
             - `docs/architecture/` : MCD Merise SVG, UML Mermaid, PlantUML et StarUML (.mdj).\n\
             - `prisma/schema.prisma` & `openapi.yaml` : contrats ORM et API REST.\n",
            bundle.model.name
        ),
    )?;

    // 3. Diagrammes d'architecture complets dans docs/architecture/
    let slug = sanitize_ident(&bundle.model.name);
    write_rel(
        &format!("docs/architecture/{slug}_mcd_merise.svg"),
        &bundle.artifacts.merise_mcd_svg,
    )?;
    write_rel(
        "docs/architecture/class-diagram.mmd",
        &bundle.artifacts.mermaid_class,
    )?;
    write_rel(
        "docs/architecture/sequence-diagram.mmd",
        &bundle.artifacts.mermaid_sequence,
    )?;
    write_rel(
        "docs/architecture/er-diagram.mmd",
        &bundle.artifacts.mermaid_er,
    )?;
    write_rel(
        "docs/architecture/architecture.puml",
        &bundle.artifacts.plantuml,
    )?;
    write_rel(
        "docs/architecture/project.mdj",
        &bundle.artifacts.staruml_mdj,
    )?;

    let canonical = root.canonicalize().unwrap_or(root);
    Ok(MaterializeWorkspaceResult {
        workspace_dir: strip_windows_verbatim_prefix(&canonical)
            .to_string_lossy()
            .to_string(),
        files_written,
        total_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn rejects_system_directories_and_traversal_names() {
        assert!(validate_safe_workspace_path(Path::new(r"C:\Windows\System32")).is_err());
        assert!(sanitize_folder_name("../evil").is_err());
        assert!(sanitize_folder_name("sub/dir").is_err());
        assert_eq!(
            sanitize_folder_name("Immo Prestige v2").expect("clean"),
            "Immo Prestige v2"
        );
    }

    #[test]
    fn creates_and_browses_workspace_folder_safely() {
        let dir = tempdir().expect("tempdir");
        let created = create_workspace_folder(&dir.path().to_string_lossy(), "mon_projet_gl")
            .expect("create folder");
        assert!(Path::new(&created).is_dir());

        let listed = browse_directories(Some(&dir.path().to_string_lossy())).expect("browse");
        assert!(listed.entries.iter().any(|e| e.name == "mon_projet_gl"));
    }
}

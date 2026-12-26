//! Commandes IPC de synchronisation externe (**Trello, ClickUp, GitHub Issues, Slack, Gmail**)
//! et d'export complet du pack d'artefacts sur disque.

use serde::Serialize;
use sunuarchi_core::model::sanitize_ident;
use sunuarchi_core::{
    connectors_status, execute_sync, generate_ready_to_code_pack, write_ready_to_code_pack,
    AnalysisBundle, ConnectorStatus, ReadyToCodePack, SyncOutcome, SyncRequest,
};
use tauri::State;

use crate::state::DesktopState;

/// Résumé d'un export complet des artefacts sur le disque local.
#[derive(Debug, Clone, Serialize)]
pub struct ExportSummary {
    /// Dossier cible où les fichiers ont été écrits.
    pub output_dir: String,
    /// Liste des noms de fichiers créés (`model.json`, `schema.sql`, `seed.sql`, `mcd_merise.svg`,
    /// `uml_classes.mmd`, `mld_er.mmd`, `uml_sequence.mmd`, `uml_activity.mmd`, `architecture.puml`, `project.mdj`).
    pub files: Vec<String>,
}

/// Retourne l'état de configuration des 5 connecteurs externes (Trello, ClickUp,
/// GitHub Issues, Slack, Gmail) sans exposer aucune clé ni secret.
#[tauri::command]
pub fn get_connectors_status() -> Vec<ConnectorStatus> {
    connectors_status()
}

/// Synchronise le projet vers les connecteurs sélectionnés (Trello, ClickUp, GitHub Issues, Slack, Gmail).
///
/// Impose `request.confirmed == true` (*Human-in-the-Loop*) et bascule automatiquement
/// en mode *Dry-Run* (export local dans `exports/`) si une clé manque ou en absence de réseau.
///
/// # Errors
/// Retourne une erreur si la confirmation humaine n'est pas validée.
#[tauri::command]
pub async fn sync_connectors(
    state: State<'_, DesktopState>,
    bundle: AnalysisBundle,
    request: SyncRequest,
) -> Result<Vec<SyncOutcome>, String> {
    execute_sync(&bundle, &request, &state.export_dir)
        .await
        .map_err(|err| err.to_string())
}

/// Exporte tous les fichiers techniques du projet (`model.json`, `schema.sql`, `seed.sql`,
/// `mcd_merise.svg`, `uml_classes.mmd`, `mld_er.mmd`, `uml_sequence.mmd`, `uml_activity.mmd`,
/// `architecture.puml`, `project.mdj`) dans `exports/<nom_projet>/`.
///
/// # Errors
/// Retourne une erreur d'écriture disque si le dossier cible n'est pas accessible.
#[tauri::command]
pub fn export_artifacts_to_disk(
    state: State<'_, DesktopState>,
    bundle: AnalysisBundle,
) -> Result<ExportSummary, String> {
    let slug = sanitize_ident(&bundle.model.name);
    let target_dir = state.export_dir.join(&slug);
    std::fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Création du dossier d'export impossible : {e}"))?;

    let model_json = serde_json::to_string_pretty(&bundle.model)
        .map_err(|e| format!("Sérialisation JSON impossible : {e}"))?;

    let entries = [
        ("model.json", model_json.as_str()),
        ("schema.sql", bundle.artifacts.sql_ddl.as_str()),
        ("seed.sql", bundle.artifacts.sql_seed.as_str()),
        ("mcd_merise.svg", bundle.artifacts.merise_mcd_svg.as_str()),
        ("uml_classes.mmd", bundle.artifacts.mermaid_class.as_str()),
        ("mld_er.mmd", bundle.artifacts.mermaid_er.as_str()),
        (
            "uml_sequence.mmd",
            bundle.artifacts.mermaid_sequence.as_str(),
        ),
        (
            "uml_activity.mmd",
            bundle.artifacts.mermaid_activity.as_str(),
        ),
        ("architecture.puml", bundle.artifacts.plantuml.as_str()),
        ("project.mdj", bundle.artifacts.staruml_mdj.as_str()),
    ];

    let mut files = Vec::with_capacity(entries.len() + 7);
    for (filename, content) in entries {
        std::fs::write(target_dir.join(filename), content)
            .map_err(|e| format!("Écriture de {filename} impossible : {e}"))?;
        files.push(filename.to_string());
    }

    let rtc_pack = generate_ready_to_code_pack(&bundle);
    let (_, rtc_files) = write_ready_to_code_pack(&rtc_pack, &state.export_dir)
        .map_err(|e| format!("Export Ready-to-Code impossible : {e}"))?;
    for f in rtc_files {
        files.push(format!("ready-to-code/{f}"));
    }

    Ok(ExportSummary {
        output_dir: target_dir.to_string_lossy().to_string(),
        files,
    })
}

/// Génère en mémoire (0 appel LLM) le pack **Ready-to-Code** complet (`AGENTS.md`, `CLAUDE.md`,
/// `prisma/schema.prisma`, `openapi.yaml`, `BACKLOG.md`, `sql/schema.sql`, `sql/seed.sql`)
/// pour prévisualisation ou copie instantanée dans l'interface Desktop.
#[tauri::command]
pub fn build_ready_to_code_pack(bundle: AnalysisBundle) -> ReadyToCodePack {
    generate_ready_to_code_pack(&bundle)
}

/// Exporte le pack **Ready-to-Code** complet sur disque dans `exports/<slug>/ready-to-code/`
/// prêt à être ouvert directement dans Antigravity, Claude Code, Codex ou VS Code.
///
/// # Errors
/// Retourne un message d'erreur si la création du dossier ou l'écriture disque échoue.
#[tauri::command]
pub fn export_ready_to_code_pack(
    state: State<'_, DesktopState>,
    bundle: AnalysisBundle,
) -> Result<ExportSummary, String> {
    let pack = generate_ready_to_code_pack(&bundle);
    let (dir, files) = write_ready_to_code_pack(&pack, &state.export_dir)
        .map_err(|e| format!("Export Ready-to-Code impossible : {e}"))?;
    Ok(ExportSummary {
        output_dir: dir.to_string_lossy().to_string(),
        files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_connectors_status_returns_all_five_connectors() {
        let statuses = get_connectors_status();
        assert_eq!(statuses.len(), 5);
    }
}

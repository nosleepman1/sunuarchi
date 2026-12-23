//! Connecteur **Trello REST API** avec bascule automatique en mode *Dry-Run*.

use std::path::Path;
use std::time::Duration;

use reqwest::Client;
use serde_json::json;

use crate::connectors::{write_dry_run_file, SyncOutcome, SyncTarget};
use crate::llm::providers::non_empty_env;
use crate::model::{sanitize_ident, AnalysisBundle};

/// Pousse les Sprints et User Stories vers un vrai tableau **Trello** via REST API.
/// Si `TRELLO_API_KEY`/`TRELLO_TOKEN` manquent ou si le réseau échoue, génère un export JSON local.
pub(crate) async fn sync_trello(bundle: &AnalysisBundle, export_dir: &Path) -> SyncOutcome {
    let payload = build_trello_export_json(bundle);
    let (Some(api_key), Some(token)) = (
        non_empty_env("TRELLO_API_KEY"),
        non_empty_env("TRELLO_TOKEN"),
    ) else {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &payload,
            "Clés TRELLO absentes : export local généré",
        );
    };

    match push_live(&api_key, &token, bundle).await {
        Ok((board_url, cards_created)) => SyncOutcome {
            target: SyncTarget::Trello,
            mode: "live".to_string(),
            url: Some(board_url),
            exported_file: None,
            detail: format!(
                "Board Trello créé avec {cards_created} carte(s) réparties par sprint."
            ),
        },
        Err(err) => dry_run(
            export_dir,
            &bundle.model.name,
            &payload,
            &format!("Mode secours hors-ligne ({err}) : export local généré"),
        ),
    }
}

async fn push_live(
    api_key: &str,
    token: &str,
    bundle: &AnalysisBundle,
) -> Result<(String, usize), String> {
    let client = Client::new();
    let board_name = format!("SunuArchi — {}", bundle.model.name);
    let board_resp = client
        .post("https://api.trello.com/1/boards/")
        .timeout(Duration::from_secs(15))
        .query(&[
            ("name", board_name.as_str()),
            ("defaultLists", "false"),
            ("key", api_key),
            ("token", token),
        ])
        .send()
        .await
        .map_err(|e| e.without_url().to_string())?;

    if !board_resp.status().is_success() {
        return Err(format!("Trello board HTTP {}", board_resp.status()));
    }
    let board: serde_json::Value = board_resp
        .json()
        .await
        .map_err(|e| e.without_url().to_string())?;
    let board_id = board["id"]
        .as_str()
        .ok_or_else(|| "ID board Trello absent".to_string())?;
    let board_url = board["url"].as_str().unwrap_or_default().to_string();

    let mut cards_created = 0_usize;
    for sprint in &bundle.model.sprints {
        let list_name = format!("Sprint {} — {}", sprint.number, sprint.goal);
        let list_resp = client
            .post("https://api.trello.com/1/lists")
            .timeout(Duration::from_secs(15))
            .query(&[
                ("name", list_name.as_str()),
                ("idBoard", board_id),
                ("pos", "bottom"),
                ("key", api_key),
                ("token", token),
            ])
            .send()
            .await
            .map_err(|e| e.without_url().to_string())?;

        if !list_resp.status().is_success() {
            return Err(format!("Trello list HTTP {}", list_resp.status()));
        }
        let list_val: serde_json::Value = list_resp
            .json()
            .await
            .map_err(|e| e.without_url().to_string())?;
        let Some(list_id) = list_val["id"].as_str() else {
            continue;
        };

        for task in &sprint.tasks {
            let desc = format!(
                "**User Story :** {}\n\n**Priorité :** {} · **Estimation :** {}h · **Rôle :** {}\n\n**Critères d'acceptation :**\n{}",
                task.user_story,
                task.priority.as_str(),
                task.hours,
                task.role,
                task.acceptance_criteria
                    .iter()
                    .map(|c| format!("- [ ] {c}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            let card_title = format!("[{}] {}", task.priority.as_str(), task.title);
            let card_resp = client
                .post("https://api.trello.com/1/cards")
                .timeout(Duration::from_secs(15))
                .query(&[
                    ("idList", list_id),
                    ("name", card_title.as_str()),
                    ("desc", desc.as_str()),
                    ("key", api_key),
                    ("token", token),
                ])
                .send()
                .await
                .map_err(|e| e.without_url().to_string())?;

            if card_resp.status().is_success() {
                cards_created += 1;
            }
        }
    }

    Ok((board_url, cards_created))
}

/// Construit l'export JSON structuré d'un tableau Trello pour le mode *Dry-Run*.
pub fn build_trello_export_json(bundle: &AnalysisBundle) -> String {
    let lists: Vec<_> = bundle
        .model
        .sprints
        .iter()
        .map(|s| {
            json!({
                "name": format!("Sprint {} — {}", s.number, s.goal),
                "cards": s.tasks.iter().map(|t| json!({
                    "name": format!("[{}] {}", t.priority.as_str(), t.title),
                    "desc": t.user_story,
                    "hours": t.hours,
                    "role": t.role,
                    "checklist": t.acceptance_criteria
                })).collect::<Vec<_>>()
            })
        })
        .collect();

    serde_json::to_string_pretty(&json!({
        "board": format!("SunuArchi — {}", bundle.model.name),
        "lists": lists
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

fn dry_run(export_dir: &Path, project_name: &str, payload: &str, reason: &str) -> SyncOutcome {
    let filename = format!("{}_trello_board.json", sanitize_ident(project_name));
    let saved = write_dry_run_file(export_dir, &filename, payload);
    SyncOutcome {
        target: SyncTarget::Trello,
        mode: "dry_run".to_string(),
        url: None,
        exported_file: saved,
        detail: reason.to_string(),
    }
}

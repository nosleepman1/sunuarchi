//! Connecteur **Trello REST API** avec labels d'Epics, checklists natives,
//! assignation des membres par e-mail/handle et bascule automatique en mode *Dry-Run*.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use reqwest::Client;
use serde_json::{json, Value};

use crate::connectors::{write_dry_run_file, SyncOutcome, SyncTarget};
use crate::llm::providers::non_empty_env;
use crate::model::{sanitize_ident, AnalysisBundle, SprintTask};

/// Pousse les Sprints, Epics, Checklists et assignations vers un vrai tableau **Trello**.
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
        Ok((board_url, cards_created, checklists_created)) => SyncOutcome {
            target: SyncTarget::Trello,
            mode: "live".to_string(),
            url: Some(board_url),
            exported_file: None,
            detail: format!(
                "Board Trello créé avec {cards_created} carte(s) et {checklists_created} checklist(s) réparties par sprint."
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
) -> Result<(String, usize, usize), String> {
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
    let board: Value = board_resp
        .json()
        .await
        .map_err(|e| e.without_url().to_string())?;
    let board_id = board["id"]
        .as_str()
        .ok_or_else(|| "ID board Trello absent".to_string())?;
    let board_url = board["url"].as_str().unwrap_or_default().to_string();

    let member_map = resolve_board_members(&client, board_id, api_key, token).await;
    let label_map = create_epic_labels(&client, board_id, api_key, token, bundle).await;

    let mut cards_created = 0_usize;
    let mut checklists_created = 0_usize;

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
        let list_val: Value = list_resp
            .json()
            .await
            .map_err(|e| e.without_url().to_string())?;
        let Some(list_id) = list_val["id"].as_str() else {
            continue;
        };

        for task in &sprint.tasks {
            let desc = format_trello_card_description(task);
            let key_prefix = if task.key.trim().is_empty() {
                String::new()
            } else {
                format!("[{}] ", task.key.trim())
            };
            let card_title = format!("{key_prefix}[{}] {}", task.priority.as_str(), task.title);

            let mut query_params: Vec<(&str, String)> = vec![
                ("idList", list_id.to_string()),
                ("name", card_title),
                ("desc", desc),
                ("key", api_key.to_string()),
                ("token", token.to_string()),
            ];
            if let Some(label_id) = label_map.get(task.epic.trim()) {
                query_params.push(("idLabels", label_id.clone()));
            }
            if let Some(member_id) = lookup_member_id(&member_map, &task.assignee_email) {
                query_params.push(("idMembers", member_id));
            }

            let card_resp = client
                .post("https://api.trello.com/1/cards")
                .timeout(Duration::from_secs(15))
                .query(&query_params)
                .send()
                .await
                .map_err(|e| e.without_url().to_string())?;

            if card_resp.status().is_success() {
                cards_created += 1;
                if let Ok(card_val) = card_resp.json::<Value>().await {
                    if let Some(card_id) = card_val["id"].as_str() {
                        let items = if !task.subtasks.is_empty() {
                            &task.subtasks
                        } else {
                            &task.acceptance_criteria
                        };
                        if !items.is_empty()
                            && attach_trello_checklist(&client, card_id, items, api_key, token)
                                .await
                        {
                            checklists_created += 1;
                        }
                    }
                }
            }
        }
    }

    Ok((board_url, cards_created, checklists_created))
}

async fn resolve_board_members(
    client: &Client,
    board_id: &str,
    api_key: &str,
    token: &str,
) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let url = format!("https://api.trello.com/1/boards/{board_id}/members");
    let Ok(resp) = client
        .get(&url)
        .timeout(Duration::from_secs(10))
        .query(&[("key", api_key), ("token", token)])
        .send()
        .await
    else {
        return map;
    };
    let Ok(members) = resp.json::<Vec<Value>>().await else {
        return map;
    };
    for m in members {
        let Some(id) = m["id"].as_str() else {
            continue;
        };
        if let Some(username) = m["username"].as_str() {
            map.insert(username.to_lowercase(), id.to_string());
        }
        if let Some(email) = m["email"].as_str() {
            map.insert(email.to_lowercase(), id.to_string());
        }
    }
    map
}

fn lookup_member_id(map: &HashMap<String, String>, assignee_email: &str) -> Option<String> {
    let clean = assignee_email.trim().to_lowercase();
    if clean.is_empty() {
        return None;
    }
    if let Some(id) = map.get(&clean) {
        return Some(id.clone());
    }
    clean
        .split('@')
        .next()
        .and_then(|local| map.get(local))
        .cloned()
}

async fn create_epic_labels(
    client: &Client,
    board_id: &str,
    api_key: &str,
    token: &str,
    bundle: &AnalysisBundle,
) -> HashMap<String, String> {
    const COLORS: &[&str] = &[
        "blue", "green", "orange", "purple", "sky", "lime", "pink", "yellow", "red",
    ];
    let mut map = HashMap::new();
    let mut color_idx = 0_usize;

    for sprint in &bundle.model.sprints {
        for task in &sprint.tasks {
            let epic = task.epic.trim();
            if epic.is_empty() || map.contains_key(epic) {
                continue;
            }
            let color = COLORS[color_idx % COLORS.len()];
            color_idx += 1;
            let Ok(resp) = client
                .post("https://api.trello.com/1/labels")
                .timeout(Duration::from_secs(10))
                .query(&[
                    ("name", epic),
                    ("color", color),
                    ("idBoard", board_id),
                    ("key", api_key),
                    ("token", token),
                ])
                .send()
                .await
            else {
                continue;
            };
            if let Ok(val) = resp.json::<Value>().await {
                if let Some(id) = val["id"].as_str() {
                    map.insert(epic.to_string(), id.to_string());
                }
            }
        }
    }
    map
}

async fn attach_trello_checklist(
    client: &Client,
    card_id: &str,
    items: &[String],
    api_key: &str,
    token: &str,
) -> bool {
    let url = format!("https://api.trello.com/1/cards/{card_id}/checklists");
    let Ok(resp) = client
        .post(&url)
        .timeout(Duration::from_secs(10))
        .query(&[
            ("name", "Sous-tâches & Validation"),
            ("key", api_key),
            ("token", token),
        ])
        .send()
        .await
    else {
        return false;
    };
    let Ok(val) = resp.json::<Value>().await else {
        return false;
    };
    let Some(checklist_id) = val["id"].as_str() else {
        return false;
    };
    for item in items.iter().take(6) {
        let item_url = format!("https://api.trello.com/1/checklists/{checklist_id}/checkItems");
        let _ = client
            .post(&item_url)
            .timeout(Duration::from_secs(8))
            .query(&[
                ("name", item.as_str()),
                ("key", api_key),
                ("token", token),
            ])
            .send()
            .await;
    }
    true
}

fn format_trello_card_description(task: &SprintTask) -> String {
    let mut lines = vec![format!("**User Story :** {}", task.user_story)];
    let mut meta = vec![
        format!("**Priorité :** {}", task.priority.as_str()),
        format!("**Charge :** {}h ({} pts)", task.hours, task.story_points),
        format!("**Rôle :** {}", task.role),
    ];
    if !task.epic.trim().is_empty() {
        meta.push(format!("**Epic :** {}", task.epic.trim()));
    }
    if !task.task_type.trim().is_empty() {
        meta.push(format!("**Type :** {}", task.task_type.trim()));
    }
    if !task.assignee_email.trim().is_empty() {
        meta.push(format!("**Assigné à :** {}", task.assignee_email.trim()));
    }
    lines.push(meta.join(" · "));

    if !task.dependencies.is_empty() {
        lines.push(format!(
            "**Dépendances :** {}",
            task.dependencies.join(", ")
        ));
    }
    if !task.acceptance_criteria.is_empty() {
        let crit = task
            .acceptance_criteria
            .iter()
            .map(|c| format!("- [ ] {c}"))
            .collect::<Vec<_>>()
            .join("\n");
        lines.push(format!("**Critères d'acceptation :**\n{crit}"));
    }
    lines.join("\n\n")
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
                    "key": t.key,
                    "epic": t.epic,
                    "task_type": t.task_type,
                    "name": format!("[{}] {}", t.priority.as_str(), t.title),
                    "desc": t.user_story,
                    "hours": t.hours,
                    "story_points": t.story_points,
                    "role": t.role,
                    "assignee_email": t.assignee_email,
                    "dependencies": t.dependencies,
                    "subtasks": t.subtasks,
                    "checklist": t.acceptance_criteria
                })).collect::<Vec<_>>()
            })
        })
        .collect();

    serde_json::to_string_pretty(&json!({
        "board": format!("SunuArchi — {}", bundle.model.name),
        "team_members": bundle.model.team_members,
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

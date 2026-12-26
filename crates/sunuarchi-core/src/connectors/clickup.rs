//! Connecteur **ClickUp REST API v2** avec résolution automatique des assignés par e-mail,
//! création des checklists natives, validation stricte de `list_id` et bascule *Dry-Run*.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use reqwest::Client;
use serde_json::{json, Value};

use crate::connectors::{write_dry_run_file, SyncOutcome, SyncTarget};
use crate::llm::providers::non_empty_env;
use crate::model::{sanitize_ident, AnalysisBundle, Priority, SprintTask};

/// Longueur maximale autorisée pour un identifiant de liste ClickUp.
const MAX_CLICKUP_LIST_ID_LEN: usize = 64;

#[derive(Debug)]
pub(crate) enum ClickUpPushError {
    Initial(String),
    Partial {
        created: usize,
        total: usize,
        url: Option<String>,
        error: String,
    },
}

/// Pousse les Sprints, Epics, Checklists et assignations par e-mail vers une liste **ClickUp**
/// via l'API REST v2.
pub(crate) async fn sync_clickup(bundle: &AnalysisBundle, export_dir: &Path) -> SyncOutcome {
    let token = non_empty_env("CLICKUP_API_TOKEN");
    let list_id = non_empty_env("CLICKUP_LIST_ID");
    sync_clickup_with_credentials(bundle, export_dir, token.as_deref(), list_id.as_deref()).await
}

pub(crate) async fn sync_clickup_with_credentials(
    bundle: &AnalysisBundle,
    export_dir: &Path,
    api_token: Option<&str>,
    list_id: Option<&str>,
) -> SyncOutcome {
    let payload = build_clickup_export_json(bundle);
    let (Some(token), Some(raw_list_id)) = (
        api_token.map(str::trim).filter(|s| !s.is_empty()),
        list_id.map(str::trim).filter(|s| !s.is_empty()),
    ) else {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &payload,
            "CLICKUP_API_TOKEN ou CLICKUP_LIST_ID absent : export local généré",
        );
    };

    if !is_valid_list_id(raw_list_id) {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &payload,
            "CLICKUP_LIST_ID invalide (1..=64 caractères alphanumériques, '-', '_') : export local généré",
        );
    }

    let push_res = push_live(token, raw_list_id, bundle).await;
    outcome_from_push_result(
        push_res,
        raw_list_id,
        &bundle.model.name,
        &payload,
        export_dir,
    )
}

pub(crate) fn outcome_from_push_result(
    push_res: Result<(String, usize), ClickUpPushError>,
    list_id: &str,
    project_name: &str,
    payload: &str,
    export_dir: &Path,
) -> SyncOutcome {
    match push_res {
        Ok((list_url, tasks_created)) => SyncOutcome {
            target: SyncTarget::ClickUp,
            mode: "live".to_string(),
            url: Some(list_url),
            exported_file: None,
            detail: format!("{tasks_created} tâche(s) ClickUp créée(s) dans la liste {list_id}."),
        },
        Err(ClickUpPushError::Partial {
            created,
            total,
            url,
            error,
        }) => SyncOutcome {
            target: SyncTarget::ClickUp,
            mode: "partial".to_string(),
            url,
            exported_file: None,
            detail: format!(
                "Synchronisation ClickUp partielle : {created}/{total} tâche(s) créée(s) avant erreur ({error})."
            ),
        },
        Err(ClickUpPushError::Initial(err)) => dry_run(
            export_dir,
            project_name,
            payload,
            &format!("Mode secours hors-ligne ({err}) : export local généré"),
        ),
    }
}

/// Vérifie que `list_id` contient entre 1 et 64 caractères ASCII alphanumériques, `-` ou `_`
/// afin de prévenir toute injection dans le chemin d'URL ClickUp.
pub fn is_valid_list_id(list_id: &str) -> bool {
    !list_id.is_empty()
        && list_id.len() <= MAX_CLICKUP_LIST_ID_LEN
        && list_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

async fn resolve_clickup_members_by_email(client: &Client, api_token: &str) -> HashMap<String, i64> {
    let mut map = HashMap::new();
    let Ok(resp) = client
        .get("https://api.clickup.com/api/v2/team")
        .timeout(Duration::from_secs(10))
        .header("Authorization", api_token)
        .send()
        .await
    else {
        return map;
    };
    let Ok(body) = resp.json::<Value>().await else {
        return map;
    };
    if let Some(teams) = body["teams"].as_array() {
        for team in teams {
            if let Some(members) = team["members"].as_array() {
                for m in members {
                    if let (Some(email), Some(id)) =
                        (m["user"]["email"].as_str(), m["user"]["id"].as_i64())
                    {
                        map.insert(email.trim().to_lowercase(), id);
                    }
                }
            }
        }
    }
    map
}

async fn push_live(
    api_token: &str,
    list_id: &str,
    bundle: &AnalysisBundle,
) -> Result<(String, usize), ClickUpPushError> {
    if !is_valid_list_id(list_id) {
        return Err(ClickUpPushError::Initial(
            "CLICKUP_LIST_ID invalide".to_string(),
        ));
    }

    let client = Client::new();
    let member_ids = resolve_clickup_members_by_email(&client, api_token).await;
    let endpoint = format!("https://api.clickup.com/api/v2/list/{list_id}/task");
    let total: usize = bundle.model.sprints.iter().map(|s| s.tasks.len()).sum();
    let mut created = 0_usize;
    let mut first_task_url: Option<String> = None;

    for sprint in &bundle.model.sprints {
        for task in &sprint.tasks {
            let assignee_id = member_ids
                .get(&task.assignee_email.trim().to_lowercase())
                .copied();
            let task_payload =
                build_clickup_task_payload(&bundle.model.name, sprint.number, task, assignee_id);
            let resp = match client
                .post(&endpoint)
                .timeout(Duration::from_secs(15))
                .header("Authorization", api_token)
                .json(&task_payload)
                .send()
                .await
            {
                Ok(r) => r,
                Err(err) => {
                    let msg = err.without_url().to_string();
                    return Err(classify_push_error(created, total, first_task_url, msg));
                }
            };

            if !resp.status().is_success() {
                let msg = format!("ClickUp HTTP {}", resp.status());
                return Err(classify_push_error(created, total, first_task_url, msg));
            }

            if let Ok(body) = resp.json::<Value>().await {
                if first_task_url.is_none() {
                    first_task_url = body["url"].as_str().map(String::from);
                }
                if let Some(task_id) = body["id"].as_str() {
                    let items = if !task.subtasks.is_empty() {
                        &task.subtasks
                    } else {
                        &task.acceptance_criteria
                    };
                    if !items.is_empty() {
                        attach_clickup_checklist(&client, api_token, task_id, items).await;
                    }
                }
            }
            created += 1;
        }
    }

    let url = first_task_url.unwrap_or_else(|| format!("https://app.clickup.com/list/{list_id}"));
    Ok((url, created))
}

async fn attach_clickup_checklist(
    client: &Client,
    api_token: &str,
    task_id: &str,
    items: &[String],
) {
    let url = format!("https://api.clickup.com/api/v2/task/{task_id}/checklist");
    let Ok(resp) = client
        .post(&url)
        .timeout(Duration::from_secs(10))
        .header("Authorization", api_token)
        .json(&json!({ "name": "Sous-tâches" }))
        .send()
        .await
    else {
        return;
    };
    let Ok(body) = resp.json::<Value>().await else {
        return;
    };
    let Some(checklist_id) = body["checklist"]["id"].as_str() else {
        return;
    };
    for item in items.iter().take(6) {
        let item_url =
            format!("https://api.clickup.com/api/v2/checklist/{checklist_id}/checklist_item");
        let _ = client
            .post(&item_url)
            .timeout(Duration::from_secs(8))
            .header("Authorization", api_token)
            .json(&json!({ "name": item }))
            .send()
            .await;
    }
}

fn classify_push_error(
    created: usize,
    total: usize,
    url: Option<String>,
    error: String,
) -> ClickUpPushError {
    if created > 0 {
        ClickUpPushError::Partial {
            created,
            total,
            url,
            error,
        }
    } else {
        ClickUpPushError::Initial(error)
    }
}

/// Construit l'export JSON structuré des tâches ClickUp (format API v2) pour le mode *Dry-Run*.
pub fn build_clickup_export_json(bundle: &AnalysisBundle) -> String {
    let tasks: Vec<Value> = bundle
        .model
        .sprints
        .iter()
        .flat_map(|sprint| {
            sprint.tasks.iter().map(move |task| {
                build_clickup_task_payload(&bundle.model.name, sprint.number, task, None)
            })
        })
        .collect();

    serde_json::to_string_pretty(&json!({
        "project": bundle.model.name,
        "team_members": bundle.model.team_members,
        "tasks": tasks
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

fn build_clickup_task_payload(
    project_name: &str,
    sprint_number: u32,
    task: &SprintTask,
    assignee_id: Option<i64>,
) -> Value {
    let criteria = if task.acceptance_criteria.is_empty() {
        "- [ ] Validation fonctionnelle conforme à la User Story".to_string()
    } else {
        task.acceptance_criteria
            .iter()
            .map(|c| format!("- [ ] {c}"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let subtasks_block = if task.subtasks.is_empty() {
        String::new()
    } else {
        format!(
            "\n\n### Sous-tâches\n{}",
            task.subtasks
                .iter()
                .map(|s| format!("- [ ] {s}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };

    let assignee_line = if task.assignee_email.trim().is_empty() {
        String::new()
    } else {
        format!("\n- **Assigné à :** {}", task.assignee_email.trim())
    };

    let deps_line = if task.dependencies.is_empty() {
        String::new()
    } else {
        format!("\n- **Dépendances :** {}", task.dependencies.join(", "))
    };

    let markdown_description = format!(
        "### User Story\n{}\n\n- **Projet :** {}\n- **Epic :** {}\n- **Sprint :** S{}\n- **Priorité :** {}\n- **Estimation :** {}h ({} pts)\n- **Rôle :** {}{}{}{}\n\n### Critères d'acceptation\n{}",
        task.user_story,
        project_name,
        if task.epic.trim().is_empty() { "Général" } else { task.epic.trim() },
        sprint_number,
        task.priority.as_str(),
        task.hours,
        task.story_points,
        task.role,
        assignee_line,
        deps_line,
        subtasks_block,
        criteria
    );

    let mut tags = vec![
        format!("sprint-{sprint_number}"),
        sanitize_ident(&task.role),
    ];
    if !task.task_type.trim().is_empty() {
        tags.push(sanitize_ident(&task.task_type));
    }
    if !task.epic.trim().is_empty() {
        tags.push(sanitize_ident(&task.epic));
    }

    let key_prefix = if task.key.trim().is_empty() {
        String::new()
    } else {
        format!("[{}] ", task.key.trim())
    };

    let mut payload = json!({
        "name": format!("{key_prefix}[S{}][{}] {}", sprint_number, task.priority.as_str(), task.title),
        "markdown_description": markdown_description,
        "priority": clickup_priority(&task.priority),
        "time_estimate": u64::from(task.hours) * 3_600_000,
        "tags": tags
    });

    if task.story_points > 0 {
        payload["points"] = json!(task.story_points);
    }
    if let Some(uid) = assignee_id {
        payload["assignees"] = json!([uid]);
    } else if !task.assignee_email.trim().is_empty() {
        payload["assignee_email"] = json!(task.assignee_email.trim());
    }
    payload
}

fn clickup_priority(priority: &Priority) -> u8 {
    match priority {
        Priority::P0 => 1,
        Priority::P1 => 2,
        Priority::P2 => 3,
    }
}

fn dry_run(export_dir: &Path, project_name: &str, payload: &str, reason: &str) -> SyncOutcome {
    let filename = format!("{}_clickup_tasks.json", sanitize_ident(project_name));
    let saved = write_dry_run_file(export_dir, &filename, payload);
    SyncOutcome {
        target: SyncTarget::ClickUp,
        mode: "dry_run".to_string(),
        url: None,
        exported_file: saved,
        detail: reason.to_string(),
    }
}

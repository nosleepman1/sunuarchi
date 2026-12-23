//! Connecteur **ClickUp REST API v2** avec validation stricte de `list_id`
//! et bascule automatique en mode *Dry-Run* local.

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

/// Pousse les Sprints et User Stories vers une liste **ClickUp** via l'API REST v2.
///
/// Si `CLICKUP_API_TOKEN` ou `CLICKUP_LIST_ID` manquent, si `list_id` est invalide,
/// ou si le premier appel HTTP échoue, bascule automatiquement en mode *Dry-Run* et écrit
/// `<slug>_clickup_tasks.json` dans `export_dir`. Si une erreur survient après la création
/// d'au moins une tâche, retourne un résultat `mode: "partial"`.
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
    let endpoint = format!("https://api.clickup.com/api/v2/list/{list_id}/task");
    let total: usize = bundle.model.sprints.iter().map(|s| s.tasks.len()).sum();
    let mut created = 0_usize;
    let mut first_task_url: Option<String> = None;

    for sprint in &bundle.model.sprints {
        for task in &sprint.tasks {
            let task_payload = build_clickup_task_payload(&bundle.model.name, sprint.number, task);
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

            if first_task_url.is_none() {
                if let Ok(body) = resp.json::<Value>().await {
                    first_task_url = body["url"].as_str().map(String::from);
                }
            }
            created += 1;
        }
    }

    let url = first_task_url.unwrap_or_else(|| format!("https://app.clickup.com/list/{list_id}"));
    Ok((url, created))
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
                build_clickup_task_payload(&bundle.model.name, sprint.number, task)
            })
        })
        .collect();

    serde_json::to_string_pretty(&json!({
        "project": bundle.model.name,
        "tasks": tasks
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

fn build_clickup_task_payload(project_name: &str, sprint_number: u32, task: &SprintTask) -> Value {
    let criteria = if task.acceptance_criteria.is_empty() {
        "- [ ] Validation fonctionnelle conforme à la User Story".to_string()
    } else {
        task.acceptance_criteria
            .iter()
            .map(|c| format!("- [ ] {c}"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let markdown_description = format!(
        "### User Story\n{}\n\n- **Projet :** {}\n- **Sprint :** S{}\n- **Priorité :** {}\n- **Estimation :** {}h\n- **Rôle :** {}\n\n### Critères d'acceptation\n{}",
        task.user_story,
        project_name,
        sprint_number,
        task.priority.as_str(),
        task.hours,
        task.role,
        criteria
    );

    json!({
        "name": format!("[S{}][{}] {}", sprint_number, task.priority.as_str(), task.title),
        "markdown_description": markdown_description,
        "priority": clickup_priority(&task.priority),
        "time_estimate": u64::from(task.hours) * 3_600_000,
        "tags": [format!("sprint-{sprint_number}"), sanitize_ident(&task.role)]
    })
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

//! Connecteur **GitHub Issues & Milestones** avec validation stricte de `GITHUB_REPO`
//! et bascule automatique en mode *Dry-Run*.

use std::path::Path;
use std::time::Duration;

use reqwest::Client;
use serde_json::json;

use crate::connectors::{write_dry_run_file, SyncOutcome, SyncTarget};
use crate::llm::providers::non_empty_env;
use crate::model::{sanitize_ident, AnalysisBundle};

/// Crée des **Milestones (= Sprints)** et **Issues (= Tâches)** dans un dépôt GitHub.
/// Bascule automatiquement en export local JSON si `GITHUB_TOKEN`/`GITHUB_REPO` manquent,
/// si `GITHUB_REPO` est invalide ou hors-ligne.
pub(crate) async fn sync_github_issues(bundle: &AnalysisBundle, export_dir: &Path) -> SyncOutcome {
    let token = non_empty_env("GITHUB_TOKEN");
    let repo = non_empty_env("GITHUB_REPO");
    sync_github_issues_with_credentials(bundle, export_dir, token.as_deref(), repo.as_deref()).await
}

pub(crate) async fn sync_github_issues_with_credentials(
    bundle: &AnalysisBundle,
    export_dir: &Path,
    token: Option<&str>,
    repo: Option<&str>,
) -> SyncOutcome {
    let payload = build_github_export_json(bundle);
    let (Some(token), Some(repo)) = (
        token.map(str::trim).filter(|s| !s.is_empty()),
        repo.map(str::trim).filter(|s| !s.is_empty()),
    ) else {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &payload,
            "GITHUB_TOKEN ou GITHUB_REPO absent : export local généré",
        );
    };

    if !is_valid_github_repo(repo) {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &payload,
            "GITHUB_REPO invalide (format attendu : owner/repo) : export local généré",
        );
    }

    match push_live(token, repo, bundle).await {
        Ok((issues_url, count)) => SyncOutcome {
            target: SyncTarget::GitHubIssues,
            mode: "live".to_string(),
            url: Some(issues_url),
            exported_file: None,
            detail: format!("{count} issue(s) GitHub créées dans {repo}."),
        },
        Err(err) => dry_run(
            export_dir,
            &bundle.model.name,
            &payload,
            &format!("Mode secours hors-ligne ({err}) : export local généré"),
        ),
    }
}

/// Vérifie qu'un identifiant de dépôt GitHub respecte strictement `owner/repo`
/// (2 segments non vides <= 100 caractères, `[A-Za-z0-9_.-]`, différents de `.` et `..`).
pub fn is_valid_github_repo(repo: &str) -> bool {
    let trimmed = repo.trim();
    let mut parts = trimmed.split('/');
    let (Some(owner), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let valid_segment = |seg: &str| {
        !seg.is_empty()
            && seg.len() <= 100
            && seg != "."
            && seg != ".."
            && seg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    };
    valid_segment(owner) && valid_segment(name)
}

async fn push_live(
    token: &str,
    repo: &str,
    bundle: &AnalysisBundle,
) -> Result<(String, usize), String> {
    if !is_valid_github_repo(repo) {
        return Err("GITHUB_REPO invalide".to_string());
    }
    let client = Client::new();
    let api_base = format!("https://api.github.com/repos/{}", repo.trim());
    let mut created = 0_usize;

    for sprint in &bundle.model.sprints {
        let milestone_title = format!("{} — Sprint {}", bundle.model.name, sprint.number);
        let ms_resp = client
            .post(format!("{api_base}/milestones"))
            .timeout(Duration::from_secs(15))
            .header("User-Agent", "sunuarchi-aube-dor")
            .header("Accept", "application/vnd.github+json")
            .bearer_auth(token)
            .json(&json!({
                "title": milestone_title,
                "description": sprint.goal
            }))
            .send()
            .await
            .map_err(|e| e.without_url().to_string())?;

        let milestone_number = if ms_resp.status().is_success() {
            ms_resp
                .json::<serde_json::Value>()
                .await
                .ok()
                .and_then(|v| v["number"].as_u64())
        } else {
            None
        };

        for task in &sprint.tasks {
            let body = format!(
                "### User Story\n{}\n\n- **Projet :** {}\n- **Priorité :** {}\n- **Estimation :** {}h\n- **Rôle :** {}\n\n### Critères d'acceptation\n{}",
                task.user_story,
                bundle.model.name,
                task.priority.as_str(),
                task.hours,
                task.role,
                task.acceptance_criteria
                    .iter()
                    .map(|c| format!("- [ ] {c}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            let mut issue_payload = json!({
                "title": format!("[S{}][{}] {}", sprint.number, task.priority.as_str(), task.title),
                "body": body,
                "labels": [task.priority.as_str().to_lowercase(), sanitize_ident(&task.role)]
            });
            if let Some(ms_num) = milestone_number {
                issue_payload["milestone"] = json!(ms_num);
            }

            let resp = client
                .post(format!("{api_base}/issues"))
                .timeout(Duration::from_secs(15))
                .header("User-Agent", "sunuarchi-aube-dor")
                .header("Accept", "application/vnd.github+json")
                .bearer_auth(token)
                .json(&issue_payload)
                .send()
                .await
                .map_err(|e| e.without_url().to_string())?;

            if resp.status().is_success() {
                created += 1;
            }
        }
    }

    Ok((format!("https://github.com/{repo}/issues"), created))
}

/// Construit l'export JSON structuré des Milestones/Issues GitHub pour le mode *Dry-Run*.
pub fn build_github_export_json(bundle: &AnalysisBundle) -> String {
    let issues: Vec<_> = bundle
        .model
        .sprints
        .iter()
        .flat_map(|s| {
            s.tasks.iter().map(move |t| {
                json!({
                    "milestone": format!("Sprint {} — {}", s.number, s.goal),
                    "title": format!("[S{}][{}] {}", s.number, t.priority.as_str(), t.title),
                    "user_story": t.user_story,
                    "hours": t.hours,
                    "role": t.role,
                    "acceptance_criteria": t.acceptance_criteria
                })
            })
        })
        .collect();

    serde_json::to_string_pretty(&json!({
        "project": bundle.model.name,
        "issues": issues
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

fn dry_run(export_dir: &Path, project_name: &str, payload: &str, reason: &str) -> SyncOutcome {
    let filename = format!("{}_github_issues.json", sanitize_ident(project_name));
    let saved = write_dry_run_file(export_dir, &filename, payload);
    SyncOutcome {
        target: SyncTarget::GitHubIssues,
        mode: "dry_run".to_string(),
        url: None,
        exported_file: saved,
        detail: reason.to_string(),
    }
}

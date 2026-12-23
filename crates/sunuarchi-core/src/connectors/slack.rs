//! Connecteur **Slack Incoming Webhook** au format *Block Kit* avec bascule *Dry-Run*.

use std::path::Path;
use std::time::Duration;

use reqwest::Client;
use serde_json::json;

use crate::connectors::{write_dry_run_file, SyncOutcome, SyncTarget};
use crate::llm::providers::non_empty_env;
use crate::model::{sanitize_ident, AnalysisBundle};

/// Envoie une notification structurée **Slack Block Kit** via Incoming Webhook.
///
/// Inclut les liens directs vers Trello, ClickUp et GitHub Issues lorsqu'ils sont disponibles.
pub(crate) async fn sync_slack(
    bundle: &AnalysisBundle,
    trello_url: Option<&str>,
    clickup_url: Option<&str>,
    github_url: Option<&str>,
    export_dir: &Path,
) -> SyncOutcome {
    let webhook = non_empty_env("SLACK_WEBHOOK_URL");
    sync_slack_with_webhook(
        bundle,
        trello_url,
        clickup_url,
        github_url,
        export_dir,
        webhook.as_deref(),
    )
    .await
}

pub(crate) async fn sync_slack_with_webhook(
    bundle: &AnalysisBundle,
    trello_url: Option<&str>,
    clickup_url: Option<&str>,
    github_url: Option<&str>,
    export_dir: &Path,
    webhook_url: Option<&str>,
) -> SyncOutcome {
    let payload = build_slack_block_kit(bundle, trello_url, clickup_url, github_url);
    let payload_str = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string());

    let Some(webhook_url) = webhook_url.map(str::trim).filter(|s| !s.is_empty()) else {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &payload_str,
            "SLACK_WEBHOOK_URL absent : payload Block Kit exporté en local",
        );
    };

    if !is_valid_slack_webhook_url(webhook_url) {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &payload_str,
            "SLACK_WEBHOOK_URL invalide (doit cibler https://hooks.slack.com/services/...) : payload exporté en local",
        );
    }

    let client = Client::new();
    match client
        .post(webhook_url)
        .timeout(Duration::from_secs(12))
        .json(&payload)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => SyncOutcome {
            target: SyncTarget::Slack,
            mode: "live".to_string(),
            url: None,
            exported_file: None,
            detail: "Notification Block Kit publiée dans le canal Slack.".to_string(),
        },
        Ok(resp) => dry_run(
            export_dir,
            &bundle.model.name,
            &payload_str,
            &format!("Slack HTTP {} : payload exporté en local", resp.status()),
        ),
        Err(err) => dry_run(
            export_dir,
            &bundle.model.name,
            &payload_str,
            &format!(
                "Mode secours hors-ligne ({}) : payload exporté en local",
                err.without_url()
            ),
        ),
    }
}

/// Vérifie qu'une URL de webhook Slack respecte strictement `https://hooks.slack.com/services/...`
/// sans identifiants intégrés ni port personnalisé (protection SSRF).
pub fn is_valid_slack_webhook_url(raw: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(raw.trim()) else {
        return false;
    };
    url.scheme() == "https"
        && url.host_str() == Some("hooks.slack.com")
        && url.path().starts_with("/services/")
        && url.path().len() > "/services/".len()
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
}

/// Construit le payload JSON **Slack Block Kit** résumant l'architecture, le chiffrage FCFA
/// et les liens vers Trello, ClickUp et GitHub Issues.
pub fn build_slack_block_kit(
    bundle: &AnalysisBundle,
    trello_url: Option<&str>,
    clickup_url: Option<&str>,
    github_url: Option<&str>,
) -> serde_json::Value {
    let sql_status = if bundle.sql_report.valid {
        format!(
            "Validé SQLite ({} tables, 0 erreur)",
            bundle.sql_report.tables_created.len()
        )
    } else {
        "À vérifier".to_string()
    };

    let mut links = Vec::new();
    if let Some(u) = trello_url {
        links.push(format!("<{u}|Ouvrir le board Trello>"));
    }
    if let Some(u) = clickup_url {
        links.push(format!("<{u}|Ouvrir les tâches ClickUp>"));
    }
    if let Some(u) = github_url {
        links.push(format!("<{u}|Voir les GitHub Issues>"));
    }
    let links_line = if links.is_empty() {
        "Exports disponibles dans SunuArchi (MCD SVG, UML, PlantUML, StarUML .mdj)".to_string()
    } else {
        links.join("  |  ")
    };

    json!({
        "text": format!("SunuArchi — Nouvelle architecture prête : {}", bundle.model.name),
        "blocks": [
            {
                "type": "header",
                "text": {
                    "type": "plain_text",
                    "text": format!("SunuArchi · {}", bundle.model.name)
                }
            },
            {
                "type": "section",
                "text": {
                    "type": "mrkdwn",
                    "text": format!("*Résumé :* {}\n*Base de données :* {}\n*Sprints :* {} sprints ({} heures)\n*Estimation marché Dakar :* {} – {} FCFA",
                        bundle.model.summary,
                        sql_status,
                        bundle.model.sprints.len(),
                        bundle.estimate.total_hours,
                        bundle.estimate.min_fcfa,
                        bundle.estimate.max_fcfa
                    )
                }
            },
            {
                "type": "context",
                "elements": [
                    {
                        "type": "mrkdwn",
                        "text": links_line
                    }
                ]
            }
        ]
    })
}

fn dry_run(export_dir: &Path, project_name: &str, payload: &str, reason: &str) -> SyncOutcome {
    let filename = format!("{}_slack_payload.json", sanitize_ident(project_name));
    let saved = write_dry_run_file(export_dir, &filename, payload);
    SyncOutcome {
        target: SyncTarget::Slack,
        mode: "dry_run".to_string(),
        url: None,
        exported_file: saved,
        detail: reason.to_string(),
    }
}

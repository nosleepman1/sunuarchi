//! Connecteurs externes de **SunuArchi** (Trello, ClickUp, GitHub Issues, Slack, Gmail).
//!
//! Tous les connecteurs imposent un garde-fou **Human-in-the-Loop** (`confirmed = true`)
//! et basculent automatiquement en mode *Dry-Run* (export local JSON/HTML) lorsqu'une clé
//! est absente ou en absence de connexion réseau.

pub mod clickup;
pub mod github_issues;
pub mod gmail;
pub mod slack;
pub mod trello;

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::llm::providers::non_empty_env;
use crate::model::AnalysisBundle;

/// Cible de synchronisation externe supportée par SunuArchi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncTarget {
    /// Création d'un tableau Trello (listes par sprint + cartes).
    Trello,
    /// Création de tâches dans une liste ClickUp (API REST v2).
    ClickUp,
    /// Création de Milestones et Issues sur GitHub.
    GitHubIssues,
    /// Notification Slack Block Kit via Incoming Webhook.
    Slack,
    /// Envoi du dossier technique HTML + pièces jointes par Gmail SMTP.
    Gmail,
}

/// État de configuration d'un connecteur externe sans jamais exposer aucune valeur secrète.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectorStatus {
    /// Identifiant de la cible de synchronisation.
    pub target: SyncTarget,
    /// Libellé affichable dans l'interface utilisateur.
    pub label: String,
    /// `true` si toutes les variables d'environnement requises sont non vides.
    pub configured: bool,
    /// Noms des variables d'environnement attendues (jamais leurs valeurs).
    pub required_env: Vec<String>,
}

/// Demande de synchronisation explicite avec garde-fou **Human-in-the-Loop** (`confirmed = true`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRequest {
    /// Liste des connecteurs à exécuter.
    pub targets: Vec<SyncTarget>,
    /// Confirmation humaine explicite obligatoire (`true`).
    pub confirmed: bool,
    /// Destinataire Gmail optionnel (sinon `GMAIL_USER` par défaut).
    pub gmail_recipient: Option<String>,
    /// Si `true`, envoie aussi une feuille de route personnalisée par email à chaque
    /// développeur assigné sur les tickets (`assignee_email`).
    #[serde(default)]
    pub dispatch_to_assignees: bool,
}

/// Résultat d'exécution d'un connecteur externe (mode `"live"` ou `"dry_run"`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOutcome {
    /// Connecteur concerné.
    pub target: SyncTarget,
    /// Mode d'exécution : `"live"` ou `"dry_run"`.
    pub mode: String,
    /// Lien distant créé si disponible (Trello, ClickUp, GitHub).
    pub url: Option<String>,
    /// Chemin du fichier local généré en mode *Dry-Run*.
    pub exported_file: Option<String>,
    /// Message récapitulatif destiné à l'utilisateur.
    pub detail: String,
}

/// Retourne l'état de configuration des 5 connecteurs externes (Trello, ClickUp, GitHub Issues,
/// Slack, Gmail) en vérifiant uniquement la présence des variables d'environnement requises,
/// sans jamais retourner ni exposer aucune valeur secrète.
pub fn connectors_status() -> Vec<ConnectorStatus> {
    let specs: [(SyncTarget, &str, &[&str]); 5] = [
        (
            SyncTarget::Trello,
            "Trello",
            &["TRELLO_API_KEY", "TRELLO_TOKEN"],
        ),
        (
            SyncTarget::ClickUp,
            "ClickUp",
            &["CLICKUP_API_TOKEN", "CLICKUP_LIST_ID"],
        ),
        (
            SyncTarget::GitHubIssues,
            "GitHub Issues",
            &["GITHUB_TOKEN", "GITHUB_REPO"],
        ),
        (SyncTarget::Slack, "Slack", &["SLACK_WEBHOOK_URL"]),
        (
            SyncTarget::Gmail,
            "Gmail",
            &["GMAIL_USER", "GMAIL_APP_PASSWORD"],
        ),
    ];

    specs
        .into_iter()
        .map(|(target, label, env_vars)| {
            let configured = env_vars.iter().all(|name| non_empty_env(name).is_some());
            ConnectorStatus {
                target,
                label: label.to_string(),
                configured,
                required_env: env_vars.iter().map(|s| (*s).to_string()).collect(),
            }
        })
        .collect()
}

/// Orchestre les connecteurs sélectionnés après confirmation explicite de l'utilisateur.
/// Trello, ClickUp et GitHub tournent d'abord afin d'inclure leurs liens réels dans la notification Slack.
///
/// # Errors
/// Retourne [`CoreError::InvalidInput`] si `request.confirmed` est `false`.
pub async fn execute_sync(
    bundle: &AnalysisBundle,
    request: &SyncRequest,
    export_dir: &Path,
) -> CoreResult<Vec<SyncOutcome>> {
    if !request.confirmed {
        return Err(CoreError::InvalidInput(
            "Confirmation humaine requise avant toute synchronisation externe (Human-in-the-Loop)."
                .to_string(),
        ));
    }

    let mut outcomes = Vec::new();
    let mut trello_url: Option<String> = None;
    let mut clickup_url: Option<String> = None;
    let mut github_url: Option<String> = None;

    if request.targets.contains(&SyncTarget::Trello) {
        let out = trello::sync_trello(bundle, export_dir).await;
        trello_url = out.url.clone();
        outcomes.push(out);
    }

    if request.targets.contains(&SyncTarget::ClickUp) {
        let out = clickup::sync_clickup(bundle, export_dir).await;
        clickup_url = out.url.clone();
        outcomes.push(out);
    }

    if request.targets.contains(&SyncTarget::GitHubIssues) {
        let out = github_issues::sync_github_issues(bundle, export_dir).await;
        github_url = out.url.clone();
        outcomes.push(out);
    }

    if request.targets.contains(&SyncTarget::Slack) {
        let out = slack::sync_slack(
            bundle,
            trello_url.as_deref(),
            clickup_url.as_deref(),
            github_url.as_deref(),
            export_dir,
        )
        .await;
        outcomes.push(out);
    }

    if request.targets.contains(&SyncTarget::Gmail) {
        let out = gmail::sync_gmail(
            bundle,
            request.gmail_recipient.as_deref(),
            request.dispatch_to_assignees,
            export_dir,
        )
        .await;
        outcomes.push(out);
    }

    Ok(outcomes)
}

pub(crate) fn write_dry_run_file(
    export_dir: &Path,
    filename: &str,
    content: &str,
) -> Option<String> {
    std::fs::create_dir_all(export_dir).ok()?;
    let path = export_dir.join(filename);
    std::fs::write(&path, content).ok()?;
    Some(path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;
    use crate::agents::{enrich_sprints_and_endpoints, estimate_project_fcfa};
    use crate::diagrams::generate_all_artifacts;
    use crate::model::{Attribute, Entity, Priority, ProjectModel, SqlValidationReport};

    fn sample_bundle() -> AnalysisBundle {
        let mut model = ProjectModel {
            name: "DemoSyncSN".to_string(),
            summary: "Test connecteurs hors-ligne".to_string(),
            domain: "GL".to_string(),
            local_payments: vec!["Wave".to_string()],
            actors: vec![],
            use_cases: vec![],
            entities: vec![Entity {
                name: "Utilisateur".to_string(),
                description: String::new(),
                attributes: vec![Attribute {
                    name: "id_user".to_string(),
                    data_type: "INT".to_string(),
                    primary_key: true,
                    nullable: false,
                    unique: true,
                }],
                methods: vec![],
            }],
            associations: vec![],
            sequence_flows: vec![],
            api_endpoints: vec![],
            sprints: vec![],
            team_members: vec![],
            tech_architecture: None,
            clarification_questions: vec![],
        };
        enrich_sprints_and_endpoints(&mut model);
        let estimate = estimate_project_fcfa(&model);
        let artifacts = generate_all_artifacts(&model);
        AnalysisBundle {
            project_id: "p1".to_string(),
            session_id: "s1".to_string(),
            provider_used: "Mock".to_string(),
            model,
            artifacts,
            sql_report: SqlValidationReport {
                valid: true,
                attempts: 1,
                tables_created: vec!["utilisateur".to_string()],
                rows_inserted: 2,
                sample_checks_passed: 1,
                errors: vec![],
            },
            estimate,
            step_logs: vec![],
        }
    }

    #[tokio::test]
    async fn enforces_human_in_the_loop_confirmation() {
        let dir = tempdir().expect("tempdir");
        let bundle = sample_bundle();
        let err = execute_sync(
            &bundle,
            &SyncRequest {
                targets: vec![SyncTarget::Trello],
                confirmed: false,
                gmail_recipient: None,
                dispatch_to_assignees: false,
            },
            dir.path(),
        )
        .await
        .expect_err("must block unconfirmed sync");
        assert!(matches!(err, CoreError::InvalidInput(_)));
    }

    #[tokio::test]
    async fn enforces_human_in_the_loop_on_clickup() {
        let dir = tempdir().expect("tempdir");
        let bundle = sample_bundle();
        let err = execute_sync(
            &bundle,
            &SyncRequest {
                targets: vec![SyncTarget::ClickUp],
                confirmed: false,
                gmail_recipient: None,
                dispatch_to_assignees: false,
            },
            dir.path(),
        )
        .await
        .expect_err("must block unconfirmed ClickUp sync");
        assert!(matches!(err, CoreError::InvalidInput(_)));
    }

    #[tokio::test]
    async fn falls_back_to_dry_run_exports_when_keys_are_absent() {
        let dir = tempdir().expect("tempdir");
        let bundle = sample_bundle();
        let outcomes = execute_sync(
            &bundle,
            &SyncRequest {
                targets: vec![
                    SyncTarget::Trello,
                    SyncTarget::ClickUp,
                    SyncTarget::GitHubIssues,
                    SyncTarget::Slack,
                    SyncTarget::Gmail,
                ],
                confirmed: true,
                gmail_recipient: Some("equipe@exemple.sn".to_string()),
                dispatch_to_assignees: false,
            },
            dir.path(),
        )
        .await
        .expect("dry-run sync must succeed");

        assert_eq!(outcomes.len(), 5);
        for out in outcomes {
            assert!(out.mode == "dry_run" || out.mode == "live");
            if out.mode == "dry_run" {
                let path = out.exported_file.expect("dry_run must export file");
                assert!(std::path::Path::new(&path).exists());
            }
        }
    }

    #[tokio::test]
    async fn clickup_dry_run_exports_valid_v2_payload_and_maps_fields() {
        let dir = tempdir().expect("tempdir");
        let bundle = sample_bundle();

        let out = clickup::sync_clickup_with_credentials(&bundle, dir.path(), None, None).await;
        assert_eq!(out.target, SyncTarget::ClickUp);
        assert_eq!(out.mode, "dry_run");
        assert!(out.url.is_none());

        let exported_path = out.exported_file.expect("dry_run must export json file");
        assert!(exported_path.ends_with("demosyncsn_clickup_tasks.json"));
        let raw = std::fs::read_to_string(&exported_path).expect("read clickup export");
        let parsed: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");

        assert_eq!(parsed["project"], "DemoSyncSN");
        let tasks = parsed["tasks"].as_array().expect("tasks array");
        assert!(!tasks.is_empty());

        let first_sprint = &bundle.model.sprints[0];
        let first_task = &first_sprint.tasks[0];
        let first_json = &tasks[0];
        assert_eq!(
            first_json["name"],
            format!(
                "[{}] [S{}][{}] {}",
                first_task.key,
                first_sprint.number,
                first_task.priority.as_str(),
                first_task.title
            )
        );
        let expected_prio = match first_task.priority {
            Priority::P0 => 1,
            Priority::P1 => 2,
            Priority::P2 => 3,
        };
        assert_eq!(first_json["priority"], expected_prio);
        assert_eq!(
            first_json["time_estimate"],
            u64::from(first_task.hours) * 3_600_000
        );
        let tags = first_json["tags"].as_array().expect("tags array");
        assert_eq!(tags[0], format!("sprint-{}", first_sprint.number));
        assert!(first_json["markdown_description"]
            .as_str()
            .expect("markdown_description")
            .contains(&first_task.user_story));
    }

    #[tokio::test]
    async fn clickup_rejects_invalid_list_id_to_prevent_path_injection() {
        assert!(clickup::is_valid_list_id("90123456789"));
        assert!(clickup::is_valid_list_id("list_ab-12"));
        assert!(!clickup::is_valid_list_id(""));
        assert!(!clickup::is_valid_list_id("../admin"));
        assert!(!clickup::is_valid_list_id("123/task"));
        assert!(!clickup::is_valid_list_id("123?foo=bar"));
        assert!(!clickup::is_valid_list_id("123#frag"));
        assert!(!clickup::is_valid_list_id("123 456"));
        assert!(!clickup::is_valid_list_id(&"a".repeat(65)));
        assert!(clickup::is_valid_list_id(&"a".repeat(64)));

        let dir = tempdir().expect("tempdir");
        let bundle = sample_bundle();
        let out = clickup::sync_clickup_with_credentials(
            &bundle,
            dir.path(),
            Some("pk_dummy_token"),
            Some("../evil/path"),
        )
        .await;
        assert_eq!(out.mode, "dry_run");
        assert!(out.detail.contains("invalide"));
        assert!(out.exported_file.is_some());
    }

    #[test]
    fn clickup_reports_structured_partial_outcome_after_mid_sync_failure() {
        let dir = tempdir().expect("tempdir");
        let out = clickup::outcome_from_push_result(
            Err(clickup::ClickUpPushError::Partial {
                created: 2,
                total: 5,
                url: Some("https://app.clickup.com/t/abc123".to_string()),
                error: "ClickUp HTTP 429".to_string(),
            }),
            "901234",
            "DemoSyncSN",
            "{}",
            dir.path(),
        );
        assert_eq!(out.target, SyncTarget::ClickUp);
        assert_eq!(out.mode, "partial");
        assert_eq!(out.url.as_deref(), Some("https://app.clickup.com/t/abc123"));
        assert!(out.detail.contains("2/5"));
    }

    #[tokio::test]
    async fn slack_rejects_invalid_or_ssrf_webhook_urls_and_falls_back_to_dry_run() {
        assert!(slack::is_valid_slack_webhook_url(
            "https://hooks.slack.com/services/T00000000/B00000000/XXXXXXXXXXXXXXXX"
        ));
        assert!(!slack::is_valid_slack_webhook_url(
            "http://hooks.slack.com/services/T00/B00/XXX"
        ));
        assert!(!slack::is_valid_slack_webhook_url(
            "https://169.254.169.254/latest/meta-data/"
        ));
        assert!(!slack::is_valid_slack_webhook_url(
            "https://user@hooks.slack.com/services/T00/B00/XXX"
        ));
        assert!(!slack::is_valid_slack_webhook_url(
            "https://hooks.slack.com:8443/services/T00/B00/XXX"
        ));
        assert!(!slack::is_valid_slack_webhook_url(
            "https://hooks.slack.com/other/T00"
        ));

        let dir = tempdir().expect("tempdir");
        let bundle = sample_bundle();
        let out = slack::sync_slack_with_webhook(
            &bundle,
            None,
            None,
            None,
            dir.path(),
            Some("http://127.0.0.1:8080/internal"),
        )
        .await;
        assert_eq!(out.mode, "dry_run");
        assert!(out.detail.contains("invalide"));
        assert!(!out.detail.contains("127.0.0.1"));
        assert!(out.exported_file.is_some());
    }

    #[tokio::test]
    async fn github_rejects_invalid_repo_identifiers_and_falls_back_to_dry_run() {
        assert!(github_issues::is_valid_github_repo("nosleepman1/sunuarchi"));
        assert!(github_issues::is_valid_github_repo("isi-dakar/app_v2.0"));
        assert!(!github_issues::is_valid_github_repo("nosleepman1"));
        assert!(!github_issues::is_valid_github_repo("a/b/c"));
        assert!(!github_issues::is_valid_github_repo("../evil"));
        assert!(!github_issues::is_valid_github_repo("owner/.."));
        assert!(!github_issues::is_valid_github_repo("owner/."));
        assert!(!github_issues::is_valid_github_repo("owner/repo?x=1"));
        assert!(!github_issues::is_valid_github_repo(&format!(
            "{}/repo",
            "a".repeat(101)
        )));

        let dir = tempdir().expect("tempdir");
        let bundle = sample_bundle();
        let out = github_issues::sync_github_issues_with_credentials(
            &bundle,
            dir.path(),
            Some("ghp_dummy"),
            Some("../evil/repo"),
        )
        .await;
        assert_eq!(out.mode, "dry_run");
        assert!(out.detail.contains("invalide"));
        assert!(out.exported_file.is_some());
    }

    #[test]
    fn gmail_escapes_html_xss_and_validates_recipient_headers() {
        let mut bundle = sample_bundle();
        bundle.model.name = "App <script>alert('xss')</script> & Co".to_string();
        bundle.model.summary = "Résumé \"dangereux\" <img src=x onerror=alert(1)>".to_string();
        bundle.model.sprints[0].goal = "Goal <b>bold</b>".to_string();
        bundle.model.sprints[0].tasks[0].title = "Tâche <svg/onload=1>".to_string();

        let html = gmail::build_gmail_html(&bundle);
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<img src=x"));
        assert!(!html.contains("<svg/onload=1>"));
        assert!(html.contains("&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt; &amp; Co"));
        assert!(html.contains("&quot;dangereux&quot;"));

        assert!(gmail::is_valid_email_recipient("equipe@isi.sn"));
        assert!(!gmail::is_valid_email_recipient(
            "evil@isi.sn\r\nBcc:victim@isi.sn"
        ));
        assert!(!gmail::is_valid_email_recipient("<admin@isi.sn>"));
        assert!(!gmail::is_valid_email_recipient("pas-un-email"));
    }

    #[test]
    fn sync_target_clickup_serializes_as_snake_case() {
        let json = serde_json::to_string(&SyncTarget::ClickUp).expect("serialize SyncTarget");
        assert_eq!(json, "\"click_up\"");
    }

    #[test]
    fn slack_block_kit_includes_clickup_link_when_present() {
        let bundle = sample_bundle();
        let payload = slack::build_slack_block_kit(
            &bundle,
            Some("https://trello.com/b/123"),
            Some("https://app.clickup.com/list/90123"),
            Some("https://github.com/org/repo/issues"),
        );
        let serialized = serde_json::to_string(&payload).expect("serialize slack payload");
        assert!(serialized.contains("<https://trello.com/b/123|Ouvrir le board Trello>"));
        assert!(
            serialized.contains("<https://app.clickup.com/list/90123|Ouvrir les tâches ClickUp>")
        );
        assert!(serialized.contains("<https://github.com/org/repo/issues|Voir les GitHub Issues>"));
    }

    #[test]
    fn connectors_status_returns_five_entries_without_leaking_secrets() {
        let statuses = connectors_status();
        assert_eq!(statuses.len(), 5);

        let targets: Vec<SyncTarget> = statuses.iter().map(|s| s.target).collect();
        assert_eq!(
            targets,
            vec![
                SyncTarget::Trello,
                SyncTarget::ClickUp,
                SyncTarget::GitHubIssues,
                SyncTarget::Slack,
                SyncTarget::Gmail,
            ]
        );

        let allowed_env_names = [
            "TRELLO_API_KEY",
            "TRELLO_TOKEN",
            "CLICKUP_API_TOKEN",
            "CLICKUP_LIST_ID",
            "GITHUB_TOKEN",
            "GITHUB_REPO",
            "SLACK_WEBHOOK_URL",
            "GMAIL_USER",
            "GMAIL_APP_PASSWORD",
        ];

        for status in &statuses {
            assert!(!status.label.is_empty());
            assert!(!status.required_env.is_empty());
            for env_name in &status.required_env {
                assert!(
                    allowed_env_names.contains(&env_name.as_str()),
                    "unexpected env name: {env_name}"
                );
                // Ensure the JSON output never embeds the actual secret value of any configured var
                if let Ok(secret_val) = std::env::var(env_name) {
                    let trimmed = secret_val.trim();
                    if trimmed.len() >= 6 {
                        let json_str = serde_json::to_string(status).expect("serialize status");
                        assert!(
                            !json_str.contains(trimmed),
                            "ConnectorStatus must never leak secret values"
                        );
                    }
                }
            }
        }
    }
}

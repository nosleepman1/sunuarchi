pub mod github_issues;
pub mod gmail;
pub mod slack;
pub mod trello;

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::model::AnalysisBundle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncTarget {
    Trello,
    GitHubIssues,
    Slack,
    Gmail,
}

/// Demande de synchronisation explicite avec garde-fou **Human-in-the-Loop** (`confirmed = true`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRequest {
    pub targets: Vec<SyncTarget>,
    pub confirmed: bool,
    pub gmail_recipient: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOutcome {
    pub target: SyncTarget,
    pub mode: String,
    pub url: Option<String>,
    pub exported_file: Option<String>,
    pub detail: String,
}

/// Orchestre les connecteurs sélectionnés après confirmation explicite de l'utilisateur.
/// Trello & GitHub tournent d'abord afin d'inclure leurs liens réels dans la notification Slack.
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
    let mut github_url: Option<String> = None;

    if request.targets.contains(&SyncTarget::Trello) {
        let out = trello::sync_trello(bundle, export_dir).await;
        trello_url = out.url.clone();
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
            github_url.as_deref(),
            export_dir,
        )
        .await;
        outcomes.push(out);
    }

    if request.targets.contains(&SyncTarget::Gmail) {
        let out = gmail::sync_gmail(bundle, request.gmail_recipient.as_deref(), export_dir).await;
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
    use crate::model::{Attribute, Entity, ProjectModel, SqlValidationReport};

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
            },
            dir.path(),
        )
        .await
        .expect_err("must block unconfirmed sync");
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
                    SyncTarget::GitHubIssues,
                    SyncTarget::Slack,
                    SyncTarget::Gmail,
                ],
                confirmed: true,
                gmail_recipient: Some("equipe@exemple.sn".to_string()),
            },
            dir.path(),
        )
        .await
        .expect("dry-run sync must succeed");

        assert_eq!(outcomes.len(), 4);
        for out in outcomes {
            assert!(out.mode == "dry_run" || out.mode == "live");
            if out.mode == "dry_run" {
                let path = out.exported_file.expect("dry_run must export file");
                assert!(std::path::Path::new(&path).exists());
            }
        }
    }
}

use std::time::Instant;

use crate::agents::json_extract::strip_sql_fences;
use crate::error::CoreResult;
use crate::llm::{LlmBackend, LlmRequest, ProviderKind};
use crate::model::{AgentStepLog, SqlValidationReport};
use crate::prompt_loader::{PromptLoader, DEFAULT_SQL_FIXER_PROMPT};
use crate::storage::validate_sql_in_sandbox;

/// Exécute réellement le DDL dans la sandbox SQLite `:memory:`.
/// Si SQLite remonte une erreur, l'Agent Ingénieur BDD lit l'erreur exacte et corrige
/// le script SQL automatiquement (jusqu'à `max_attempts` tentatives).
pub async fn validate_or_autofix_sql(
    llm: &dyn LlmBackend,
    loader: &PromptLoader,
    preferred_provider: Option<ProviderKind>,
    initial_ddl: &str,
    seed_sql: &str,
    max_attempts: u32,
) -> CoreResult<(String, SqlValidationReport, Vec<AgentStepLog>)> {
    let mut current_ddl = initial_ddl.to_string();
    let mut logs = Vec::new();
    let max_tries = max_attempts.max(1);

    for attempt in 1..=max_tries {
        let started = Instant::now();
        let seed_arg = if attempt == 1 { Some(seed_sql) } else { None };
        let report = validate_sql_in_sandbox(&current_ddl, seed_arg, attempt);
        let elapsed = started.elapsed().as_millis() as u64;

        if report.valid {
            logs.push(AgentStepLog {
                agent: "Ingénieur BDD".to_string(),
                tool: "sqlite_sandbox".to_string(),
                status: "ok".to_string(),
                duration_ms: elapsed,
                detail: format!(
                    "Essai {attempt}/{max_tries} validé : {} table(s), {} ligne(s) testée(s)",
                    report.tables_created.len(),
                    report.rows_inserted
                ),
            });
            return Ok((current_ddl, report, logs));
        }

        let err_summary = report.errors.join(" ; ");
        logs.push(AgentStepLog {
            agent: "Ingénieur BDD".to_string(),
            tool: "sqlite_sandbox".to_string(),
            status: "retry".to_string(),
            duration_ms: elapsed,
            detail: format!("Essai {attempt}/{max_tries} échoué : {err_summary}"),
        });

        if attempt == max_tries {
            return Ok((current_ddl, report, logs));
        }

        let fix_start = Instant::now();
        let base_prompt = loader.load_prompt("03_ingenieur_bdd.md", DEFAULT_SQL_FIXER_PROMPT);
        let sql_knowledge = loader.load_knowledge(&["regles_sql_sqlite.md"]);
        let system_prompt = if sql_knowledge.is_empty() {
            base_prompt
        } else {
            format!("{base_prompt}\n\n{sql_knowledge}")
        };
        let user_prompt = format!(
            "Script SQLite qui a échoué :\n{current_ddl}\n\nErreur exacte renvoyée par SQLite :\n{err_summary}\n\nRenvoie uniquement le script CREATE TABLE corrigé."
        );

        let resp = llm
            .complete(&LlmRequest {
                system_prompt,
                user_prompt,
                preferred_provider,
                temperature: 0.1,
                json_mode: false,
                max_tokens: Some(4096),
            })
            .await?;

        current_ddl = strip_sql_fences(&resp.content);
        logs.push(AgentStepLog {
            agent: "Ingénieur BDD".to_string(),
            tool: "sql_autofix".to_string(),
            status: "ok".to_string(),
            duration_ms: fix_start.elapsed().as_millis() as u64,
            detail: format!("Correctif SQL proposé via {}", resp.provider),
        });
    }

    unreachable!("max_tries >= 1 garantit un retour dans la boucle")
}

//! Connecteur **Gmail SMTP SSL** générant un récapitulatif HTML échappé contre XSS
//! accompagné des pièces jointes techniques, avec dispatch optionnel par e-mail aux assignés
//! et bascule *Dry-Run*.

use std::collections::BTreeMap;
use std::path::Path;

use lettre::message::{Attachment, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::connectors::{write_dry_run_file, SyncOutcome, SyncTarget};
use crate::llm::providers::non_empty_env;
use crate::model::{sanitize_ident, AnalysisBundle, SprintTask};

/// Envoie le dossier technique complet (HTML + pièces jointes `schema.sql`, `mcd.svg`,
/// `diagram.puml`, `project.mdj`) via Gmail SMTP SSL (`465`, Mot de passe d'application).
///
/// Lorsque `dispatch_to_assignees` est activé, envoie également une feuille de route
/// filtrée individuelle à chaque adresse e-mail valide assignée dans le backlog.
pub(crate) async fn sync_gmail(
    bundle: &AnalysisBundle,
    recipient: Option<&str>,
    dispatch_to_assignees: bool,
    export_dir: &Path,
) -> SyncOutcome {
    let html_body = build_gmail_html(bundle);
    let (Some(user), Some(app_pass)) = (
        non_empty_env("GMAIL_USER"),
        non_empty_env("GMAIL_APP_PASSWORD"),
    ) else {
        return dry_run(
            export_dir,
            &bundle.model.name,
            &html_body,
            "GMAIL_USER ou GMAIL_APP_PASSWORD absent : récapitulatif HTML exporté en local",
        );
    };

    let target_email = recipient
        .map(str::trim)
        .filter(|s| is_valid_email_recipient(s))
        .unwrap_or(&user);

    match send_smtp_email(&user, &app_pass, target_email, bundle, &html_body).await {
        Ok(()) => {
            let mut extra = String::new();
            if dispatch_to_assignees {
                let sent = dispatch_assignee_roadmaps(&user, &app_pass, bundle).await;
                if sent > 0 {
                    extra = format!(" + {sent} feuille(s) de route envoyée(s) aux membres assignés");
                }
            }
            SyncOutcome {
                target: SyncTarget::Gmail,
                mode: "live".to_string(),
                url: None,
                exported_file: None,
                detail: format!(
                    "Dossier complet envoyé par e-mail à {target_email} (4 pièces jointes){extra}."
                ),
            }
        }
        Err(err) => dry_run(
            export_dir,
            &bundle.model.name,
            &html_body,
            &format!("Mode secours hors-ligne ({err}) : récapitulatif HTML exporté en local"),
        ),
    }
}

async fn dispatch_assignee_roadmaps(user: &str, app_pass: &str, bundle: &AnalysisBundle) -> usize {
    let mut by_email: BTreeMap<String, Vec<(u32, &SprintTask)>> = BTreeMap::new();
    for sprint in &bundle.model.sprints {
        for task in &sprint.tasks {
            let email = task.assignee_email.trim().to_lowercase();
            if is_valid_email_recipient(&email) {
                by_email.entry(email).or_default().push((sprint.number, task));
            }
        }
    }

    let Ok(mailer) = AsyncSmtpTransport::<Tokio1Executor>::relay("smtp.gmail.com").map(|b| {
        b.credentials(Credentials::new(user.to_string(), app_pass.to_string()))
            .build()
    }) else {
        return 0;
    };

    let mut sent = 0_usize;
    for (email, tasks) in by_email {
        let html = build_assignee_roadmap_html(&bundle.model.name, &email, &tasks);
        let (Ok(from), Ok(to)) = (user.parse(), email.parse()) else {
            continue;
        };
        let Ok(msg) = Message::builder()
            .from(from)
            .to(to)
            .subject(format!(
                "[SunuArchi] Vos {} tickets assignés — {}",
                tasks.len(),
                bundle.model.name
            ))
            .singlepart(SinglePart::html(html))
        else {
            continue;
        };
        if mailer.send(msg).await.is_ok() {
            sent += 1;
        }
    }
    sent
}

/// Construit une feuille de route HTML personnalisée contenant uniquement les tickets assignés
/// à un membre précis (échappée contre XSS).
pub fn build_assignee_roadmap_html(
    project_name: &str,
    assignee_email: &str,
    tasks: &[(u32, &SprintTask)],
) -> String {
    let total_hours: u32 = tasks.iter().map(|(_, t)| t.hours).sum();
    let rows: String = tasks
        .iter()
        .map(|(sprint_num, t)| {
            let subtasks = if t.subtasks.is_empty() {
                String::new()
            } else {
                format!(
                    "<ul style=\"margin:4px 0 0 16px;color:#444;\">{}</ul>",
                    t.subtasks
                        .iter()
                        .map(|s| format!("<li>{}</li>", escape_html(s)))
                        .collect::<String>()
                )
            };
            format!(
                "<tr><td style=\"padding:6px;border-bottom:1px solid #e4e4e7;\"><code>{}</code></td>\
                 <td style=\"padding:6px;border-bottom:1px solid #e4e4e7;\">S{}</td>\
                 <td style=\"padding:6px;border-bottom:1px solid #e4e4e7;\"><b>{}</b><div style=\"font-size:12px;color:#555;\">{}</div>{}</td>\
                 <td style=\"padding:6px;border-bottom:1px solid #e4e4e7;text-align:right;\">{} h</td></tr>",
                escape_html(&t.key),
                sprint_num,
                escape_html(&t.title),
                escape_html(&t.epic),
                subtasks,
                t.hours
            )
        })
        .collect();

    format!(
        r#"<!DOCTYPE html>
<html lang="fr"><body style="font-family:Segoe UI,Arial,sans-serif;color:#111;max-width:720px;margin:auto;">
<h2 style="border-bottom:2px solid #111;padding-bottom:6px;">Feuille de route — {project}</h2>
<p>Assigné à : <b>{email}</b> · <b>{count} ticket(s)</b> · Charge totale : <b>{total_hours} h</b></p>
<table style="width:100%;border-collapse:collapse;font-size:13px;">
<thead><tr style="border-bottom:1.5px solid #111;"><th align="left">Clé</th><th align="left">Sprint</th><th align="left">Ticket &amp; Sous-tâches</th><th align="right">Charge</th></tr></thead>
<tbody>{rows}</tbody>
</table>
</body></html>"#,
        project = escape_html(project_name),
        email = escape_html(assignee_email),
        count = tasks.len(),
    )
}

/// Vérifie qu'une adresse e-mail destinataire est bien formée et dépourvue de caractères
/// de contrôle ou de chevrons (`<`, `>`) pouvant injecter des en-têtes SMTP.
pub fn is_valid_email_recipient(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 254 {
        return false;
    }
    if trimmed
        .chars()
        .any(|c| c.is_control() || matches!(c, '<' | '>' | ',' | ';' | '"' | ' ' | '\t'))
    {
        return false;
    }
    let mut parts = trimmed.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty() && !domain.is_empty() && domain.contains('.')
}

async fn send_smtp_email(
    user: &str,
    app_pass: &str,
    recipient: &str,
    bundle: &AnalysisBundle,
    html_body: &str,
) -> Result<(), String> {
    let from = user
        .parse()
        .map_err(|e| format!("Expéditeur invalide: {e}"))?;
    let to = recipient
        .parse()
        .map_err(|e| format!("Destinataire invalide: {e}"))?;

    let slug = sanitize_ident(&bundle.model.name);
    let multipart = MultiPart::mixed()
        .singlepart(SinglePart::html(html_body.to_string()))
        .singlepart(Attachment::new(format!("{slug}_schema.sql")).body(
            bundle.artifacts.sql_ddl.clone(),
            "text/plain".parse().map_err(|e| format!("MIME: {e}"))?,
        ))
        .singlepart(Attachment::new(format!("{slug}_mcd.svg")).body(
            bundle.artifacts.merise_mcd_svg.clone(),
            "image/svg+xml".parse().map_err(|e| format!("MIME: {e}"))?,
        ))
        .singlepart(Attachment::new(format!("{slug}.puml")).body(
            bundle.artifacts.plantuml.clone(),
            "text/plain".parse().map_err(|e| format!("MIME: {e}"))?,
        ))
        .singlepart(
            Attachment::new(format!("{slug}.mdj")).body(
                bundle.artifacts.staruml_mdj.clone(),
                "application/json"
                    .parse()
                    .map_err(|e| format!("MIME: {e}"))?,
            ),
        );

    let email = Message::builder()
        .from(from)
        .to(to)
        .subject(format!(
            "[SunuArchi] Dossier technique — {}",
            bundle.model.name
        ))
        .multipart(multipart)
        .map_err(|e| format!("Construction e-mail: {e}"))?;

    let creds = Credentials::new(user.to_string(), app_pass.to_string());
    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay("smtp.gmail.com")
        .map_err(|e| format!("Relais SMTP: {e}"))?
        .credentials(creds)
        .build();

    mailer
        .send(email)
        .await
        .map_err(|e| format!("Envoi SMTP: {e}"))?;
    Ok(())
}

/// Construit le récapitulatif HTML complet du dossier technique en échappant
/// systématiquement tous les champs dynamiques contre les injections HTML/XSS.
pub fn build_gmail_html(bundle: &AnalysisBundle) -> String {
    let sprints_html: String = bundle
        .model
        .sprints
        .iter()
        .map(|s| {
            let tasks: String = s
                .tasks
                .iter()
                .map(|t| {
                    let key_str = if t.key.trim().is_empty() {
                        String::new()
                    } else {
                        format!("[{}] ", escape_html(&t.key))
                    };
                    let assignee_str = if t.assignee_email.trim().is_empty() {
                        String::new()
                    } else {
                        format!(" · Assigné : {}", escape_html(&t.assignee_email))
                    };
                    format!(
                        "<li><b>{key_str}[{}] {}</b> ({}h · {}{assignee_str}) — {}</li>",
                        escape_html(t.priority.as_str()),
                        escape_html(&t.title),
                        t.hours,
                        escape_html(&t.role),
                        escape_html(&t.user_story)
                    )
                })
                .collect();
            format!(
                "<h4>Sprint {} — {}</h4><ul>{}</ul>",
                s.number,
                escape_html(&s.goal),
                tasks
            )
        })
        .collect();

    format!(
        r#"<!DOCTYPE html>
<html lang="fr"><body style="font-family:Segoe UI,Arial,sans-serif;color:#111;max-width:680px;margin:auto;">
<h2 style="border-bottom:2px solid #000;padding-bottom:6px;">SunuArchi — Dossier Technique : {name}</h2>
<p><b>Résumé :</b> {summary}</p>
<p><b>Validation SQLite :</b> {tables} table(s) vérifiée(s) (0 erreur).</p>
<p><b>Estimation budgétaire :</b> {hours} heures (~{days} jours) — <b>{min_fcfa} à {max_fcfa} FCFA</b>.</p>
<h3>Plan de Sprints</h3>
{sprints_html}
<hr><p style="font-size:12px;color:#555;">Pièces jointes : schema.sql · mcd.svg · diagram.puml · project.mdj — SunuArchi</p>
</body></html>"#,
        name = escape_html(&bundle.model.name),
        summary = escape_html(&bundle.model.summary),
        tables = bundle.sql_report.tables_created.len(),
        hours = bundle.estimate.total_hours,
        days = bundle.estimate.total_days,
        min_fcfa = bundle.estimate.min_fcfa,
        max_fcfa = bundle.estimate.max_fcfa,
    )
}

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

fn dry_run(export_dir: &Path, project_name: &str, html: &str, reason: &str) -> SyncOutcome {
    let filename = format!("{}_gmail_dossier.html", sanitize_ident(project_name));
    let saved = write_dry_run_file(export_dir, &filename, html);
    SyncOutcome {
        target: SyncTarget::Gmail,
        mode: "dry_run".to_string(),
        url: None,
        exported_file: saved,
        detail: reason.to_string(),
    }
}

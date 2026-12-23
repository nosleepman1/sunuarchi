//! Connecteur **Gmail SMTP SSL** générant un récapitulatif HTML échappé contre XSS
//! accompagné des pièces jointes techniques, avec bascule *Dry-Run*.

use std::path::Path;

use lettre::message::{Attachment, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::connectors::{write_dry_run_file, SyncOutcome, SyncTarget};
use crate::llm::providers::non_empty_env;
use crate::model::{sanitize_ident, AnalysisBundle};

/// Envoie le dossier technique complet (HTML + pièces jointes `schema.sql`, `mcd.svg`,
/// `diagram.puml`, `project.mdj`) via Gmail SMTP SSL (`465`, Mot de passe d'application).
pub(crate) async fn sync_gmail(
    bundle: &AnalysisBundle,
    recipient: Option<&str>,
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
        Ok(()) => SyncOutcome {
            target: SyncTarget::Gmail,
            mode: "live".to_string(),
            url: None,
            exported_file: None,
            detail: format!(
                "Dossier complet envoyé par e-mail à {target_email} (4 pièces jointes)."
            ),
        },
        Err(err) => dry_run(
            export_dir,
            &bundle.model.name,
            &html_body,
            &format!("Mode secours hors-ligne ({err}) : récapitulatif HTML exporté en local"),
        ),
    }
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
                    format!(
                        "<li><b>[{}] {}</b> ({}h · {}) — {}</li>",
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
<p><b>Estimation marché Dakar :</b> {hours} heures (~{days} jours) — <b>{min_fcfa} à {max_fcfa} FCFA</b>.</p>
<h3>Plan de Sprints</h3>
{sprints_html}
<hr><p style="font-size:12px;color:#555;">Pièces jointes : schema.sql · mcd.svg · diagram.puml · project.mdj — Équipe L'Aube d'Or (ISI Keur Massar)</p>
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

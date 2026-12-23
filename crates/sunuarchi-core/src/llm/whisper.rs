//! Transcription vocale sécurisée via **Groq Whisper** (`whisper-large-v3-turbo`).

use std::time::Duration;

use reqwest::multipart::{Form, Part};
use reqwest::Client;

use crate::error::{CoreError, CoreResult};
use crate::llm::providers::non_empty_env;
use crate::model::sanitize_ident;

/// Taille maximale autorisée pour un fichier audio transmis à Whisper (15 Mio).
pub const MAX_AUDIO_BYTES: usize = 15 * 1024 * 1024;

const ALLOWED_AUDIO_EXTENSIONS: [&str; 5] = ["webm", "wav", "mp3", "ogg", "m4a"];

/// Nettoie un nom de fichier audio (extraction du nom de base, nettoyage du préfixe via
/// [`sanitize_ident`] et liste blanche d'extensions audio : `webm`, `wav`, `mp3`, `ogg`, `m4a`).
/// Retourne `"audio.webm"` si le nom ou l'extension est invalide.
pub fn sanitize_audio_filename(raw: &str) -> String {
    let basename = raw.rsplit(['/', '\\']).next().unwrap_or("").trim();
    if basename.is_empty() {
        return "audio.webm".to_string();
    }
    let Some((stem, ext)) = basename.rsplit_once('.') else {
        return "audio.webm".to_string();
    };
    let ext_lower = ext.trim().to_ascii_lowercase();
    if stem.trim().is_empty() || !ALLOWED_AUDIO_EXTENSIONS.contains(&ext_lower.as_str()) {
        return "audio.webm".to_string();
    }
    format!("{}.{ext_lower}", sanitize_ident(stem))
}

/// Transcrit un fichier audio (WAV, MP3, OGG, M4A, WebM, max 15 Mio) en texte français via Groq Whisper.
///
/// # Errors
/// Retourne [`CoreError::InvalidInput`] si l'audio est vide ou dépasse [`MAX_AUDIO_BYTES`],
/// [`CoreError::Config`] si `GROQ_API_KEY` est absente, ou [`CoreError::LlmProvider`] en cas d'erreur API.
pub async fn transcribe_audio_bytes(audio_bytes: Vec<u8>, filename: &str) -> CoreResult<String> {
    if audio_bytes.is_empty() {
        return Err(CoreError::InvalidInput("Fichier audio vide".to_string()));
    }
    if audio_bytes.len() > MAX_AUDIO_BYTES {
        return Err(CoreError::InvalidInput(
            "Fichier audio trop volumineux (limite maximale : 15 Mio)".to_string(),
        ));
    }

    let _ = dotenvy::dotenv();
    let api_key = non_empty_env("GROQ_API_KEY")
        .or_else(|| non_empty_env("GROQ_API_KEY_BACKUP"))
        .ok_or_else(|| {
            CoreError::Config(
                "GROQ_API_KEY requise pour la transcription vocale Whisper".to_string(),
            )
        })?;

    let safe_filename = sanitize_audio_filename(filename);
    let file_part = Part::bytes(audio_bytes).file_name(safe_filename);
    let form = Form::new()
        .part("file", file_part)
        .text("model", "whisper-large-v3-turbo")
        .text("language", "fr")
        .text("response_format", "json");

    let client = Client::new();
    let resp = client
        .post("https://api.groq.com/openai/v1/audio/transcriptions")
        .timeout(Duration::from_secs(30))
        .bearer_auth(api_key)
        .multipart(form)
        .send()
        .await
        .map_err(|e| CoreError::LlmProvider {
            provider: "Groq Whisper".to_string(),
            message: e.without_url().to_string(),
        })?;

    let status = resp.status();
    let body = resp.text().await.map_err(|e| CoreError::LlmProvider {
        provider: "Groq Whisper".to_string(),
        message: e.without_url().to_string(),
    })?;
    if !status.is_success() {
        let truncated: String = body.chars().take(240).collect();
        return Err(CoreError::LlmProvider {
            provider: "Groq Whisper".to_string(),
            message: format!("HTTP {status}: {truncated}"),
        });
    }

    let parsed: serde_json::Value = serde_json::from_str(&body)?;
    let text = parsed["text"]
        .as_str()
        .ok_or_else(|| CoreError::LlmProvider {
            provider: "Groq Whisper".to_string(),
            message: "Champ 'text' absent de la réponse Whisper".to_string(),
        })?;

    Ok(text.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_audio_filenames_against_traversal_and_unknown_extensions() {
        assert_eq!(sanitize_audio_filename("vocal.webm"), "vocal.webm");
        assert_eq!(
            sanitize_audio_filename("C:\\Users\\demo\\Mon Vocal!.MP3"),
            "mon_vocal.mp3"
        );
        assert_eq!(
            sanitize_audio_filename("../../etc/passwd.wav"),
            "passwd.wav"
        );
        assert_eq!(sanitize_audio_filename("payload.exe"), "audio.webm");
        assert_eq!(sanitize_audio_filename(""), "audio.webm");
        assert_eq!(sanitize_audio_filename(".webm"), "audio.webm");
    }

    #[tokio::test]
    async fn rejects_empty_and_oversized_audio_before_network_call() {
        let empty_err = transcribe_audio_bytes(Vec::new(), "note.webm")
            .await
            .expect_err("empty audio must fail");
        assert!(matches!(empty_err, CoreError::InvalidInput(_)));

        let too_big = vec![0_u8; MAX_AUDIO_BYTES + 1];
        let size_err = transcribe_audio_bytes(too_big, "note.webm")
            .await
            .expect_err("oversized audio must fail");
        assert!(matches!(size_err, CoreError::InvalidInput(_)));
    }
}

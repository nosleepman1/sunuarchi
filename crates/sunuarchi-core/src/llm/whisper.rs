use std::time::Duration;

use reqwest::multipart::{Form, Part};
use reqwest::Client;

use crate::error::{CoreError, CoreResult};
use crate::llm::providers::non_empty_env;

/// Transcrit un fichier audio (WAV, MP3, OGG, M4A, WebM) en texte français via Groq Whisper.
pub async fn transcribe_audio_bytes(audio_bytes: Vec<u8>, filename: &str) -> CoreResult<String> {
    let _ = dotenvy::dotenv();
    let api_key = non_empty_env("GROQ_API_KEY")
        .or_else(|| non_empty_env("GROQ_API_KEY_BACKUP"))
        .ok_or_else(|| {
            CoreError::Config(
                "GROQ_API_KEY requise pour la transcription vocale Whisper".to_string(),
            )
        })?;

    if audio_bytes.is_empty() {
        return Err(CoreError::InvalidInput("Fichier audio vide".to_string()));
    }

    let file_part = Part::bytes(audio_bytes).file_name(filename.to_string());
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
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        return Err(CoreError::LlmProvider {
            provider: "Groq Whisper".to_string(),
            message: format!("HTTP {status}: {body}"),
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

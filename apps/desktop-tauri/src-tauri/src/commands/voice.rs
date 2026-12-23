//! Commande IPC de transcription vocale via Groq Whisper (`whisper-large-v3-turbo`).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use sunuarchi_core::{transcribe_audio_bytes, MAX_AUDIO_BYTES};

/// Décode un enregistrement audio envoyé en Base64 depuis la WebView (WebM/WAV/OGG, max 15 Mio)
/// et le transcrit en français via Groq Whisper.
///
/// # Arguments
/// * `audio_base64` - Flux audio encodé en Base64 (avec ou sans préfixe `data:...;base64,`).
/// * `filename` - Nom logique du fichier avec extension (ex. `vocal.webm` ou `vocal.wav`).
///
/// # Errors
/// Retourne une erreur si le Base64 est vide, dépasse 15 Mio décodés, est invalide
/// ou si l'API Whisper est indisponible.
#[tauri::command]
pub async fn transcribe_voice(audio_base64: String, filename: String) -> Result<String, String> {
    let bytes = decode_audio_base64(&audio_base64)?;
    let safe_name = if filename.trim().is_empty() {
        "audio.webm"
    } else {
        filename.trim()
    };

    transcribe_audio_bytes(bytes, safe_name)
        .await
        .map_err(|err| err.to_string())
}

fn decode_audio_base64(audio_base64: &str) -> Result<Vec<u8>, String> {
    let cleaned = audio_base64
        .split(',')
        .next_back()
        .unwrap_or(audio_base64)
        .trim();

    if cleaned.is_empty() {
        return Err("Le flux audio Base64 ne peut pas être vide.".to_string());
    }

    let estimated_decoded = (cleaned.len() / 4).saturating_mul(3);
    if estimated_decoded > MAX_AUDIO_BYTES + 3 {
        return Err("Fichier audio trop volumineux (limite maximale : 15 Mio).".to_string());
    }

    let bytes = STANDARD
        .decode(cleaned)
        .map_err(|e| format!("Décodage audio Base64 invalide : {e}"))?;

    if bytes.is_empty() {
        return Err("Le flux audio décodé est vide.".to_string());
    }
    if bytes.len() > MAX_AUDIO_BYTES {
        return Err("Fichier audio trop volumineux (limite maximale : 15 Mio).".to_string());
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_invalid_and_oversized_base64_before_decoding() {
        assert!(decode_audio_base64("   ").is_err());
        assert!(decode_audio_base64("!!!bad!!!").is_err());

        let huge_base64 = "A".repeat((MAX_AUDIO_BYTES / 3) * 4 + 32);
        let err = decode_audio_base64(&huge_base64).expect_err("must reject > 15 MiB");
        assert!(err.contains("15 Mio"));
    }
}

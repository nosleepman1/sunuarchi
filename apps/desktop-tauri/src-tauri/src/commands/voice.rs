//! Commande IPC de transcription vocale via Groq Whisper (`whisper-large-v3-turbo`).

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use sunuarchi_core::transcribe_audio_bytes;

/// Décode un enregistrement audio envoyé en Base64 depuis la WebView (WebM/WAV/OGG)
/// et le transcrit en français via Groq Whisper.
///
/// # Arguments
/// * `audio_base64` - Flux audio encodé en Base64 (sans préfixe `data:...;base64,`).
/// * `filename` - Nom logique du fichier avec extension (ex. `vocal.webm` ou `vocal.wav`).
///
/// # Errors
/// Retourne une erreur si le Base64 est invalide ou si l'API Whisper est indisponible.
#[tauri::command]
pub async fn transcribe_voice(audio_base64: String, filename: String) -> Result<String, String> {
    let cleaned = audio_base64
        .split(',')
        .next_back()
        .unwrap_or(&audio_base64)
        .trim();
    let bytes = STANDARD
        .decode(cleaned)
        .map_err(|e| format!("Décodage audio Base64 invalide : {e}"))?;

    transcribe_audio_bytes(bytes, &filename)
        .await
        .map_err(|err| err.to_string())
}

//! Commandes IPC Tauri pour piloter le mode **SunuArchi Remote** (téléphone → PC, QR Code,
//! SSE temps réel et tunnel HTTPS 4G optionnel).

use sunuarchi_core::RemoteStatus;
use tauri::State;

use crate::state::DesktopState;

/// Retourne l'état actuel du serveur Remote (actif/inactif, IP locale, QR Code SVG, tunnel HTTPS).
#[tauri::command]
pub async fn get_remote_status(state: State<'_, DesktopState>) -> Result<RemoteStatus, String> {
    Ok(state.remote.status().await)
}

/// Démarre le serveur Remote local (`0.0.0.0:8787` par défaut) et génère un QR Code d'appairage.
///
/// # Errors
/// Retourne une erreur si aucun port TCP local ne peut être ouvert.
#[tauri::command]
pub async fn start_remote_server(
    state: State<'_, DesktopState>,
    port: Option<u16>,
) -> Result<RemoteStatus, String> {
    state.remote.start(port.unwrap_or(8787)).await
}

/// Arrête immédiatement le serveur Remote et ferme tout tunnel HTTPS actif.
#[tauri::command]
pub async fn stop_remote_server(state: State<'_, DesktopState>) -> Result<RemoteStatus, String> {
    Ok(state.remote.stop().await)
}

/// Renouvelle le jeton 256 bits : révoque instantanément tous les téléphones appairés.
///
/// # Errors
/// Retourne une erreur si le mode Remote n'est pas actif.
#[tauri::command]
pub async fn revoke_remote_sessions(
    state: State<'_, DesktopState>,
) -> Result<RemoteStatus, String> {
    state.remote.revoke_and_rotate().await
}

/// Ouvre un tunnel HTTPS chiffré 4G/5G via `cloudflared` et régénère le QR Code HTTPS.
///
/// # Errors
/// Retourne une erreur si `cloudflared` n'est pas installé ou si le tunnel expire.
#[tauri::command]
pub async fn start_remote_tunnel(state: State<'_, DesktopState>) -> Result<RemoteStatus, String> {
    state.remote.start_https_tunnel().await
}

/// Ferme le tunnel HTTPS 4G tout en conservant le serveur Wi-Fi local actif.
#[tauri::command]
pub async fn stop_remote_tunnel(state: State<'_, DesktopState>) -> Result<RemoteStatus, String> {
    state.remote.stop_https_tunnel().await
}

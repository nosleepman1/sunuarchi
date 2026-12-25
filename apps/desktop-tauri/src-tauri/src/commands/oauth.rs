//! Connexion OAuth 1-clic 100 % locale (sans serveur backend cloud) pour les étudiants et
//! développeurs : **GitHub Device Flow** + sélecteur de dépôts, et **Trello OAuth loopback**.
//!
//! Tous les jetons obtenus sont enregistrés directement dans le fichier `.env` local
//! (`%LOCALAPPDATA%\sn.isi.aubedor.sunuarchi\.env`) et ne sont jamais renvoyés en clair au frontend.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use reqwest::Client;
use serde::Serialize;
use serde_json::Value;
use tauri::State;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use uuid::Uuid;

use crate::commands::settings::upsert_env_file;
use crate::state::DesktopState;

/// Réponse d'initialisation du GitHub OAuth Device Flow (`github.com/login/device`).
#[derive(Debug, Clone, Serialize)]
pub struct GitHubDeviceFlowStart {
    /// Code technique interne utilisé pour le polling (opaque).
    pub device_code: String,
    /// Code court à 8 caractères à saisir sur `verification_uri` (ex. `ABCD-1234`).
    pub user_code: String,
    /// Page officielle GitHub à ouvrir dans le navigateur (`https://github.com/login/device`).
    pub verification_uri: String,
    /// Durée de validité en secondes.
    pub expires_in: u64,
    /// Intervalle minimal recommandé entre deux vérifications (en secondes).
    pub interval: u64,
}

/// État d'une tentative de polling du GitHub OAuth Device Flow.
#[derive(Debug, Clone, Serialize)]
pub struct GitHubDevicePollResult {
    /// `"pending"`, `"authorized"`, `"expired"` ou `"error"`.
    pub status: String,
    /// Message lisible pour l'interface utilisateur.
    pub detail: String,
}

/// Dépôt GitHub accessible par l'utilisateur connecté (pour sélection sans saisie manuelle).
#[derive(Debug, Clone, Serialize)]
pub struct GitHubRepoChoice {
    /// Nom complet au format `owner/repo`.
    pub full_name: String,
    /// Indique si le dépôt est privé.
    pub private: bool,
    /// Branche par défaut (`main`, `master`, etc.).
    pub default_branch: String,
}

/// Session OAuth locale éphémère ouverte pour autoriser Trello en 1 clic.
#[derive(Debug, Clone, Serialize)]
pub struct TrelloLocalOAuthSession {
    /// URL d'autorisation Trello à ouvrir dans le navigateur.
    pub authorize_url: String,
    /// Port loopback local qui attend le retour (`127.0.0.1:<port>`).
    pub callback_port: u16,
}

/// Démarre un flux **GitHub OAuth Device Flow** (zéro secret client, adapté aux apps Desktop).
///
/// # Errors
/// Retourne une erreur si aucun `GITHUB_OAUTH_CLIENT_ID` n'est configuré ou si GitHub est inaccessible.
#[tauri::command]
pub async fn start_github_device_flow(
    client_id_override: Option<String>,
) -> Result<GitHubDeviceFlowStart, String> {
    let client_id = resolve_github_client_id(client_id_override.as_deref())?;
    let client = Client::new();
    let resp = client
        .post("https://github.com/login/device/code")
        .timeout(Duration::from_secs(15))
        .header("Accept", "application/json")
        .form(&[("client_id", client_id.as_str()), ("scope", "repo")])
        .send()
        .await
        .map_err(|e| format!("GitHub Device Flow inaccessible : {}", e.without_url()))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Lecture réponse GitHub impossible : {}", e.without_url()))?;
    if !status.is_success() {
        return Err(format!("GitHub a répondu HTTP {status}."));
    }

    let parsed: Value =
        serde_json::from_str(&body).map_err(|e| format!("Réponse JSON GitHub invalide : {e}"))?;
    if let Some(err) = parsed["error_description"]
        .as_str()
        .or_else(|| parsed["error"].as_str())
    {
        return Err(format!("GitHub OAuth : {err}"));
    }

    let device_code = parsed["device_code"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Champ device_code absent de la réponse GitHub.".to_string())?;
    let user_code = parsed["user_code"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Champ user_code absent de la réponse GitHub.".to_string())?;
    let verification_uri = parsed["verification_uri"]
        .as_str()
        .filter(|uri| uri.starts_with("https://github.com/"))
        .unwrap_or("https://github.com/login/device");

    Ok(GitHubDeviceFlowStart {
        device_code: device_code.to_string(),
        user_code: user_code.to_string(),
        verification_uri: verification_uri.to_string(),
        expires_in: parsed["expires_in"].as_u64().unwrap_or(900),
        interval: parsed["interval"].as_u64().unwrap_or(5).max(5),
    })
}

/// Vérifie si l'utilisateur a validé le code GitHub dans son navigateur ; si oui, enregistre
/// automatiquement `GITHUB_TOKEN` dans le `.env` local (sans jamais renvoyer le jeton en clair).
///
/// # Errors
/// Retourne une erreur en cas d'échec réseau ou d'écriture disque.
#[tauri::command]
pub async fn poll_github_device_flow(
    state: State<'_, DesktopState>,
    device_code: String,
    client_id_override: Option<String>,
) -> Result<GitHubDevicePollResult, String> {
    let client_id = resolve_github_client_id(client_id_override.as_deref())?;
    if device_code.trim().is_empty() {
        return Err("Code de session GitHub manquant.".to_string());
    }

    let client = Client::new();
    let resp = client
        .post("https://github.com/login/oauth/access_token")
        .timeout(Duration::from_secs(15))
        .header("Accept", "application/json")
        .form(&[
            ("client_id", client_id.as_str()),
            ("device_code", device_code.trim()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ])
        .send()
        .await
        .map_err(|e| format!("Vérification GitHub impossible : {}", e.without_url()))?;

    let body = resp
        .text()
        .await
        .map_err(|e| format!("Lecture réponse GitHub impossible : {}", e.without_url()))?;
    let parsed: Value =
        serde_json::from_str(&body).map_err(|e| format!("JSON GitHub invalide : {e}"))?;

    let (result, maybe_token) = parse_github_poll_response(&parsed);
    if let Some(token) = maybe_token {
        if token.len() > 512 || token.contains(['\r', '\n', '\0']) {
            return Err("Format de jeton GitHub invalide.".to_string());
        }
        let mut updates = HashMap::new();
        updates.insert("GITHUB_TOKEN".to_string(), token.clone());
        updates.insert("GITHUB_OAUTH_CLIENT_ID".to_string(), client_id.clone());
        upsert_env_file(&state.env_path, &updates, &HashSet::new())?;
        std::env::set_var("GITHUB_TOKEN", token);
        std::env::set_var("GITHUB_OAUTH_CLIENT_ID", client_id);
    }

    Ok(result)
}

/// Liste les 30 dépôts GitHub les plus récents du compte connecté pour sélection en 1 clic.
///
/// # Errors
/// Retourne une erreur si `GITHUB_TOKEN` est absent ou si l'API GitHub refuse l'accès.
#[tauri::command]
pub async fn list_github_repos() -> Result<Vec<GitHubRepoChoice>, String> {
    let token = std::env::var("GITHUB_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Connectez d'abord GitHub avant de lister vos dépôts.".to_string())?;

    let client = Client::new();
    let resp = client
        .get("https://api.github.com/user/repos?sort=updated&per_page=30")
        .timeout(Duration::from_secs(15))
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "SunuArchi-Desktop")
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("API GitHub inaccessible : {}", e.without_url()))?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Lecture dépôts GitHub impossible : {}", e.without_url()))?;
    if !status.is_success() {
        return Err(format!("GitHub a répondu HTTP {status}."));
    }

    let parsed: Value =
        serde_json::from_str(&body).map_err(|e| format!("JSON dépôts invalide : {e}"))?;
    let repos = parsed
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let full_name = item["full_name"].as_str()?.to_string();
                    Some(GitHubRepoChoice {
                        full_name,
                        private: item["private"].as_bool().unwrap_or(false),
                        default_branch: item["default_branch"]
                            .as_str()
                            .unwrap_or("main")
                            .to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(repos)
}

/// Ouvre un serveur loopback éphémère sur `127.0.0.1:<port_libre>` pour capturer automatiquement
/// le jeton Trello après autorisation dans le navigateur (se ferme après 1 capture ou 180 s).
///
/// # Errors
/// Retourne une erreur si `TRELLO_API_KEY` est absente ou si le port loopback ne peut être ouvert.
#[tauri::command]
pub async fn start_trello_local_oauth(
    state: State<'_, DesktopState>,
    api_key_override: Option<String>,
) -> Result<TrelloLocalOAuthSession, String> {
    let api_key = api_key_override
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            std::env::var("TRELLO_API_KEY")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .ok_or_else(|| {
            "Renseignez d'abord votre TRELLO_API_KEY (clé publique Power-Up) pour lancer l'autorisation 1-clic."
                .to_string()
        })?;

    if !is_safe_token_chars(&api_key) || api_key.len() > 128 {
        return Err("Format TRELLO_API_KEY invalide.".to_string());
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Ouverture du callback local impossible : {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Lecture du port local impossible : {e}"))?
        .port();

    let authorize_url = build_trello_authorize_url(&api_key, port);
    let env_path = state.env_path.clone();
    let csrf_nonce = Uuid::new_v4().simple().to_string();

    // Persiste aussi la clé publique fournie si nouvelle
    let mut seed_updates = HashMap::new();
    seed_updates.insert("TRELLO_API_KEY".to_string(), api_key.clone());
    upsert_env_file(&env_path, &seed_updates, &HashSet::new())?;
    std::env::set_var("TRELLO_API_KEY", &api_key);

    tokio::spawn(async move {
        let _ = tokio::time::timeout(
            Duration::from_secs(180),
            run_trello_loopback_capture(listener, env_path, port, csrf_nonce),
        )
        .await;
    });

    Ok(TrelloLocalOAuthSession {
        authorize_url,
        callback_port: port,
    })
}

async fn read_http_request_bounded(stream: &mut TcpStream) -> Option<String> {
    const MAX_REQ_BYTES: usize = 4096;
    let mut data = Vec::with_capacity(1024);
    let mut chunk = [0_u8; 1024];

    let read_result = tokio::time::timeout(Duration::from_secs(5), async {
        let mut expected_total: Option<usize> = None;
        loop {
            let n = stream.read(&mut chunk).await.ok()?;
            if n == 0 {
                break;
            }
            let remaining = MAX_REQ_BYTES.saturating_sub(data.len());
            data.extend_from_slice(&chunk[..n.min(remaining)]);

            if expected_total.is_none() {
                if let Some(pos) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                    let header_end = pos + 4;
                    let headers_str = String::from_utf8_lossy(&data[..header_end]);
                    let content_len = headers_str
                        .lines()
                        .find_map(|line| {
                            let (k, v) = line.split_once(':')?;
                            k.eq_ignore_ascii_case("content-length")
                                .then(|| v.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .unwrap_or(0);
                    expected_total = Some((header_end + content_len).min(MAX_REQ_BYTES));
                }
            }

            if let Some(total) = expected_total {
                if data.len() >= total {
                    break;
                }
            }
            if data.len() >= MAX_REQ_BYTES {
                break;
            }
        }
        Some(String::from_utf8_lossy(&data).into_owned())
    })
    .await;

    read_result.ok().flatten()
}

fn verify_capture_headers(headers: &str, expected_port: u16, expected_nonce: &str) -> bool {
    let expected_origin = format!("http://127.0.0.1:{expected_port}");
    let mut origin_ok = false;
    let mut nonce_ok = false;

    for line in headers.lines().skip(1) {
        let Some((key, val)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        if key.eq_ignore_ascii_case("origin") && val == expected_origin {
            origin_ok = true;
        } else if key.eq_ignore_ascii_case("x-sunuarchi-nonce") && val == expected_nonce {
            nonce_ok = true;
        }
    }

    origin_ok && nonce_ok
}

async fn run_trello_loopback_capture(
    listener: TcpListener,
    env_path: std::path::PathBuf,
    port: u16,
    csrf_nonce: String,
) {
    // Attend au plus 6 requêtes HTTP (GET /callback + POST /capture + éventuel favicon/preflight)
    for _ in 0..6 {
        let Ok((mut stream, _)) = listener.accept().await else {
            break;
        };
        let Some(req_text) = read_http_request_bounded(&mut stream).await else {
            continue;
        };
        if req_text.is_empty() {
            continue;
        }
        let first_line = req_text.lines().next().unwrap_or("");

        if first_line.starts_with("GET /callback") {
            let html = format!(
                r#"<!doctype html><html lang="fr"><head><meta charset="utf-8"><title>SunuArchi · Trello</title></head><body style="font-family:Segoe UI,sans-serif;max-width:480px;margin:48px auto;padding:0 16px;color:#111"><h2>Finalisation Trello…</h2><p id="s">Capture du jeton local…</p><script>const m=location.hash.match(/token=([A-Za-z0-9_-]+)/);if(m){{fetch('/capture',{{method:'POST',headers:{{'X-SunuArchi-Nonce':'{csrf_nonce}'}},body:m[1]}}).then((r)=>{{if(!r.ok)throw new Error();document.getElementById('s').textContent='Trello connecté avec succès ! Vous pouvez fermer cet onglet et revenir dans SunuArchi.';}}).catch(()=>{{document.getElementById('s').textContent='Erreur de sauvegarde locale.';}});}}else{{document.getElementById('s').textContent='Jeton absent dans le retour Trello.';}}</script></body></html>"#
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                html.len(),
                html
            );
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.flush().await;
        } else if first_line.starts_with("POST /capture") {
            let (headers_part, body_part) = req_text.split_once("\r\n\r\n").unwrap_or((&req_text, ""));
            let body = body_part.trim().to_string();
            let headers_valid = verify_capture_headers(headers_part, port, &csrf_nonce);
            let token_valid = !body.is_empty() && is_safe_token_chars(&body) && body.len() <= 256;

            let (status_line, resp_body, captured) = if !headers_valid {
                ("HTTP/1.1 403 Forbidden", "Forbidden", false)
            } else if !token_valid {
                ("HTTP/1.1 400 Bad Request", "Bad Request", false)
            } else {
                let mut updates = HashMap::new();
                updates.insert("TRELLO_TOKEN".to_string(), body.clone());
                match upsert_env_file(&env_path, &updates, &HashSet::new()) {
                    Ok(()) => {
                        std::env::set_var("TRELLO_TOKEN", &body);
                        ("HTTP/1.1 200 OK", "OK", true)
                    }
                    Err(_) => ("HTTP/1.1 500 Internal Server Error", "Save Failed", false),
                }
            };

            let resp = format!(
                "{status_line}\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                resp_body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.flush().await;
            if captured {
                break;
            }
        } else {
            let resp = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            let _ = stream.write_all(resp.as_bytes()).await;
        }
    }
}

fn resolve_github_client_id(override_val: Option<&str>) -> Result<String, String> {
    let id = override_val
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .or_else(|| {
            std::env::var("GITHUB_OAUTH_CLIENT_ID")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .ok_or_else(|| {
            "Configurez GITHUB_OAUTH_CLIENT_ID (OAuth App publique avec Device Flow activé sur github.com/settings/developers) ou saisissez directement un GITHUB_TOKEN."
                .to_string()
        })?;
    if !is_safe_token_chars(&id) || id.len() > 128 {
        return Err("Format GITHUB_OAUTH_CLIENT_ID invalide.".to_string());
    }
    Ok(id)
}

fn is_safe_token_chars(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

fn parse_github_poll_response(parsed: &Value) -> (GitHubDevicePollResult, Option<String>) {
    if let Some(token) = parsed["access_token"].as_str().filter(|s| !s.is_empty()) {
        return (
            GitHubDevicePollResult {
                status: "authorized".to_string(),
                detail: "Compte GitHub connecté et sauvegardé localement.".to_string(),
            },
            Some(token.to_string()),
        );
    }

    match parsed["error"].as_str().unwrap_or("") {
        "authorization_pending" | "slow_down" => (
            GitHubDevicePollResult {
                status: "pending".to_string(),
                detail: "En attente de validation dans votre navigateur…".to_string(),
            },
            None,
        ),
        "expired_token" | "access_denied" => (
            GitHubDevicePollResult {
                status: "expired".to_string(),
                detail: "Session expirée ou refusée. Relancez la connexion GitHub.".to_string(),
            },
            None,
        ),
        other => (
            GitHubDevicePollResult {
                status: "error".to_string(),
                detail: format!(
                    "Erreur GitHub OAuth : {}",
                    parsed["error_description"].as_str().unwrap_or(other)
                ),
            },
            None,
        ),
    }
}

fn build_trello_authorize_url(api_key: &str, callback_port: u16) -> String {
    format!(
        "https://trello.com/1/authorize?expiration=30days&name=SunuArchi&scope=read,write&response_type=fragment&key={api_key}&return_url=http://127.0.0.1:{callback_port}/callback"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_github_client_id_and_rejects_injection_chars() {
        assert_eq!(
            resolve_github_client_id(Some("Ov23liAbCdEf1234")).expect("valid id"),
            "Ov23liAbCdEf1234"
        );
        assert!(resolve_github_client_id(Some("bad id\nnewline")).is_err());
    }

    #[test]
    fn parses_github_device_poll_states_correctly() {
        let (pending, tok1) =
            parse_github_poll_response(&json!({ "error": "authorization_pending" }));
        assert_eq!(pending.status, "pending");
        assert!(tok1.is_none());

        let (ok, tok2) = parse_github_poll_response(&json!({ "access_token": "gho_secret_token" }));
        assert_eq!(ok.status, "authorized");
        assert_eq!(tok2.as_deref(), Some("gho_secret_token"));

        let (expired, tok3) = parse_github_poll_response(&json!({ "error": "expired_token" }));
        assert_eq!(expired.status, "expired");
        assert!(tok3.is_none());
    }

    #[test]
    fn builds_clean_trello_local_loopback_url() {
        let url = build_trello_authorize_url("abc123key", 54321);
        assert!(url.starts_with("https://trello.com/1/authorize?"));
        assert!(url.contains("key=abc123key"));
        assert!(url.contains("return_url=http://127.0.0.1:54321/callback"));
    }

    #[test]
    fn verifies_trello_capture_origin_and_csrf_nonce() {
        let valid = "POST /capture HTTP/1.1\r\nOrigin: http://127.0.0.1:54321\r\nX-SunuArchi-Nonce: abc123";
        assert!(verify_capture_headers(valid, 54321, "abc123"));

        let wrong_origin = "POST /capture HTTP/1.1\r\nOrigin: https://evil.example\r\nX-SunuArchi-Nonce: abc123";
        assert!(!verify_capture_headers(wrong_origin, 54321, "abc123"));

        let missing_nonce = "POST /capture HTTP/1.1\r\nOrigin: http://127.0.0.1:54321";
        assert!(!verify_capture_headers(missing_nonce, 54321, "abc123"));
    }
}

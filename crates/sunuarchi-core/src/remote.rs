//! Serveur **Remote Control & Streaming SSE** embarqué pour piloter SunuArchi PC depuis un téléphone.
//!
//! Fonctionnement (mode Antigravity Remote) :
//! - Écoute sur le réseau local (`0.0.0.0:<port>`) et génère un **QR Code SVG** vectoriel.
//! - Optionnellement, ouvre un tunnel HTTPS chiffré 4G/5G via `cloudflared tunnel` en 1 clic.
//! - Protège toutes les routes `/api/remote/*` et `/remote/events` par un jeton 256 bits échangé
//!   une seule fois contre un cookie `HttpOnly; SameSite=Strict`.
//! - Diffuse en temps réel (SSE `text/event-stream`) toutes les étapes des 4 agents Rust exécutés
//!   sur le PC vers tous les téléphones connectés.

use std::convert::Infallible;
use std::net::{SocketAddr, UdpSocket};
use std::process::Stdio;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine as _;
use qrcode::render::svg;
use qrcode::QrCode;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::{Child, Command};
use tokio::sync::oneshot;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use uuid::Uuid;

use crate::agents::{ActiveRunSnapshot, DiscoveryAnswer, SunuArchiEngine};
use crate::diagrams::generate_ready_to_code_pack;
use crate::llm::{sanitize_audio_filename, transcribe_audio_bytes, ProviderKind, MAX_AUDIO_BYTES};
use crate::model::TeamMember;
use crate::workspace_fs::{browse_directories, create_workspace_folder};

const REMOTE_UI_HTML: &str = include_str!("remote_ui.html");
const REMOTE_COOKIE_NAME: &str = "sunuarchi_remote";

/// État public renvoyé à l'interface Desktop pour afficher le QR Code et piloter le mode Remote.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteStatus {
    /// Indique si le serveur Remote local est démarré.
    pub running: bool,
    /// Port TCP d'écoute local (ex. `8787`).
    pub port: u16,
    /// Adresse IPv4 locale détectée sur le réseau Wi-Fi / partage de connexion.
    pub lan_ip: String,
    /// URL directe sur le réseau local (`http://<lan_ip>:<port>/remote`).
    pub local_url: String,
    /// URL complète d'appairage encodée dans le QR Code (`...#pair=<token>`).
    pub pair_url: String,
    /// URL HTTPS publique si le tunnel `cloudflared` est actif.
    pub tunnel_url: Option<String>,
    /// Indique si le tunnel HTTPS 4G est actif.
    pub tunnel_active: bool,
    /// Indique si l'exécutable `cloudflared` est présent sur la machine.
    pub cloudflared_available: bool,
    /// QR Code vectoriel SVG prêt à afficher.
    pub qr_svg: String,
}

#[derive(Clone)]
struct RemoteServerState {
    engine: Arc<SunuArchiEngine>,
    token: Arc<RwLock<String>>,
}

struct RunningHandle {
    port: u16,
    lan_ip: String,
    token: Arc<RwLock<String>>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    tunnel_url: Option<String>,
    tunnel_child: Option<Child>,
}

/// Contrôleur thread-safe du serveur Remote embarqué + tunnel HTTPS optionnel.
pub struct RemoteController {
    engine: Arc<SunuArchiEngine>,
    inner: tokio::sync::Mutex<Option<RunningHandle>>,
}

impl RemoteController {
    /// Crée un contrôleur Remote lié au moteur `SunuArchiEngine` partagé.
    pub fn new(engine: Arc<SunuArchiEngine>) -> Self {
        Self {
            engine,
            inner: tokio::sync::Mutex::new(None),
        }
    }

    /// Retourne l'état courant du mode Remote (démarré ou arrêté).
    pub async fn status(&self) -> RemoteStatus {
        let guard = self.inner.lock().await;
        build_status_from_handle(guard.as_ref())
    }

    /// Démarre le serveur Remote sur `0.0.0.0:<port>` (ou retourne l'état actuel s'il tourne déjà).
    pub async fn start(&self, preferred_port: u16) -> Result<RemoteStatus, String> {
        let mut guard = self.inner.lock().await;
        if let Some(existing) = guard.as_ref() {
            return Ok(build_status_from_handle(Some(existing)));
        }

        let bind_addr = SocketAddr::from(([0, 0, 0, 0], preferred_port));
        let listener = match TcpListener::bind(bind_addr).await {
            Ok(l) => l,
            Err(_) => TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], 0)))
                .await
                .map_err(|e| format!("Impossible d'ouvrir le port Remote local : {e}"))?,
        };
        let port = listener
            .local_addr()
            .map_err(|e| format!("Lecture du port Remote impossible : {e}"))?
            .port();
        let lan_ip = detect_lan_ipv4().unwrap_or_else(|| "127.0.0.1".to_string());
        let token = Arc::new(RwLock::new(generate_pairing_token()));

        let state = RemoteServerState {
            engine: Arc::clone(&self.engine),
            token: Arc::clone(&token),
        };
        let router = build_remote_router(state);
        let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();

        tokio::spawn(async move {
            let server = axum::serve(listener, router).with_graceful_shutdown(async {
                let _ = shutdown_rx.await;
            });
            let _ = server.await;
        });

        let handle = RunningHandle {
            port,
            lan_ip,
            token,
            shutdown_tx: Some(shutdown_tx),
            tunnel_url: None,
            tunnel_child: None,
        };
        let status = build_status_from_handle(Some(&handle));
        *guard = Some(handle);
        Ok(status)
    }

    /// Arrête proprement le serveur Remote et le tunnel HTTPS éventuel.
    pub async fn stop(&self) -> RemoteStatus {
        let mut guard = self.inner.lock().await;
        if let Some(mut handle) = guard.take() {
            if let Some(mut child) = handle.tunnel_child.take() {
                let _ = child.kill().await;
            }
            if let Some(tx) = handle.shutdown_tx.take() {
                let _ = tx.send(());
            }
        }
        build_status_from_handle(None)
    }

    /// Renouvelle immédiatement le jeton 256 bits : révoque tous les téléphones déjà appairés.
    pub async fn revoke_and_rotate(&self) -> Result<RemoteStatus, String> {
        let guard = self.inner.lock().await;
        let Some(handle) = guard.as_ref() else {
            return Err("Le mode Remote n'est pas démarré.".to_string());
        };
        let new_token = generate_pairing_token();
        if let Ok(mut tok) = handle.token.write() {
            *tok = new_token;
        }
        Ok(build_status_from_handle(Some(handle)))
    }

    /// Ouvre un tunnel HTTPS chiffré 4G/5G :
    /// - Si un VPS SSH permanent est configuré (`SUNUARCHI_REMOTE_PUBLIC_URL` +
    ///   `SUNUARCHI_REMOTE_SSH_TARGET`), ouvre un reverse-tunnel SSH vers le VPS Caddy.
    /// - Sinon, bascule sur `cloudflared tunnel --url http://127.0.0.1:<port>`.
    pub async fn start_https_tunnel(&self) -> Result<RemoteStatus, String> {
        let mut guard = self.inner.lock().await;
        let Some(handle) = guard.as_mut() else {
            return Err("Activez d'abord le Mode Remote avant de lancer le tunnel HTTPS.".to_string());
        };
        if handle.tunnel_url.is_some() {
            return Ok(build_status_from_handle(Some(handle)));
        }

        if let Some(ssh_cfg) = load_vps_ssh_tunnel_config()? {
            let bind_spec = format!("127.0.0.1:{}:127.0.0.1:{}", ssh_cfg.vps_port, handle.port);
            let mut cmd = Command::new("ssh");
            cmd.args([
                "-N",
                "-T",
                "-o",
                "BatchMode=yes",
                "-o",
                "ExitOnForwardFailure=yes",
                "-o",
                "ServerAliveInterval=20",
                "-o",
                "ServerAliveCountMax=3",
                "-p",
                &ssh_cfg.ssh_port.to_string(),
                "-R",
                &bind_spec,
                &ssh_cfg.ssh_target,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
            #[cfg(windows)]
            {
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }

            let mut child = cmd.spawn().map_err(|e| {
                format!("Impossible de lancer le client SSH local : {e}")
            })?;

            tokio::time::sleep(Duration::from_millis(1200)).await;
            if let Ok(Some(exit_status)) = child.try_wait() {
                let mut err_detail = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    let _ = tokio::io::AsyncReadExt::read_to_string(&mut stderr, &mut err_detail).await;
                }
                let clean_err = err_detail.trim();
                return Err(if clean_err.is_empty() {
                    format!(
                        "Le tunnel SSH vers le VPS s'est fermé ({exit_status}). Vérifiez ssh-agent et votre connexion."
                    )
                } else {
                    format!("Tunnel SSH refusé : {clean_err}")
                });
            }

            if let Some(stderr) = child.stderr.take() {
                tokio::spawn(async move {
                    let mut lines = BufReader::new(stderr).lines();
                    while let Ok(Some(_)) = lines.next_line().await {}
                });
            }

            let base = ssh_cfg.public_url.trim_end_matches('/');
            handle.tunnel_url = Some(format!("{base}/remote"));
            handle.tunnel_child = Some(child);
            return Ok(build_status_from_handle(Some(handle)));
        }

        let target = format!("http://127.0.0.1:{}", handle.port);
        let mut cmd = Command::new("cloudflared");
        cmd.args(["tunnel", "--url", &target, "--no-autoupdate"])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().map_err(|_| {
            "cloudflared n'est pas installé sur cet ordinateur. Installez-le avec : winget install Cloudflare.cloudflared"
                .to_string()
        })?;

        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| "Lecture de la sortie cloudflared impossible.".to_string())?;
        let mut lines = BufReader::new(stderr).lines();

        let found_url = tokio::time::timeout(Duration::from_secs(20), async {
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(url) = extract_trycloudflare_url(&line) {
                    return Some(url);
                }
            }
            None
        })
        .await
        .ok()
        .flatten();

        let Some(public_base) = found_url else {
            let _ = child.kill().await;
            return Err(
                "Le tunnel HTTPS cloudflared n'a pas répondu sous 20 s. Vérifiez votre connexion Internet."
                    .to_string(),
            );
        };

        // Vide le reste de stderr en arrière-plan pour éviter un blocage du pipe
        tokio::spawn(async move {
            while let Ok(Some(_)) = lines.next_line().await {}
        });

        handle.tunnel_url = Some(format!("{public_base}/remote"));
        handle.tunnel_child = Some(child);
        Ok(build_status_from_handle(Some(handle)))
    }

    /// Ferme uniquement le tunnel HTTPS 4G tout en gardant le serveur Wi-Fi local actif.
    pub async fn stop_https_tunnel(&self) -> Result<RemoteStatus, String> {
        let mut guard = self.inner.lock().await;
        let Some(handle) = guard.as_mut() else {
            return Ok(build_status_from_handle(None));
        };
        if let Some(mut child) = handle.tunnel_child.take() {
            let _ = child.kill().await;
        }
        handle.tunnel_url = None;
        Ok(build_status_from_handle(Some(handle)))
    }
}

/// Construit le routeur HTTP Axum du mode Remote (SSE + REST authentifié + PWA mobile).
fn build_remote_router(state: RemoteServerState) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::temporary("/remote") }))
        .route("/remote", get(serve_remote_pwa))
        .route("/remote/manifest.json", get(serve_manifest))
        .route("/remote/icon.svg", get(serve_icon))
        .route("/remote/sw.js", get(serve_service_worker))
        .route("/remote/pair", post(pair_device))
        .route("/remote/events", get(remote_sse_events))
        .route("/api/remote/status", get(remote_api_status))
        .route("/api/remote/fs/browse", get(remote_fs_browse))
        .route("/api/remote/fs/mkdir", post(remote_fs_mkdir))
        .route("/api/remote/projects", post(remote_create_project))
        .route("/api/remote/sessions", get(remote_list_sessions))
        .route("/api/remote/sessions/{id}", get(remote_get_session))
        .route(
            "/api/remote/sessions/{id}/workspace",
            post(remote_set_workspace),
        )
        .route(
            "/api/remote/sessions/{id}/materialize",
            post(remote_materialize_workspace),
        )
        .route(
            "/api/remote/sessions/{id}/ready-to-code",
            get(remote_get_ready_to_code),
        )
        .route(
            "/api/remote/sessions/{id}/tech-architecture",
            post(remote_generate_tech_architecture),
        )
        .route("/api/remote/discover", post(remote_discover))
        .route("/api/remote/analyze", post(remote_trigger_analyze))
        .route("/api/remote/sessions/{id}/refine", post(remote_trigger_refine))
        .route("/api/remote/transcribe", post(remote_transcribe))
        .with_state(state)
}

async fn serve_remote_pwa() -> Response {
    let mut resp = Html(REMOTE_UI_HTML).into_response();
    let h = resp.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    resp
}

async fn serve_manifest() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            "application/manifest+json; charset=utf-8",
        )],
        r##"{"name":"SunuArchi Remote","short_name":"SunuArchi","start_url":"/remote","display":"standalone","background_color":"#141416","theme_color":"#141416","icons":[{"src":"/remote/icon.svg","sizes":"any","type":"image/svg+xml"}]}"##,
    )
}

async fn serve_icon() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" fill="none"><rect width="32" height="32" rx="7" fill="#141416"/><path d="M16 5L26 25H21L16 14.5L11 25H6L16 5Z" fill="#F4F4F6"/><circle cx="16" cy="23.5" r="2.6" fill="#7C86FF"/></svg>"##,
    )
}

async fn serve_service_worker() -> impl IntoResponse {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        r##"self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(
    self.clients.matchAll({ type: "window", includeUncontrolled: true }).then((clients) => {
      if (clients.length > 0 && "focus" in clients[0]) return clients[0].focus();
      if (self.clients.openWindow) return self.clients.openWindow("/remote");
    })
  );
});"##,
    )
}

#[derive(Deserialize)]
struct PairRequest {
    token: String,
}

async fn pair_device(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Json(body): Json<PairRequest>,
) -> Response {
    let expected = state
        .token
        .read()
        .map(|g| g.clone())
        .unwrap_or_default();
    if !constant_time_eq(body.token.trim().as_bytes(), expected.as_bytes()) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Jeton d'appairage invalide." })),
        )
            .into_response();
    }

    let is_https = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("https"));
    let cookie = if is_https {
        format!("{REMOTE_COOKIE_NAME}={expected}; HttpOnly; SameSite=Strict; Secure; Path=/")
    } else {
        format!("{REMOTE_COOKIE_NAME}={expected}; HttpOnly; SameSite=Strict; Path=/")
    };

    let mut resp = Json(serde_json::json!({ "ok": true })).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    resp
}

fn is_authenticated(state: &RemoteServerState, headers: &HeaderMap) -> bool {
    let expected = state
        .token
        .read()
        .map(|g| g.clone())
        .unwrap_or_default();
    if expected.is_empty() {
        return false;
    }

    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
    {
        if constant_time_eq(auth.trim().as_bytes(), expected.as_bytes()) {
            return true;
        }
    }

    if let Some(cookie_hdr) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
        for part in cookie_hdr.split(';') {
            if let Some((k, v)) = part.trim().split_once('=') {
                if k == REMOTE_COOKIE_NAME
                    && constant_time_eq(v.trim().as_bytes(), expected.as_bytes())
                {
                    return true;
                }
            }
        }
    }

    false
}

fn unauthorized_response() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({ "error": "Appareil non appairé. Scannez le QR Code sur votre PC." })),
    )
        .into_response()
}

async fn remote_sse_events(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }

    let snapshot = state.engine.active_run_snapshot();
    let rx = state.engine.subscribe_stream();
    let initial = tokio_stream::once(Ok::<Event, Infallible>(
        Event::default()
            .event("snapshot")
            .data(serde_json::to_string(&snapshot).unwrap_or_else(|_| "null".to_string())),
    ));
    let updates = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(ev) => serde_json::to_string(&ev)
            .ok()
            .map(|json| Ok(Event::default().event("stream").data(json))),
        Err(_) => None,
    });

    Sse::new(initial.chain(updates))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("ping"))
        .into_response()
}

#[derive(Serialize)]
struct RemoteApiStatus {
    ok: bool,
    active_run: Option<ActiveRunSnapshot>,
    providers_configured: usize,
}

async fn remote_api_status(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    let providers_configured = state
        .engine
        .available_providers()
        .into_iter()
        .filter(|p| p.configured)
        .count();
    Json(RemoteApiStatus {
        ok: true,
        active_run: state.engine.active_run_snapshot(),
        providers_configured,
    })
    .into_response()
}

#[derive(Deserialize)]
struct RemoteBrowseQuery {
    path: Option<String>,
}

async fn remote_fs_browse(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Query(query): Query<RemoteBrowseQuery>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match browse_directories(query.path.as_deref()) {
        Ok(res) => Json(res).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RemoteMkdirPayload {
    parent_dir: String,
    folder_name: String,
}

async fn remote_fs_mkdir(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Json(payload): Json<RemoteMkdirPayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match create_workspace_folder(&payload.parent_dir, &payload.folder_name) {
        Ok(path) => Json(serde_json::json!({ "path": path })).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RemoteCreateProjectPayload {
    name: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    domain: String,
    #[serde(default)]
    workspace_dir: Option<String>,
}

async fn remote_create_project(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Json(payload): Json<RemoteCreateProjectPayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match state.engine.create_project_container(
        &payload.name,
        &payload.summary,
        &payload.domain,
        payload.workspace_dir.as_deref(),
    ) {
        Ok(project) => (StatusCode::CREATED, Json(project)).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RemoteWorkspacePayload {
    #[serde(default)]
    workspace_dir: Option<String>,
}

async fn remote_set_workspace(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<RemoteWorkspacePayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match state
        .engine
        .set_project_workspace(&id, payload.workspace_dir.as_deref())
    {
        Ok(project) => Json(project).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RemoteMaterializePayload {
    #[serde(default)]
    target_dir: Option<String>,
}

async fn remote_materialize_workspace(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<RemoteMaterializePayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match state
        .engine
        .materialize_project_to_workspace(&id, payload.target_dir.as_deref())
    {
        Ok(res) => Json(res).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn remote_list_sessions(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match state.engine.list_projects() {
        Ok(projects) => Json(projects).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn remote_get_session(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match state.engine.load_project_bundle(&id) {
        Ok(bundle) => Json(bundle).into_response(),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RemoteDiscoverPayload {
    need: String,
    #[serde(default)]
    previous_answers: Vec<DiscoveryAnswer>,
    #[serde(default)]
    preferred_provider: Option<ProviderKind>,
}

async fn remote_discover(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Json(payload): Json<RemoteDiscoverPayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    let trimmed = payload.need.trim();
    if trimmed.len() < 8 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Décrivez le besoin en au moins 8 caractères." })),
        )
            .into_response();
    }
    match state
        .engine
        .discover_requirements(trimmed, &payload.previous_answers, payload.preferred_provider)
        .await
    {
        Ok(round) => Json(round).into_response(),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn remote_get_ready_to_code(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match state.engine.load_project_bundle(&id) {
        Ok(bundle) => Json(generate_ready_to_code_pack(&bundle)).into_response(),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RemoteTechArchPayload {
    #[serde(default)]
    stack_preference: Option<String>,
    #[serde(default)]
    preferred_provider: Option<ProviderKind>,
}

async fn remote_generate_tech_architecture(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<RemoteTechArchPayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    match state
        .engine
        .generate_tech_architecture(
            &id,
            payload.stack_preference.as_deref(),
            payload.preferred_provider,
        )
        .await
    {
        Ok(bundle) => Json(bundle).into_response(),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RemoteAnalyzePayload {
    need: String,
    #[serde(default)]
    preferred_provider: Option<ProviderKind>,
    #[serde(default)]
    team_members: Vec<TeamMember>,
}

async fn remote_trigger_analyze(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Json(payload): Json<RemoteAnalyzePayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    let trimmed = payload.need.trim().to_string();
    if trimmed.len() < 8 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Décrivez le besoin en au moins 8 caractères." })),
        )
            .into_response();
    }
    if state.engine.active_run_snapshot().is_some() {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "Une analyse est déjà en cours sur votre PC." })),
        )
            .into_response();
    }

    let engine = Arc::clone(&state.engine);
    let preferred = payload.preferred_provider;
    let team = payload.team_members;
    tokio::spawn(async move {
        let _ = engine
            .run_analysis_with_team(&trimmed, preferred, "remote", &team)
            .await;
    });

    (
        StatusCode::ACCEPTED,
        Json(serde_json::json!({ "accepted": true })),
    )
        .into_response()
}

#[derive(Deserialize)]
struct RemoteRefinePayload {
    instruction: String,
    #[serde(default)]
    preferred_provider: Option<ProviderKind>,
}

async fn remote_trigger_refine(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<RemoteRefinePayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    let trimmed = payload.instruction.trim().to_string();
    if trimmed.len() < 4 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Décrivez la modification en au moins 4 caractères." })),
        )
            .into_response();
    }
    if state.engine.active_run_snapshot().is_some() {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "Une analyse est déjà en cours sur votre PC." })),
        )
            .into_response();
    }

    let engine = Arc::clone(&state.engine);
    let preferred = payload.preferred_provider;
    tokio::spawn(async move {
        let _ = engine
            .refine_project_from_source(&id, &trimmed, preferred, "remote")
            .await;
    });

    (
        StatusCode::ACCEPTED,
        Json(serde_json::json!({ "accepted": true })),
    )
        .into_response()
}

#[derive(Deserialize)]
struct RemoteTranscribePayload {
    audio_base64: String,
    filename: Option<String>,
}

async fn remote_transcribe(
    State(state): State<RemoteServerState>,
    headers: HeaderMap,
    Json(payload): Json<RemoteTranscribePayload>,
) -> Response {
    if !is_authenticated(&state, &headers) {
        return unauthorized_response();
    }
    let raw = payload.audio_base64.trim();
    let stripped = raw
        .split_once(",")
        .map_or(raw, |(_, after)| after)
        .trim();
    let max_b64 = (MAX_AUDIO_BYTES * 4) / 3 + 64;
    if stripped.is_empty() || stripped.len() > max_b64 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Audio vide ou trop volumineux." })),
        )
            .into_response();
    }
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(stripped) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Flux audio base64 invalide." })),
        )
            .into_response();
    };
    let clean_name = sanitize_audio_filename(payload.filename.as_deref().unwrap_or("voice.webm"));
    match transcribe_audio_bytes(bytes, &clean_name).await {
        Ok(text) => Json(serde_json::json!({ "text": text })).into_response(),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

fn generate_pairing_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

/// Comparaison en temps constant pour prévenir toute fuite temporelle sur le jeton Remote.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Détecte l'IPv4 LAN principale du PC sans envoyer de paquet sur Internet.
pub fn detect_lan_ipv4() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let addr = socket.local_addr().ok()?;
    let ip = addr.ip();
    if ip.is_ipv4() && !ip.is_loopback() {
        Some(ip.to_string())
    } else {
        None
    }
}

/// Génère un QR Code SVG vectoriel propre pour une URL d'appairage.
pub fn render_qr_svg(content: &str) -> String {
    let Ok(code) = QrCode::new(content.as_bytes()) else {
        return String::new();
    };
    code.render::<svg::Color>()
        .min_dimensions(200, 200)
        .dark_color(svg::Color("#111214"))
        .light_color(svg::Color("#ffffff"))
        .quiet_zone(true)
        .build()
}

/// Extrait et valide strictement une URL `https://<slug>.trycloudflare.com` depuis la sortie stderr.
pub fn extract_trycloudflare_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let candidate = line[start..]
        .split_whitespace()
        .next()?
        .trim_end_matches(['|', ',', '.', ')', '"']);
    let host = candidate.strip_prefix("https://")?;
    if host.ends_with(".trycloudflare.com")
        && !host.contains('/')
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.'))
    {
        Some(format!("https://{host}"))
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VpsSshTunnelConfig {
    public_url: String,
    ssh_target: String,
    ssh_port: u16,
    vps_port: u16,
}

fn validate_vps_ssh_config(
    public_url: &str,
    ssh_target: &str,
    ssh_port: u16,
    vps_port: u16,
) -> Result<VpsSshTunnelConfig, String> {
    let url = public_url.trim().trim_end_matches('/');
    if !url.starts_with("https://")
        || url.len() < 12
        || url.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | ';' | '`'))
    {
        return Err("SUNUARCHI_REMOTE_PUBLIC_URL doit être une URL HTTPS valide.".to_string());
    }
    let target = ssh_target.trim();
    if target.is_empty()
        || target.starts_with('-')
        || !target
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '-' | '_'))
    {
        return Err("SUNUARCHI_REMOTE_SSH_TARGET contient des caractères non autorisés.".to_string());
    }
    if ssh_port == 0 || vps_port == 0 {
        return Err("Les ports SSH et VPS Remote doivent être supérieurs à 0.".to_string());
    }
    Ok(VpsSshTunnelConfig {
        public_url: url.to_string(),
        ssh_target: target.to_string(),
        ssh_port,
        vps_port,
    })
}

fn load_vps_ssh_tunnel_config() -> Result<Option<VpsSshTunnelConfig>, String> {
    let public_url = std::env::var("SUNUARCHI_REMOTE_PUBLIC_URL").unwrap_or_default();
    let ssh_target = std::env::var("SUNUARCHI_REMOTE_SSH_TARGET").unwrap_or_default();
    if public_url.trim().is_empty() || ssh_target.trim().is_empty() {
        return Ok(None);
    }
    let ssh_port = std::env::var("SUNUARCHI_REMOTE_SSH_PORT")
        .ok()
        .and_then(|v| v.trim().parse::<u16>().ok())
        .unwrap_or(22);
    let vps_port = std::env::var("SUNUARCHI_REMOTE_VPS_PORT")
        .ok()
        .and_then(|v| v.trim().parse::<u16>().ok())
        .unwrap_or(8787);
    validate_vps_ssh_config(&public_url, &ssh_target, ssh_port, vps_port).map(Some)
}

fn is_vps_ssh_configured() -> bool {
    load_vps_ssh_tunnel_config().ok().flatten().is_some()
}

fn is_cloudflared_installed() -> bool {
    let mut cmd = std::process::Command::new("cloudflared");
    cmd.arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.status().is_ok_and(|s| s.success())
}

fn build_status_from_handle(handle: Option<&RunningHandle>) -> RemoteStatus {
    let cloudflared_available = is_vps_ssh_configured() || is_cloudflared_installed();
    let Some(h) = handle else {
        return RemoteStatus {
            running: false,
            port: 8787,
            lan_ip: detect_lan_ipv4().unwrap_or_else(|| "127.0.0.1".to_string()),
            local_url: String::new(),
            pair_url: String::new(),
            tunnel_url: None,
            tunnel_active: false,
            cloudflared_available,
            qr_svg: String::new(),
        };
    };

    let token = h.token.read().map(|g| g.clone()).unwrap_or_default();
    let local_url = format!("http://{}:{}/remote", h.lan_ip, h.port);
    let base_url = h.tunnel_url.as_deref().unwrap_or(&local_url);
    let pair_url = format!("{base_url}#pair={token}");
    let qr_svg = render_qr_svg(&pair_url);

    RemoteStatus {
        running: true,
        port: h.port,
        lan_ip: h.lan_ip.clone(),
        local_url,
        pair_url,
        tunnel_url: h.tunnel_url.clone(),
        tunnel_active: h.tunnel_url.is_some(),
        cloudflared_available,
        qr_svg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_svg_qr_code() {
        let svg = render_qr_svg("http://192.168.1.20:8787/remote#pair=abc123");
        assert!(svg.starts_with("<?xml") || svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[test]
    fn extracts_only_valid_trycloudflare_https_urls() {
        let log_line = "2026-12-25 INF |  https://sunu-fast-demo.trycloudflare.com  |";
        assert_eq!(
            extract_trycloudflare_url(log_line).as_deref(),
            Some("https://sunu-fast-demo.trycloudflare.com")
        );
        assert!(extract_trycloudflare_url("https://evil.example/trycloudflare.com").is_none());
        assert!(extract_trycloudflare_url("http://insecure.trycloudflare.com").is_none());
    }

    #[test]
    fn validates_vps_ssh_tunnel_config_and_rejects_injection() {
        let ok = validate_vps_ssh_config(
            "https://sunuarchi.213-32-91-148.sslip.io/",
            "ubuntu@213.32.91.148",
            49152,
            8787,
        )
        .expect("valid vps config");
        assert_eq!(ok.public_url, "https://sunuarchi.213-32-91-148.sslip.io");
        assert_eq!(ok.ssh_port, 49152);
        assert!(validate_vps_ssh_config("http://insecure.example", "ubuntu@1.2.3.4", 22, 8787).is_err());
        assert!(validate_vps_ssh_config("https://ok.example", "-oProxyCommand=evil", 22, 8787).is_err());
        assert!(validate_vps_ssh_config("https://ok.example", "ubuntu@1.2.3.4;rm", 22, 8787).is_err());
    }

    #[test]
    fn constant_time_eq_checks_exact_equality() {
        assert!(constant_time_eq(b"secret123", b"secret123"));
        assert!(!constant_time_eq(b"secret123", b"secret124"));
        assert!(!constant_time_eq(b"short", b"longer"));
    }

    #[tokio::test]
    async fn remote_controller_starts_rotates_and_stops_cleanly() {
        use crate::llm::MultiLlmRouter;
        use crate::prompt_loader::PromptLoader;
        use crate::storage::LocalStore;

        let store = LocalStore::open_in_memory().expect("sqlite");
        let engine = Arc::new(SunuArchiEngine::new(
            Arc::new(MultiLlmRouter::from_env()),
            PromptLoader::new("."),
            store,
        ));
        let ctrl = RemoteController::new(engine);

        let started = ctrl.start(0).await.expect("start remote");
        assert!(started.running);
        assert!(started.port > 0);
        assert!(started.pair_url.contains("#pair="));
        assert!(started.qr_svg.contains("<svg"));

        // Vérifie que /api/remote/sessions refuse un accès non appairé (401)
        let client = reqwest::Client::new();
        let unauth = client
            .get(format!("http://127.0.0.1:{}/api/remote/sessions", started.port))
            .send()
            .await
            .expect("http get");
        assert_eq!(unauth.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Vérifie l'appairage avec le jeton + rotation révoquant l'ancien jeton
        let token = started
            .pair_url
            .split_once("#pair=")
            .expect("pair token")
            .1
            .to_string();
        let auth_ok = client
            .get(format!("http://127.0.0.1:{}/api/remote/sessions", started.port))
            .bearer_auth(&token)
            .send()
            .await
            .expect("authed get");
        assert_eq!(auth_ok.status(), reqwest::StatusCode::OK);

        // Vérifie que les nouvelles routes v2 refusent aussi les appels non authentifiés (401)
        let unauth_discover = client
            .post(format!("http://127.0.0.1:{}/api/remote/discover", started.port))
            .json(&serde_json::json!({ "need": "Application de gestion scolaire" }))
            .send()
            .await
            .expect("unauth discover");
        assert_eq!(unauth_discover.status(), reqwest::StatusCode::UNAUTHORIZED);

        let unauth_rtc = client
            .get(format!(
                "http://127.0.0.1:{}/api/remote/sessions/missing/ready-to-code",
                started.port
            ))
            .send()
            .await
            .expect("unauth rtc");
        assert_eq!(unauth_rtc.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Vérifie la validation de longueur sur /api/remote/discover authentifié
        let short_discover = client
            .post(format!("http://127.0.0.1:{}/api/remote/discover", started.port))
            .bearer_auth(&token)
            .json(&serde_json::json!({ "need": "court" }))
            .send()
            .await
            .expect("short discover");
        assert_eq!(short_discover.status(), reqwest::StatusCode::BAD_REQUEST);

        // Vérifie le Service Worker PWA et la protection auth sur /api/remote/fs/browse
        let sw_resp = client
            .get(format!("http://127.0.0.1:{}/remote/sw.js", started.port))
            .send()
            .await
            .expect("sw.js");
        assert_eq!(sw_resp.status(), reqwest::StatusCode::OK);

        let unauth_fs = client
            .get(format!("http://127.0.0.1:{}/api/remote/fs/browse", started.port))
            .send()
            .await
            .expect("unauth fs");
        assert_eq!(unauth_fs.status(), reqwest::StatusCode::UNAUTHORIZED);

        let auth_fs = client
            .get(format!("http://127.0.0.1:{}/api/remote/fs/browse", started.port))
            .bearer_auth(&token)
            .send()
            .await
            .expect("auth fs");
        assert_eq!(auth_fs.status(), reqwest::StatusCode::OK);

        let rotated = ctrl.revoke_and_rotate().await.expect("rotate");
        assert_ne!(rotated.pair_url, started.pair_url);
        let revoked = client
            .get(format!("http://127.0.0.1:{}/api/remote/sessions", started.port))
            .bearer_auth(&token)
            .send()
            .await
            .expect("revoked get");
        assert_eq!(revoked.status(), reqwest::StatusCode::UNAUTHORIZED);

        let stopped = ctrl.stop().await;
        assert!(!stopped.running);
    }
}

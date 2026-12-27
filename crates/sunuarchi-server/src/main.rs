//! `sunuarchi-server` — API locale HTTP/JSON (Axum, port 8000 par défaut)
//! permettant à l'Extension VS Code et aux outils externes de consommer `sunuarchi-core`.

use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::cors::{AllowOrigin, CorsLayer};

use sunuarchi_core::{
    browse_directories, check_ollama_status, connectors_status, create_workspace_folder,
    execute_sync, generate_native_pdf_file, generate_ready_to_code_pack, test_provider_connection,
    transcribe_audio_bytes, write_ready_to_code_pack, AnalysisBundle, BrowseDirectoryResult,
    CoreError, DiscoveryAnswer, DiscoveryRound, LocalStore, MaterializeWorkspaceResult,
    MultiLlmRouter, NativePdfResult, OllamaStatus, PromptLoader, ProviderKind, ProviderTestResult,
    ReadyToCodePack, RemoteController, RemoteStatus, SunuArchiEngine, SyncRequest, TeamMember,
    MAX_AUDIO_BYTES,
};

/// Limite de corps HTTP pour `/transcribe` afin d'accepter 15 Mio encodés en Base64 (~20 Mio + JSON).
const MAX_TRANSCRIBE_BODY_BYTES: usize = 22 * 1024 * 1024;

/// Origines locales autorisées par défaut pour l'application Desktop Tauri et le serveur Vite local.
const DEFAULT_CORS_ORIGINS: [&str; 4] = [
    "http://localhost:1420",
    "http://127.0.0.1:1420",
    "tauri://localhost",
    "http://tauri.localhost",
];

struct AppState {
    engine: Arc<SunuArchiEngine>,
    remote: RemoteController,
    export_dir: PathBuf,
}

#[derive(Debug, Deserialize)]
struct DiscoverPayload {
    need: String,
    #[serde(default)]
    previous_answers: Vec<DiscoveryAnswer>,
    preferred_provider: Option<ProviderKind>,
}

#[derive(Debug, Deserialize)]
struct AnalyzePayload {
    need: String,
    preferred_provider: Option<ProviderKind>,
    #[serde(default)]
    team_members: Vec<TeamMember>,
}

#[derive(Debug, Deserialize)]
struct TechArchPayload {
    #[serde(default)]
    stack_preference: Option<String>,
    preferred_provider: Option<ProviderKind>,
}

#[derive(Debug, Deserialize)]
struct AssignTeamPayload {
    team_members: Vec<TeamMember>,
    #[serde(default)]
    manual_overrides: HashMap<String, String>,
    #[serde(default = "default_true_flag")]
    auto_assign: bool,
}

fn default_true_flag() -> bool {
    true
}

#[derive(Debug, Deserialize)]
struct RefinePayload {
    instruction: String,
    preferred_provider: Option<ProviderKind>,
}

#[derive(Debug, Deserialize)]
struct RenamePayload {
    name: String,
}

#[derive(Debug, Deserialize)]
struct BrowseQuery {
    path: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MkdirPayload {
    parent_dir: String,
    folder_name: String,
}

#[derive(Debug, Deserialize)]
struct CreateProjectPayload {
    name: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    domain: String,
    #[serde(default)]
    workspace_dir: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SetWorkspacePayload {
    #[serde(default)]
    workspace_dir: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MaterializePayload {
    #[serde(default)]
    target_dir: Option<String>,
}

#[derive(Debug, Deserialize)]
struct NativePdfPayload {
    html: String,
    filename: String,
    #[serde(default)]
    workspace_dir: Option<String>,
    #[serde(default = "default_true_flag")]
    open_after: bool,
}

#[derive(Debug, Deserialize)]
struct ProviderTestPayload {
    kind: ProviderKind,
}

#[derive(Debug, Deserialize)]
struct SyncPayload {
    bundle: AnalysisBundle,
    request: SyncRequest,
}

#[derive(Debug, Deserialize)]
struct TranscribePayload {
    audio_base64: String,
    filename: String,
}

#[derive(Debug, Serialize)]
struct ApiError {
    error: String,
}

#[tokio::main]
async fn main() {
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let db_path =
        std::env::var("SUNUARCHI_DB_PATH").unwrap_or_else(|_| "./sunuarchi.db".to_string());
    let port: u16 = std::env::var("SUNUARCHI_SERVER_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8000);

    let store = LocalStore::open(&db_path).expect("ouverture SQLite locale");
    let router = Arc::new(MultiLlmRouter::from_env());
    let engine = Arc::new(SunuArchiEngine::new(
        router,
        PromptLoader::new(&root),
        store,
    ));
    let remote = RemoteController::new(Arc::clone(&engine));
    let state = Arc::new(AppState {
        engine,
        remote,
        export_dir: root.join("exports"),
    });

    let app = build_router(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("SunuArchi API locale démarrée sur http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind port local");
    axum::serve(listener, app).await.expect("serve axum");
}

fn build_cors_layer() -> CorsLayer {
    let mut allowed: Vec<HeaderValue> = DEFAULT_CORS_ORIGINS
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();

    if let Ok(extra) = std::env::var("SUNUARCHI_CORS_ORIGINS") {
        for raw in extra.split(',') {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                if let Ok(val) = HeaderValue::from_str(trimmed) {
                    if !allowed.contains(&val) {
                        allowed.push(val);
                    }
                }
            }
        }
    }

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
}

fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/providers", get(list_providers))
        .route("/providers/test", post(test_provider))
        .route("/ollama/status", get(ollama_status))
        .route("/connectors/status", get(get_connectors_status))
        .route("/fs/browse", get(fs_browse))
        .route("/fs/mkdir", post(fs_mkdir))
        .route("/pdf/generate", post(pdf_generate))
        .route("/projects", get(list_projects).post(create_project_route))
        .route(
            "/projects/{id}",
            patch(rename_project).delete(delete_project),
        )
        .route("/projects/{id}/workspace", patch(set_project_workspace_route))
        .route(
            "/projects/{id}/conversations",
            get(list_project_conversations_route),
        )
        .route(
            "/projects/{id}/materialize",
            post(materialize_project_route),
        )
        .route("/projects/{id}/bundle", get(get_project_bundle))
        .route("/projects/{id}/refine", post(refine_project))
        .route("/projects/{id}/assign-team", post(assign_team_project))
        .route(
            "/projects/{id}/tech-architecture",
            post(generate_tech_architecture_route),
        )
        .route("/projects/{id}/ready-to-code", get(get_ready_to_code_pack))
        .route(
            "/projects/{id}/ready-to-code/export",
            post(export_ready_to_code_project),
        )
        .route("/discover", post(discover))
        .route("/analyze", post(analyze))
        .route("/events", get(stream_events))
        .route("/remote/status", get(remote_status))
        .route("/remote/start", post(remote_start))
        .route("/remote/stop", post(remote_stop))
        .route("/remote/revoke", post(remote_revoke))
        .route("/remote/tunnel/start", post(remote_tunnel_start))
        .route("/remote/tunnel/stop", post(remote_tunnel_stop))
        .route("/sync", post(sync_external))
        .route(
            "/transcribe",
            post(transcribe).layer(DefaultBodyLimit::max(MAX_TRANSCRIBE_BODY_BYTES)),
        )
        .layer(build_cors_layer())
        .with_state(state)
}

fn map_core_error(err: CoreError) -> (StatusCode, Json<ApiError>) {
    match err {
        CoreError::NotFound(msg) => (StatusCode::NOT_FOUND, Json(ApiError { error: msg })),
        CoreError::InvalidInput(msg) | CoreError::OutOfScope(msg) => {
            (StatusCode::BAD_REQUEST, Json(ApiError { error: msg }))
        }
        CoreError::Config(msg) | CoreError::AllProvidersFailed(msg) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiError { error: msg }),
        ),
        CoreError::LlmProvider { provider, .. } => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiError {
                error: format!("Fournisseur IA ({provider}) temporairement indisponible."),
            }),
        ),
        CoreError::Http(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiError {
                error: "Service externe temporairement inaccessible.".to_string(),
            }),
        ),
        CoreError::Database(_)
        | CoreError::Io(_)
        | CoreError::Json(_)
        | CoreError::SqlValidationFailed { .. }
        | CoreError::Connector { .. } => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError {
                error: "Erreur interne du serveur local SunuArchi.".to_string(),
            }),
        ),
    }
}

async fn health(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "sunuarchi-server",
        "providers": state.engine.available_providers(),
        "connectors": connectors_status(),
    }))
}

async fn list_providers(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({ "providers": state.engine.available_providers() }))
}

async fn test_provider(Json(payload): Json<ProviderTestPayload>) -> Json<ProviderTestResult> {
    Json(test_provider_connection(payload.kind).await)
}

async fn ollama_status() -> Json<OllamaStatus> {
    Json(check_ollama_status().await)
}

async fn get_connectors_status() -> Json<Value> {
    Json(json!({ "connectors": connectors_status() }))
}

async fn list_projects(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let projects = state.engine.list_projects().map_err(map_core_error)?;
    Ok(Json(json!({ "projects": projects })))
}

async fn fs_browse(
    Query(query): Query<BrowseQuery>,
) -> Result<Json<BrowseDirectoryResult>, (StatusCode, Json<ApiError>)> {
    let res = browse_directories(query.path.as_deref()).map_err(map_core_error)?;
    Ok(Json(res))
}

async fn fs_mkdir(
    Json(payload): Json<MkdirPayload>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let created = create_workspace_folder(&payload.parent_dir, &payload.folder_name)
        .map_err(map_core_error)?;
    Ok(Json(json!({ "path": created })))
}

async fn create_project_route(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateProjectPayload>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let project = state
        .engine
        .create_project_container(
            &payload.name,
            &payload.summary,
            &payload.domain,
            payload.workspace_dir.as_deref(),
        )
        .map_err(map_core_error)?;
    Ok(Json(json!({ "project": project })))
}

async fn set_project_workspace_route(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<SetWorkspacePayload>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let project = state
        .engine
        .set_project_workspace(&id, payload.workspace_dir.as_deref())
        .map_err(map_core_error)?;
    Ok(Json(json!({ "project": project })))
}

async fn list_project_conversations_route(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let conversations = state
        .engine
        .list_project_conversations(&id)
        .map_err(map_core_error)?;
    Ok(Json(json!({ "conversations": conversations })))
}

async fn materialize_project_route(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<MaterializePayload>,
) -> Result<Json<MaterializeWorkspaceResult>, (StatusCode, Json<ApiError>)> {
    let res = state
        .engine
        .materialize_project_to_workspace(&id, payload.target_dir.as_deref())
        .map_err(map_core_error)?;
    Ok(Json(res))
}

async fn pdf_generate(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<NativePdfPayload>,
) -> Result<Json<NativePdfResult>, (StatusCode, Json<ApiError>)> {
    let out_dir = match payload
        .workspace_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(ws) => PathBuf::from(ws).join("docs"),
        None => state.export_dir.join("pdf"),
    };
    let res = tokio::task::spawn_blocking(move || {
        generate_native_pdf_file(&payload.html, &payload.filename, &out_dir, payload.open_after)
    })
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError {
                error: "Erreur interne lors de la génération PDF.".to_string(),
            }),
        )
    })?
    .map_err(map_core_error)?;
    Ok(Json(res))
}

async fn rename_project(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<RenamePayload>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let project = state
        .engine
        .rename_project(&id, &payload.name)
        .map_err(map_core_error)?;
    Ok(Json(json!({ "project": project })))
}

async fn delete_project(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    state.engine.delete_project(&id).map_err(map_core_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_project_bundle(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<AnalysisBundle>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .load_project_bundle(&id)
        .map_err(map_core_error)?;
    Ok(Json(bundle))
}

async fn refine_project(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<RefinePayload>,
) -> Result<Json<AnalysisBundle>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .refine_project(&id, &payload.instruction, payload.preferred_provider)
        .await
        .map_err(map_core_error)?;
    Ok(Json(bundle))
}

async fn discover(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<DiscoverPayload>,
) -> Result<Json<DiscoveryRound>, (StatusCode, Json<ApiError>)> {
    let round = state
        .engine
        .discover_requirements(
            &payload.need,
            &payload.previous_answers,
            payload.preferred_provider,
        )
        .await
        .map_err(map_core_error)?;
    Ok(Json(round))
}

async fn assign_team_project(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<AssignTeamPayload>,
) -> Result<Json<AnalysisBundle>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .assign_team_to_project(
            &id,
            payload.team_members,
            &payload.manual_overrides,
            payload.auto_assign,
        )
        .map_err(map_core_error)?;
    Ok(Json(bundle))
}

async fn generate_tech_architecture_route(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<TechArchPayload>,
) -> Result<Json<AnalysisBundle>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .generate_tech_architecture(
            &id,
            payload.stack_preference.as_deref(),
            payload.preferred_provider,
        )
        .await
        .map_err(map_core_error)?;
    Ok(Json(bundle))
}

async fn get_ready_to_code_pack(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ReadyToCodePack>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .load_project_bundle(&id)
        .map_err(map_core_error)?;
    Ok(Json(generate_ready_to_code_pack(&bundle)))
}

async fn export_ready_to_code_project(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .load_project_bundle(&id)
        .map_err(map_core_error)?;
    let pack = generate_ready_to_code_pack(&bundle);
    let (dir, files) =
        write_ready_to_code_pack(&pack, &state.export_dir).map_err(map_core_error)?;
    Ok(Json(json!({
        "output_dir": dir.to_string_lossy(),
        "files": files
    })))
}

async fn analyze(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<AnalyzePayload>,
) -> Result<Json<AnalysisBundle>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .run_analysis_with_team(
            &payload.need,
            payload.preferred_provider,
            "api",
            &payload.team_members,
        )
        .await
        .map_err(map_core_error)?;
    Ok(Json(bundle))
}

async fn sync_external(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SyncPayload>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let outcomes = execute_sync(&payload.bundle, &payload.request, &state.export_dir)
        .await
        .map_err(map_core_error)?;
    Ok(Json(json!({ "outcomes": outcomes })))
}

async fn transcribe(
    Json(payload): Json<TranscribePayload>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let cleaned = payload
        .audio_base64
        .split(',')
        .next_back()
        .unwrap_or(&payload.audio_base64)
        .trim();

    if cleaned.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "Le champ audio_base64 ne peut pas être vide.".to_string(),
            }),
        ));
    }

    // Contrôle rapide avant décodage pour éviter une allocation excessive en mémoire.
    let estimated_decoded = (cleaned.len() / 4).saturating_mul(3);
    if estimated_decoded > MAX_AUDIO_BYTES + 3 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(ApiError {
                error: "Fichier audio trop volumineux (limite maximale : 15 Mio).".to_string(),
            }),
        ));
    }

    let bytes = STANDARD.decode(cleaned).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: format!("Décodage audio Base64 invalide : {e}"),
            }),
        )
    })?;

    if bytes.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "Le flux audio décodé est vide.".to_string(),
            }),
        ));
    }

    if bytes.len() > MAX_AUDIO_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(ApiError {
                error: "Fichier audio trop volumineux (limite maximale : 15 Mio).".to_string(),
            }),
        ));
    }

    let filename = if payload.filename.trim().is_empty() {
        "audio.webm"
    } else {
        payload.filename.trim()
    };

    let text = transcribe_audio_bytes(bytes, filename)
        .await
        .map_err(map_core_error)?;

    Ok(Json(json!({ "text": text })))
}

async fn stream_events(
    State(state): State<Arc<AppState>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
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
}

async fn remote_status(State(state): State<Arc<AppState>>) -> Json<RemoteStatus> {
    Json(state.remote.status().await)
}

async fn remote_start(
    State(state): State<Arc<AppState>>,
) -> Result<Json<RemoteStatus>, (StatusCode, Json<ApiError>)> {
    state
        .remote
        .start(8787)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError { error: e })))
}

async fn remote_stop(State(state): State<Arc<AppState>>) -> Json<RemoteStatus> {
    Json(state.remote.stop().await)
}

async fn remote_revoke(
    State(state): State<Arc<AppState>>,
) -> Result<Json<RemoteStatus>, (StatusCode, Json<ApiError>)> {
    state
        .remote
        .revoke_and_rotate()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(ApiError { error: e })))
}

async fn remote_tunnel_start(
    State(state): State<Arc<AppState>>,
) -> Result<Json<RemoteStatus>, (StatusCode, Json<ApiError>)> {
    state
        .remote
        .start_https_tunnel()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, Json(ApiError { error: e })))
}

async fn remote_tunnel_stop(
    State(state): State<Arc<AppState>>,
) -> Result<Json<RemoteStatus>, (StatusCode, Json<ApiError>)> {
    state
        .remote
        .stop_https_tunnel()
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError { error: e })))
}

#[cfg(test)]
mod tests {
    use axum::body::{to_bytes, Body};
    use axum::http::{header, Method, Request, StatusCode};
    use tower::ServiceExt;

    use super::*;

    fn test_app() -> Router {
        let store = LocalStore::open_in_memory().expect("in-memory sqlite");
        let router = Arc::new(MultiLlmRouter::from_env());
        let engine = Arc::new(SunuArchiEngine::new(
            router,
            PromptLoader::new("."),
            store,
        ));
        let remote = RemoteController::new(Arc::clone(&engine));
        let state = Arc::new(AppState {
            engine,
            remote,
            export_dir: PathBuf::from("./exports"),
        });
        build_router(state)
    }

    #[tokio::test]
    async fn health_returns_ok_with_providers_and_connectors() {
        let app = test_app();
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(body["status"], "ok");
        assert_eq!(body["service"], "sunuarchi-server");
        assert!(body["providers"].is_array());
        assert_eq!(body["connectors"].as_array().expect("connectors").len(), 5);
    }

    #[tokio::test]
    async fn cors_allows_local_origins_and_blocks_arbitrary_external_origins() {
        let app = test_app();

        let allowed_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .header(header::ORIGIN, "http://localhost:1420")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(
            allowed_resp
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .and_then(|v| v.to_str().ok()),
            Some("http://localhost:1420")
        );

        let blocked_resp = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .header(header::ORIGIN, "https://evil.example.com")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert!(blocked_resp
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none());
    }

    #[tokio::test]
    async fn connectors_status_endpoint_returns_five_connectors() {
        let app = test_app();
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/connectors/status")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        let connectors = body["connectors"].as_array().expect("connectors array");
        assert_eq!(connectors.len(), 5);
        assert!(connectors.iter().any(|c| c["target"] == "click_up"));
    }

    #[tokio::test]
    async fn projects_endpoint_returns_empty_list_on_fresh_db() {
        let app = test_app();
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/projects")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(body["projects"].as_array().expect("projects").len(), 0);
    }

    #[tokio::test]
    async fn project_bundle_returns_404_for_unknown_id() {
        let app = test_app();
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/projects/unknown/bundle")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        assert!(body["error"]
            .as_str()
            .expect("error message")
            .contains("Projet introuvable"));
    }

    #[tokio::test]
    async fn transcribe_rejects_empty_and_invalid_base64_with_400() {
        let app = test_app();
        let payload = json!({ "audio_base64": "   ", "filename": "note.webm" }).to_string();
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/transcribe")
                    .header("content-type", "application/json")
                    .body(Body::from(payload))
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let invalid_payload =
            json!({ "audio_base64": "!!!not-base64!!!", "filename": "note.webm" }).to_string();
        let invalid_resp = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/transcribe")
                    .header("content-type", "application/json")
                    .body(Body::from(invalid_payload))
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(invalid_resp.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn map_core_error_uses_accurate_http_statuses_without_leaking_internal_details() {
        let (code, _) = map_core_error(CoreError::NotFound("Projet introuvable".to_string()));
        assert_eq!(code, StatusCode::NOT_FOUND);

        let (code, _) = map_core_error(CoreError::InvalidInput("champ vide".to_string()));
        assert_eq!(code, StatusCode::BAD_REQUEST);

        let (code, _) = map_core_error(CoreError::OutOfScope("hors sujet".to_string()));
        assert_eq!(code, StatusCode::BAD_REQUEST);

        let (code, _) = map_core_error(CoreError::AllProvidersFailed("timeout".to_string()));
        assert_eq!(code, StatusCode::SERVICE_UNAVAILABLE);

        let (code, Json(err_body)) = map_core_error(CoreError::Io(std::io::Error::other(
            "secret C:\\private\\sunuarchi.db path",
        )));
        assert_eq!(code, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(!err_body.error.contains("C:\\private"));
    }

    #[tokio::test]
    async fn rename_and_delete_unknown_project_return_404_and_empty_name_returns_400() {
        let app = test_app();

        let bad_name_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::PATCH)
                    .uri("/projects/unknown-id")
                    .header("content-type", "application/json")
                    .body(Body::from(json!({ "name": "   " }).to_string()))
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(bad_name_resp.status(), StatusCode::BAD_REQUEST);

        let not_found_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::DELETE)
                    .uri("/projects/unknown-id")
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(not_found_resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn ollama_status_endpoint_returns_structured_json() {
        let app = test_app();
        let resp = app
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/ollama/status")
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.expect("body");
        let parsed: Value = serde_json::from_slice(&bytes).expect("json");
        assert!(parsed.get("reachable").is_some());
        assert!(parsed.get("configured_model").is_some());
    }
}

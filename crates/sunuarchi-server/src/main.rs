//! `sunuarchi-server` — API locale HTTP/JSON (Axum, port 8000 par défaut)
//! permettant à l'Extension VS Code et aux outils externes de consommer `sunuarchi-core`.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};

use sunuarchi_core::{
    execute_sync, AnalysisBundle, LocalStore, MultiLlmRouter, PromptLoader, ProviderKind,
    SunuArchiEngine, SyncRequest,
};

struct AppState {
    engine: SunuArchiEngine,
    export_dir: PathBuf,
}

#[derive(Debug, Deserialize)]
struct AnalyzePayload {
    need: String,
    preferred_provider: Option<ProviderKind>,
}

#[derive(Debug, Deserialize)]
struct SyncPayload {
    bundle: AnalysisBundle,
    request: SyncRequest,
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
    let state = Arc::new(AppState {
        engine: SunuArchiEngine::new(router, PromptLoader::new(&root), store),
        export_dir: root.join("exports"),
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(health))
        .route("/providers", get(list_providers))
        .route("/projects", get(list_projects))
        .route("/analyze", post(analyze))
        .route("/sync", post(sync_external))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("SunuArchi API locale démarrée sur http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind port local");
    axum::serve(listener, app).await.expect("serve axum");
}

async fn health(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "sunuarchi-server",
        "providers": state.engine.available_providers()
    }))
}

async fn list_providers(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({ "providers": state.engine.available_providers() }))
}

async fn list_projects(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let projects = state.engine.list_projects().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError {
                error: e.to_string(),
            }),
        )
    })?;
    Ok(Json(json!({ "projects": projects })))
}

async fn analyze(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<AnalyzePayload>,
) -> Result<Json<AnalysisBundle>, (StatusCode, Json<ApiError>)> {
    let bundle = state
        .engine
        .run_analysis(&payload.need, payload.preferred_provider)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiError {
                    error: e.to_string(),
                }),
            )
        })?;
    Ok(Json(bundle))
}

async fn sync_external(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SyncPayload>,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    let outcomes = execute_sync(&payload.bundle, &payload.request, &state.export_dir)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiError {
                    error: e.to_string(),
                }),
            )
        })?;
    Ok(Json(json!({ "outcomes": outcomes })))
}

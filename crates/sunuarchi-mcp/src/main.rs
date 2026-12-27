//! `sunuarchi-mcp` — Serveur MCP (JSON-RPC 2.0 sur stdio) exposant les outils
//! de `sunuarchi-core` dans Antigravity, Cursor, Claude Desktop et VS Code.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};

use sunuarchi_core::{
    connectors_status, LocalStore, MultiLlmRouter, PromptLoader, SunuArchiEngine,
};

const APP_IDENTIFIER: &str = "sn.isi.aubedor.sunuarchi";

#[tokio::main]
async fn main() {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let appdata = desktop_appdata_dir();
    load_env_cascading(&cwd, appdata.as_deref());

    let env_db = std::env::var("SUNUARCHI_DB_PATH").ok();
    let db_path = resolve_db_path(&cwd, appdata.as_deref(), env_db.as_deref());
    if let Some(parent) = db_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let store = match LocalStore::open(&db_path) {
        Ok(s) => s,
        Err(_) => match LocalStore::open_in_memory() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Erreur fatale SQLite : {e}");
                std::process::exit(1);
            }
        },
    };

    let prompts_root = resolve_prompts_root(&cwd, appdata.as_deref());
    let router = Arc::new(MultiLlmRouter::from_env());
    let engine = SunuArchiEngine::new(router, PromptLoader::new(prompts_root), store);

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut lines = BufReader::new(stdin).lines();

    while let Ok(Some(line)) = lines.next_line().await {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if let Some(resp) = handle_rpc(&engine, &req).await {
            if let Ok(serialized) = serde_json::to_string(&resp) {
                let _ = stdout.write_all(serialized.as_bytes()).await;
                let _ = stdout.write_all(b"\n").await;
                let _ = stdout.flush().await;
            }
        }
    }
}

async fn handle_rpc(engine: &SunuArchiEngine, req: &Value) -> Option<Value> {
    let id = req.get("id")?.clone();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");

    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "sunuarchi-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "tools": [
                    {
                        "name": "sunuarchi_analyze",
                        "description": "Analyse un besoin Génie Logiciel et génère MCD Merise SVG, UML Mermaid, PlantUML (.puml), StarUML (.mdj), SQL validé en SQLite, sprints Agile et estimation FCFA.",
                        "annotations": {
                            "readOnlyHint": false,
                            "destructiveHint": false,
                            "idempotentHint": false,
                            "openWorldHint": true
                        },
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "need": { "type": "string", "description": "Description du projet logiciel à concevoir" }
                            },
                            "required": ["need"]
                        }
                    },
                    {
                        "name": "sunuarchi_list_projects",
                        "description": "Liste les projets SunuArchi sauvegardés dans la base locale SQLite.",
                        "annotations": {
                            "readOnlyHint": true,
                            "destructiveHint": false,
                            "idempotentHint": true,
                            "openWorldHint": false
                        },
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "sunuarchi_list_providers",
                        "description": "Affiche l'état du routeur Multi-LLMs (Groq, DeepSeek, Gemini, Claude, OpenAI, Ollama hors-ligne).",
                        "annotations": {
                            "readOnlyHint": true,
                            "destructiveHint": false,
                            "idempotentHint": true,
                            "openWorldHint": false
                        },
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "sunuarchi_connectors_status",
                        "description": "Affiche l'état de configuration des connecteurs externes (Trello, ClickUp, GitHub Issues, Slack, Gmail) sans exposer aucun secret.",
                        "annotations": {
                            "readOnlyHint": true,
                            "destructiveHint": false,
                            "idempotentHint": true,
                            "openWorldHint": false
                        },
                        "inputSchema": { "type": "object", "properties": {} }
                    }
                ]
            }
        })),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let payload = dispatch_tool(engine, tool_name, &args).await;
            Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": payload
            }))
        }
        _ => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("Méthode inconnue : {method}") }
        })),
    }
}

async fn dispatch_tool(engine: &SunuArchiEngine, name: &str, args: &Value) -> Value {
    match name {
        "sunuarchi_analyze" => {
            let need = args.get("need").and_then(Value::as_str).unwrap_or("");
            match engine.run_analysis(need, None).await {
                Ok(bundle) => {
                    let text = serde_json::to_string_pretty(&bundle).unwrap_or_default();
                    json!({ "content": [{ "type": "text", "text": text }] })
                }
                Err(err) => json!({
                    "isError": true,
                    "content": [{ "type": "text", "text": err.to_string() }]
                }),
            }
        }
        "sunuarchi_list_projects" => match engine.list_projects() {
            Ok(list) => {
                let text = serde_json::to_string_pretty(&list).unwrap_or_default();
                json!({ "content": [{ "type": "text", "text": text }] })
            }
            Err(err) => json!({
                "isError": true,
                "content": [{ "type": "text", "text": err.to_string() }]
            }),
        },
        "sunuarchi_list_providers" => {
            let text =
                serde_json::to_string_pretty(&engine.available_providers()).unwrap_or_default();
            json!({ "content": [{ "type": "text", "text": text }] })
        }
        "sunuarchi_connectors_status" => {
            let text = serde_json::to_string_pretty(&connectors_status()).unwrap_or_default();
            json!({ "content": [{ "type": "text", "text": text }] })
        }
        _ => json!({
            "isError": true,
            "content": [{ "type": "text", "text": format!("Outil inconnu : {name}") }]
        }),
    }
}

/// Résout le dossier AppData partagé avec l'application Desktop Tauri v2
/// (`%LOCALAPPDATA%\sn.isi.aubedor.sunuarchi` sous Windows).
fn desktop_appdata_dir() -> Option<PathBuf> {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let trimmed = local.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join(APP_IDENTIFIER));
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        let trimmed = xdg.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join(APP_IDENTIFIER));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return Some(
                PathBuf::from(trimmed)
                    .join(".local")
                    .join("share")
                    .join(APP_IDENTIFIER),
            );
        }
    }
    None
}

/// Charge les fichiers `.env` en cascade sans jamais écraser les variables explicitement
/// transmises par l'hôte MCP (`mcp_config.json > env`) :
/// 1. `<cwd>/.env` (mode développement dans le monorepo)
/// 2. `<appdata>/.env` (clés enregistrées depuis l'app Desktop SunuArchi)
fn load_env_cascading(cwd: &Path, appdata: Option<&Path>) {
    let cwd_env = cwd.join(".env");
    if cwd_env.is_file() {
        let _ = dotenvy::from_path(&cwd_env);
    }
    if let Some(dir) = appdata {
        let app_env = dir.join(".env");
        if app_env.is_file() {
            let _ = dotenvy::from_path(&app_env);
        }
    }
}

/// Résout le chemin de `sunuarchi.db` : variable `SUNUARCHI_DB_PATH` prioritaire,
/// sinon base locale du monorepo, sinon base partagée de l'application Desktop dans AppData.
fn resolve_db_path(cwd: &Path, appdata: Option<&Path>, env_override: Option<&str>) -> PathBuf {
    if let Some(raw) = env_override {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    let repo_db = cwd.join("sunuarchi.db");
    if repo_db.is_file() || (cwd.join("prompts").is_dir() && cwd.join("contracts").is_dir()) {
        return repo_db;
    }
    if let Some(dir) = appdata {
        return dir.join("sunuarchi.db");
    }
    repo_db
}

/// Résout la racine contenant `prompts/` et `knowledge/` (monorepo courant, AppData ou dossier d'installation NSIS).
fn resolve_prompts_root(cwd: &Path, appdata: Option<&Path>) -> PathBuf {
    if cwd.join("prompts").is_dir() {
        return cwd.to_path_buf();
    }
    if let Some(dir) = appdata {
        if dir.join("prompts").is_dir() {
            return dir.to_path_buf();
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let installed = PathBuf::from(local.trim()).join("SunuArchi");
        if installed.join("prompts").is_dir() {
            return installed;
        }
    }
    cwd.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_engine() -> SunuArchiEngine {
        let store = LocalStore::open_in_memory().expect("in-memory sqlite");
        let router = Arc::new(MultiLlmRouter::from_env());
        SunuArchiEngine::new(router, PromptLoader::new("."), store)
    }

    #[tokio::test]
    async fn handle_rpc_initialize_returns_server_info() {
        let engine = test_engine();
        let req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        });
        let resp = handle_rpc(&engine, &req).await.expect("response");
        assert_eq!(resp["id"], 1);
        assert_eq!(resp["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(resp["result"]["serverInfo"]["name"], "sunuarchi-mcp");
    }

    #[tokio::test]
    async fn handle_rpc_tools_list_exposes_four_tools() {
        let engine = test_engine();
        let req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        });
        let resp = handle_rpc(&engine, &req).await.expect("response");
        let tools = resp["result"]["tools"].as_array().expect("tools array");
        assert_eq!(tools.len(), 4);
        let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
        assert!(names.contains(&"sunuarchi_analyze"));
        assert!(names.contains(&"sunuarchi_list_projects"));
        assert!(names.contains(&"sunuarchi_list_providers"));
        assert!(names.contains(&"sunuarchi_connectors_status"));
    }

    #[tokio::test]
    async fn handle_rpc_tools_call_lists_providers_connectors_and_projects() {
        let engine = test_engine();

        // 1. sunuarchi_list_providers
        let providers_resp = handle_rpc(
            &engine,
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": { "name": "sunuarchi_list_providers", "arguments": {} }
            }),
        )
        .await
        .expect("providers response");
        assert!(providers_resp["result"].get("isError").is_none());
        let providers_text = providers_resp["result"]["content"][0]["text"]
            .as_str()
            .expect("providers text");
        let providers_json: Value = serde_json::from_str(providers_text).expect("valid json");
        assert!(providers_json.is_array());
        assert!(!providers_json.as_array().expect("array").is_empty());

        // 2. sunuarchi_connectors_status
        let connectors_resp = handle_rpc(
            &engine,
            &json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": { "name": "sunuarchi_connectors_status", "arguments": {} }
            }),
        )
        .await
        .expect("connectors response");
        assert!(connectors_resp["result"].get("isError").is_none());
        let connectors_text = connectors_resp["result"]["content"][0]["text"]
            .as_str()
            .expect("connectors text");
        let connectors_json: Value = serde_json::from_str(connectors_text).expect("valid json");
        let connectors_arr = connectors_json.as_array().expect("connectors array");
        assert_eq!(connectors_arr.len(), 5);
        assert!(connectors_arr.iter().any(|c| c["target"] == "click_up"));

        // 3. sunuarchi_list_projects
        let projects_resp = handle_rpc(
            &engine,
            &json!({
                "jsonrpc": "2.0",
                "id": 5,
                "method": "tools/call",
                "params": { "name": "sunuarchi_list_projects", "arguments": {} }
            }),
        )
        .await
        .expect("projects response");
        assert!(projects_resp["result"].get("isError").is_none());
        let projects_text = projects_resp["result"]["content"][0]["text"]
            .as_str()
            .expect("projects text");
        let projects_json: Value = serde_json::from_str(projects_text).expect("valid json");
        assert_eq!(projects_json.as_array().expect("projects array").len(), 0);
    }

    #[tokio::test]
    async fn handle_rpc_tools_call_rejects_short_analyze_and_verifies_all_tool_annotations() {
        let engine = test_engine();
        // Vérifie que chaque outil expose les 4 annotations booléennes MCP (M8ven / OpenAI spec)
        let list_resp = handle_rpc(
            &engine,
            &json!({ "jsonrpc": "2.0", "id": 10, "method": "tools/list" }),
        )
        .await
        .expect("tools list");
        let tools = list_resp["result"]["tools"].as_array().expect("tools array");
        assert_eq!(tools.len(), 4);
        for tool in tools {
            let ann = tool.get("annotations").expect("annotations present");
            for key in [
                "readOnlyHint",
                "destructiveHint",
                "idempotentHint",
                "openWorldHint",
            ] {
                assert!(
                    ann.get(key).and_then(Value::as_bool).is_some(),
                    "Missing boolean annotation {key} on tool {}",
                    tool["name"]
                );
            }
        }

        // Teste sunuarchi_analyze sur une entrée trop courte (validation déterministe sans réseau)
        let analyze_resp = handle_rpc(
            &engine,
            &json!({
                "jsonrpc": "2.0",
                "id": 11,
                "method": "tools/call",
                "params": { "name": "sunuarchi_analyze", "arguments": { "need": "court" } }
            }),
        )
        .await
        .expect("analyze response");
        assert_eq!(analyze_resp["result"]["isError"], true);
    }

    #[tokio::test]
    async fn handle_rpc_unknown_method_returns_method_not_found_error() {
        let engine = test_engine();
        let req = json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "sunuarchi/unknown"
        });
        let resp = handle_rpc(&engine, &req).await.expect("error response");
        assert_eq!(resp["id"], 99);
        assert_eq!(resp["error"]["code"], -32601);
    }

    #[test]
    fn resolve_db_path_prefers_env_override_then_repo_then_appdata() {
        let tmp = std::env::temp_dir().join("sunuarchi-mcp-db-resolve-test");
        let _ = std::fs::remove_dir_all(&tmp);
        let empty_cwd = tmp.join("outside");
        let appdata = tmp.join("appdata");
        std::fs::create_dir_all(&empty_cwd).expect("empty cwd");
        std::fs::create_dir_all(&appdata).expect("appdata");

        // 1. Variable SUNUARCHI_DB_PATH prioritaire
        assert_eq!(
            resolve_db_path(&empty_cwd, Some(&appdata), Some("/custom/my.db")),
            PathBuf::from("/custom/my.db")
        );

        // 2. Hors monorepo sans override -> partage la base AppData de l'app Desktop
        assert_eq!(
            resolve_db_path(&empty_cwd, Some(&appdata), None),
            appdata.join("sunuarchi.db")
        );

        // 3. Dans le monorepo (prompts/ + contracts/) -> base locale du repo
        std::fs::create_dir_all(empty_cwd.join("prompts")).expect("prompts");
        std::fs::create_dir_all(empty_cwd.join("contracts")).expect("contracts");
        assert_eq!(
            resolve_db_path(&empty_cwd, Some(&appdata), None),
            empty_cwd.join("sunuarchi.db")
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn load_env_cascading_reads_appdata_env_without_overriding_explicit_vars() {
        let tmp = std::env::temp_dir().join("sunuarchi-mcp-env-cascade-test");
        let _ = std::fs::remove_dir_all(&tmp);
        let cwd = tmp.join("outside");
        let appdata = tmp.join("appdata");
        std::fs::create_dir_all(&cwd).expect("cwd");
        std::fs::create_dir_all(&appdata).expect("appdata");

        let test_key_from_app = "SUNUARCHI_MCP_TEST_APPDATA_KEY";
        let test_key_explicit = "SUNUARCHI_MCP_TEST_EXPLICIT_KEY";
        std::env::remove_var(test_key_from_app);
        std::env::set_var(test_key_explicit, "from_mcp_host");

        std::fs::write(
            appdata.join(".env"),
            format!("{test_key_from_app}=from_desktop_appdata\n{test_key_explicit}=should_not_override\n"),
        )
        .expect("write appdata .env");

        load_env_cascading(&cwd, Some(&appdata));

        assert_eq!(
            std::env::var(test_key_from_app).as_deref(),
            Ok("from_desktop_appdata")
        );
        assert_eq!(
            std::env::var(test_key_explicit).as_deref(),
            Ok("from_mcp_host")
        );

        std::env::remove_var(test_key_from_app);
        std::env::remove_var(test_key_explicit);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}

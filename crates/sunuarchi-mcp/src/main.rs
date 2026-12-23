//! `sunuarchi-mcp` — Serveur MCP (JSON-RPC 2.0 sur stdio) exposant les outils
//! de `sunuarchi-core` dans Antigravity, Cursor, Claude Desktop et VS Code.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};

use sunuarchi_core::{
    connectors_status, LocalStore, MultiLlmRouter, PromptLoader, SunuArchiEngine,
};

#[tokio::main]
async fn main() {
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let db_path =
        std::env::var("SUNUARCHI_DB_PATH").unwrap_or_else(|_| "./sunuarchi.db".to_string());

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

    let router = Arc::new(MultiLlmRouter::from_env());
    let engine = SunuArchiEngine::new(router, PromptLoader::new(root), store);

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
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "sunuarchi_list_providers",
                        "description": "Affiche l'état du routeur Multi-LLMs (Groq, DeepSeek, Gemini, Claude, OpenAI, Ollama hors-ligne).",
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "sunuarchi_connectors_status",
                        "description": "Affiche l'état de configuration des connecteurs externes (Trello, ClickUp, GitHub Issues, Slack, Gmail) sans exposer aucun secret.",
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
}

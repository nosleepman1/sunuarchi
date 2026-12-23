//! `sunuarchi-mcp` — Serveur MCP (JSON-RPC 2.0 sur stdio) exposant les outils
//! de `sunuarchi-core` dans Antigravity, Cursor, Claude Desktop et VS Code.

use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};

use sunuarchi_core::{LocalStore, MultiLlmRouter, PromptLoader, SunuArchiEngine};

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
        _ => json!({
            "isError": true,
            "content": [{ "type": "text", "text": format!("Outil inconnu : {name}") }]
        }),
    }
}

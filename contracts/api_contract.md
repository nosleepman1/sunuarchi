# Contrat d'API & IPC — SunuArchi

Ce contrat définit l'interface exacte entre le cœur Rust (`sunuarchi-core`), l'application Desktop **Tauri v2**, le serveur local **`sunuarchi-server`** (port `8000`) et l'**extension VS Code**.

---

## 1. Endpoints HTTP locaux (`http://127.0.0.1:8000`)

| Méthode | Route | Corps (JSON) | Réponse |
| :--- | :--- | :--- | :--- |
| `GET` | `/health` | — | `{ "status": "ok", "service": "sunuarchi-server", "providers": [...], "connectors": [...] }` |
| `GET` | `/providers` | — | `{ "providers": [{ "kind", "label", "configured", "offline" }] }` |
| `GET` | `/connectors/status` | — | `{ "connectors": [{ "target", "label", "configured", "required_env" }] }` (jamais de secrets) |
| `GET` | `/projects` | — | `{ "projects": [{ "id", "name", "summary", "budget_min_fcfa", "budget_max_fcfa", ... }] }` |
| `GET` | `/projects/{id}/bundle` | — | `AnalysisBundle` complet reconstruit depuis `sunuarchi.db` (`404` si introuvable) |
| `POST` | `/analyze` | `{ "need": "string", "preferred_provider": "groq\|deepseek\|gemini\|claude\|openai\|ollama\|null" }` | `AnalysisBundle` complet (`model`, `artifacts`, `sql_report`, `estimate`, `step_logs`) |
| `POST` | `/sync` | `{ "bundle": AnalysisBundle, "request": { "targets": ["trello","click_up","git_hub_issues","slack","gmail"], "confirmed": true, "gmail_recipient": "optional" } }` | `{ "outcomes": [{ "target", "mode": "live\|dry_run", "url", "exported_file", "detail" }] }` |
| `POST` | `/transcribe` | `{ "audio_base64": "string", "filename": "vocal.webm" }` | `{ "text": "transcription française via Groq Whisper" }` |

---

## 2. Outils MCP (`sunuarchi-mcp` — JSON-RPC 2.0 stdio)

| Outil MCP | Paramètres | Rôle |
| :--- | :--- | :--- |
| `sunuarchi_analyze` | `{ "need": "string" }` | Exécute la chaîne complète des 4 agents + validation SQLite + génération de tous les diagrammes. |
| `sunuarchi_list_projects` | `{}` | Liste les projets persistés dans `sunuarchi.db`. |
| `sunuarchi_list_providers` | `{}` | Retourne l'état du routeur Multi-LLMs (cloud + secours hors-ligne Ollama). |
| `sunuarchi_connectors_status` | `{}` | Retourne l'état configuré (`live` vs `dry_run`) des 5 connecteurs (Trello, ClickUp, GitHub Issues, Slack, Gmail). |

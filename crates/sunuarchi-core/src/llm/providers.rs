use std::env;
use std::time::{Duration, Instant};

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmRequest, LlmResponse};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    Groq,
    DeepSeek,
    Gemini,
    Claude,
    OpenAi,
    Ollama,
}

impl ProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Groq => "groq",
            Self::DeepSeek => "deepseek",
            Self::Gemini => "gemini",
            Self::Claude => "claude",
            Self::OpenAi => "openai",
            Self::Ollama => "ollama",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderInfo {
    pub kind: ProviderKind,
    pub label: String,
    pub configured: bool,
    pub offline: bool,
}

#[derive(Debug, Clone)]
pub struct ProviderEndpoint {
    pub kind: ProviderKind,
    pub label: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout_secs: u64,
}

#[derive(Debug, Clone)]
pub struct ProviderConfig {
    pub endpoints: Vec<ProviderEndpoint>,
}

impl ProviderConfig {
    /// Charge automatiquement tous les fournisseurs configurés depuis les variables d'environnement.
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();
        let mut endpoints = Vec::new();

        if let Some(key) = non_empty_env("GROQ_API_KEY") {
            endpoints.push(ProviderEndpoint {
                kind: ProviderKind::Groq,
                label: "Groq (principal)".to_string(),
                base_url: "https://api.groq.com/openai/v1".to_string(),
                api_key: key,
                model: non_empty_env("GROQ_MODEL")
                    .unwrap_or_else(|| "openai/gpt-oss-20b".to_string()),
                timeout_secs: 35,
            });
        }

        if let Some(key) = non_empty_env("GROQ_API_KEY_BACKUP") {
            endpoints.push(ProviderEndpoint {
                kind: ProviderKind::Groq,
                label: "Groq (clé secours)".to_string(),
                base_url: "https://api.groq.com/openai/v1".to_string(),
                api_key: key,
                model: non_empty_env("GROQ_MODEL")
                    .unwrap_or_else(|| "openai/gpt-oss-20b".to_string()),
                timeout_secs: 35,
            });
        }

        if let Some(key) = non_empty_env("GEMINI_API_KEY") {
            endpoints.push(ProviderEndpoint {
                kind: ProviderKind::Gemini,
                label: "Google Gemini".to_string(),
                base_url: "https://generativelanguage.googleapis.com/v1beta/openai".to_string(),
                api_key: key,
                model: non_empty_env("GEMINI_MODEL")
                    .unwrap_or_else(|| "gemini-2.5-flash".to_string()),
                timeout_secs: 40,
            });
        }

        if let Some(key) = non_empty_env("DEEPSEEK_API_KEY") {
            endpoints.push(ProviderEndpoint {
                kind: ProviderKind::DeepSeek,
                label: "DeepSeek".to_string(),
                base_url: "https://api.deepseek.com/v1".to_string(),
                api_key: key,
                model: non_empty_env("DEEPSEEK_MODEL")
                    .unwrap_or_else(|| "deepseek-chat".to_string()),
                timeout_secs: 45,
            });
        }

        if let Some(key) = non_empty_env("ANTHROPIC_API_KEY") {
            endpoints.push(ProviderEndpoint {
                kind: ProviderKind::Claude,
                label: "Anthropic Claude".to_string(),
                base_url: "https://api.anthropic.com/v1".to_string(),
                api_key: key,
                model: non_empty_env("CLAUDE_MODEL")
                    .unwrap_or_else(|| "claude-sonnet-4-6".to_string()),
                timeout_secs: 45,
            });
        }

        if let Some(key) = non_empty_env("OPENAI_API_KEY") {
            endpoints.push(ProviderEndpoint {
                kind: ProviderKind::OpenAi,
                label: "OpenAI".to_string(),
                base_url: "https://api.openai.com/v1".to_string(),
                api_key: key,
                model: non_empty_env("OPENAI_MODEL").unwrap_or_else(|| "gpt-4o-mini".to_string()),
                timeout_secs: 40,
            });
        }

        // Secours local Ollama toujours enregistré en fin de chaîne
        endpoints.push(ProviderEndpoint {
            kind: ProviderKind::Ollama,
            label: "Ollama (local hors-ligne)".to_string(),
            base_url: non_empty_env("OLLAMA_BASE_URL")
                .unwrap_or_else(|| "http://localhost:11434/v1".to_string()),
            api_key: "ollama".to_string(),
            model: non_empty_env("OLLAMA_MODEL").unwrap_or_else(|| "qwen2.5:3b".to_string()),
            timeout_secs: 90,
        });

        Self { endpoints }
    }

    pub fn summary(&self) -> Vec<ProviderInfo> {
        let all = [
            (ProviderKind::Groq, "Groq", false),
            (ProviderKind::DeepSeek, "DeepSeek", false),
            (ProviderKind::Gemini, "Google Gemini", false),
            (ProviderKind::Claude, "Anthropic Claude", false),
            (ProviderKind::OpenAi, "OpenAI", false),
            (ProviderKind::Ollama, "Ollama (Hors-ligne)", true),
        ];
        all.into_iter()
            .map(|(kind, label, offline)| ProviderInfo {
                kind,
                label: label.to_string(),
                configured: self.endpoints.iter().any(|e| e.kind == kind),
                offline,
            })
            .collect()
    }
}

pub async fn call_endpoint(
    client: &Client,
    endpoint: &ProviderEndpoint,
    request: &LlmRequest,
) -> CoreResult<LlmResponse> {
    let started = Instant::now();
    let content = match endpoint.kind {
        ProviderKind::Claude => call_claude(client, endpoint, request).await?,
        ProviderKind::Groq
        | ProviderKind::DeepSeek
        | ProviderKind::Gemini
        | ProviderKind::OpenAi
        | ProviderKind::Ollama => call_openai_compatible(client, endpoint, request).await?,
    };

    Ok(LlmResponse {
        content,
        provider: endpoint.label.clone(),
        model: endpoint.model.clone(),
        latency_ms: started.elapsed().as_millis() as u64,
    })
}

fn build_openai_payload(endpoint: &ProviderEndpoint, request: &LlmRequest) -> serde_json::Value {
    let default_max_tokens = match endpoint.kind {
        ProviderKind::Ollama => 4096,
        _ => 8192,
    };
    let max_tokens = request.max_tokens.unwrap_or(default_max_tokens);
    let mut body = json!({
        "model": endpoint.model,
        "temperature": request.temperature,
        "max_tokens": max_tokens,
        "messages": [
            {"role": "system", "content": request.system_prompt},
            {"role": "user", "content": request.user_prompt}
        ]
    });

    if request.json_mode
        && matches!(
            endpoint.kind,
            ProviderKind::Groq | ProviderKind::DeepSeek | ProviderKind::OpenAi
        )
    {
        body["response_format"] = json!({ "type": "json_object" });
    }

    body
}

async fn call_openai_compatible(
    client: &Client,
    endpoint: &ProviderEndpoint,
    request: &LlmRequest,
) -> CoreResult<String> {
    let url = format!(
        "{}/chat/completions",
        endpoint.base_url.trim_end_matches('/')
    );
    let body = build_openai_payload(endpoint, request);

    let resp = client
        .post(&url)
        .timeout(Duration::from_secs(endpoint.timeout_secs))
        .bearer_auth(&endpoint.api_key)
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        return Err(CoreError::LlmProvider {
            provider: endpoint.label.clone(),
            message: format!("HTTP {status}: {}", truncate(&text, 240)),
        });
    }

    let parsed: serde_json::Value = serde_json::from_str(&text)?;
    let content = parsed["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| CoreError::LlmProvider {
            provider: endpoint.label.clone(),
            message: "Réponse vide ou format inattendu".to_string(),
        })?;

    Ok(content.trim().to_string())
}

async fn call_claude(
    client: &Client,
    endpoint: &ProviderEndpoint,
    request: &LlmRequest,
) -> CoreResult<String> {
    let url = format!("{}/messages", endpoint.base_url.trim_end_matches('/'));
    let body = json!({
        "model": endpoint.model,
        "max_tokens": request.max_tokens.unwrap_or(8192),
        "temperature": request.temperature,
        "system": request.system_prompt,
        "messages": [
            {"role": "user", "content": request.user_prompt}
        ]
    });

    let resp = client
        .post(&url)
        .timeout(Duration::from_secs(endpoint.timeout_secs))
        .header("x-api-key", &endpoint.api_key)
        .header("anthropic-version", "2023-06-01")
        .json(&body)
        .send()
        .await?;

    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        return Err(CoreError::LlmProvider {
            provider: endpoint.label.clone(),
            message: format!("HTTP {status}: {}", truncate(&text, 240)),
        });
    }

    let parsed: serde_json::Value = serde_json::from_str(&text)?;
    let content = parsed["content"][0]["text"]
        .as_str()
        .ok_or_else(|| CoreError::LlmProvider {
            provider: endpoint.label.clone(),
            message: "Réponse Claude vide ou format inattendu".to_string(),
        })?;

    Ok(content.trim().to_string())
}

pub fn non_empty_env(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn truncate(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openai_payload_sets_max_tokens_8192_and_json_mode_for_groq() {
        let ep = ProviderEndpoint {
            kind: ProviderKind::Groq,
            label: "Groq".to_string(),
            base_url: "https://api.groq.com/openai/v1".to_string(),
            api_key: "gsk_test".to_string(),
            model: "llama-3.3-70b-versatile".to_string(),
            timeout_secs: 45,
        };
        let req = LlmRequest {
            system_prompt: "Retourne un JSON.".to_string(),
            user_prompt: "Marketplace".to_string(),
            preferred_provider: None,
            temperature: 0.15,
            json_mode: true,
            max_tokens: Some(8192),
        };

        let payload = build_openai_payload(&ep, &req);
        assert_eq!(payload["max_tokens"], 8192);
        assert_eq!(payload["response_format"]["type"], "json_object");
    }

    #[test]
    fn openai_payload_omits_response_format_for_ollama_and_sql_mode() {
        let ep = ProviderEndpoint {
            kind: ProviderKind::Ollama,
            label: "Ollama".to_string(),
            base_url: "http://localhost:11434/v1".to_string(),
            api_key: "ollama".to_string(),
            model: "qwen2.5:3b".to_string(),
            timeout_secs: 90,
        };
        let req = LlmRequest {
            system_prompt: "SQL".to_string(),
            user_prompt: "Fix".to_string(),
            preferred_provider: None,
            temperature: 0.1,
            json_mode: true,
            max_tokens: None,
        };

        let payload = build_openai_payload(&ep, &req);
        assert_eq!(payload["max_tokens"], 4096);
        assert!(payload.get("response_format").is_none());
    }
}

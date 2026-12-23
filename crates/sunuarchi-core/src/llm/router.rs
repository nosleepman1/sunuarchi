use std::sync::RwLock;

use async_trait::async_trait;
use reqwest::Client;
use tracing::warn;

use crate::error::{CoreError, CoreResult};
use crate::llm::providers::{call_endpoint, ProviderConfig, ProviderEndpoint, ProviderInfo};
use crate::llm::{LlmBackend, LlmRequest, LlmResponse};

/// Routeur Multi-LLMs avec sélection libre et bascule automatique (Groq -> secours -> Gemini
/// -> DeepSeek -> Claude -> OpenAI -> Ollama hors-ligne) en cas d'erreur `429` ou coupure Wi-Fi.
pub struct MultiLlmRouter {
    client: Client,
    config: RwLock<ProviderConfig>,
}

impl MultiLlmRouter {
    pub fn from_env() -> Self {
        Self::new(ProviderConfig::from_env())
    }

    pub fn new(config: ProviderConfig) -> Self {
        Self {
            client: Client::new(),
            config: RwLock::new(config),
        }
    }

    /// Remplace la configuration active du routeur à chaud (sans recréer le client HTTP).
    pub fn replace_config(&self, config: ProviderConfig) {
        if let Ok(mut guard) = self.config.write() {
            *guard = config;
        }
    }

    /// Recharge à chaud la liste des fournisseurs LLM depuis les variables d'environnement courantes.
    pub fn reload_from_env(&self) {
        self.replace_config(ProviderConfig::from_env());
    }

    fn ordered_candidates(&self, request: &LlmRequest) -> Vec<ProviderEndpoint> {
        let Ok(guard) = self.config.read() else {
            return Vec::new();
        };
        let mut ordered: Vec<ProviderEndpoint> = Vec::with_capacity(guard.endpoints.len());
        if let Some(preferred) = request.preferred_provider {
            for ep in &guard.endpoints {
                if ep.kind == preferred {
                    ordered.push(ep.clone());
                }
            }
        }
        for ep in &guard.endpoints {
            if request.preferred_provider != Some(ep.kind) {
                ordered.push(ep.clone());
            }
        }
        ordered
    }
}

#[async_trait]
impl LlmBackend for MultiLlmRouter {
    async fn complete(&self, request: &LlmRequest) -> CoreResult<LlmResponse> {
        let candidates = self.ordered_candidates(request);
        if candidates.is_empty() {
            return Err(CoreError::Config(
                "Aucun fournisseur LLM configuré dans .env".to_string(),
            ));
        }

        let mut failures = Vec::new();
        for ep in &candidates {
            match call_endpoint(&self.client, ep, request).await {
                Ok(response) => return Ok(response),
                Err(err) => {
                    warn!(provider = %ep.label, error = %err, "Bascule vers le fournisseur suivant");
                    failures.push(format!("{}: {err}", ep.label));
                }
            }
        }

        Err(CoreError::AllProvidersFailed(failures.join(" | ")))
    }

    fn available_providers(&self) -> Vec<ProviderInfo> {
        self.config
            .read()
            .map(|guard| guard.summary())
            .unwrap_or_default()
    }

    fn reload_config(&self) {
        self.reload_from_env();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::ProviderKind;

    #[test]
    fn prioritizes_preferred_provider_first_while_keeping_fallback_chain() {
        let config = ProviderConfig {
            endpoints: vec![
                ProviderEndpoint {
                    kind: ProviderKind::Groq,
                    label: "Groq".to_string(),
                    base_url: "https://example.invalid".to_string(),
                    api_key: "k1".to_string(),
                    model: "m1".to_string(),
                    timeout_secs: 5,
                },
                ProviderEndpoint {
                    kind: ProviderKind::DeepSeek,
                    label: "DeepSeek".to_string(),
                    base_url: "https://example.invalid".to_string(),
                    api_key: "k2".to_string(),
                    model: "m2".to_string(),
                    timeout_secs: 5,
                },
                ProviderEndpoint {
                    kind: ProviderKind::Ollama,
                    label: "Ollama".to_string(),
                    base_url: "http://localhost:11434/v1".to_string(),
                    api_key: "ollama".to_string(),
                    model: "qwen2.5:3b".to_string(),
                    timeout_secs: 5,
                },
            ],
        };
        let router = MultiLlmRouter::new(config);
        let req = LlmRequest {
            system_prompt: String::new(),
            user_prompt: "test".to_string(),
            preferred_provider: Some(ProviderKind::DeepSeek),
            temperature: 0.2,
            json_mode: false,
            max_tokens: None,
        };
        let ordered = router.ordered_candidates(&req);
        assert_eq!(ordered[0].kind, ProviderKind::DeepSeek);
        assert_eq!(ordered[1].kind, ProviderKind::Groq);
        assert_eq!(ordered[2].kind, ProviderKind::Ollama);
    }

    #[test]
    fn replace_config_hot_swaps_available_providers() {
        let router = MultiLlmRouter::new(ProviderConfig { endpoints: vec![] });
        assert!(router.available_providers().iter().all(|p| !p.configured));

        router.replace_config(ProviderConfig {
            endpoints: vec![ProviderEndpoint {
                kind: ProviderKind::DeepSeek,
                label: "DeepSeek".to_string(),
                base_url: "https://example.invalid".to_string(),
                api_key: "k-hot".to_string(),
                model: "deepseek-chat".to_string(),
                timeout_secs: 5,
            }],
        });

        let deepseek = router
            .available_providers()
            .into_iter()
            .find(|p| p.kind == ProviderKind::DeepSeek)
            .expect("deepseek info");
        assert!(deepseek.configured);
    }
}

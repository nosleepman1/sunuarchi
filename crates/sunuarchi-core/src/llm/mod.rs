pub mod diagnostics;
pub mod providers;
pub mod router;
pub mod whisper;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::CoreResult;

pub use diagnostics::{
    check_ollama_status, ollama_tags_url_from_base, test_provider_connection, OllamaStatus,
    ProviderTestResult,
};
pub use providers::{ProviderConfig, ProviderInfo, ProviderKind};
pub use router::MultiLlmRouter;
pub use whisper::{sanitize_audio_filename, transcribe_audio_bytes, MAX_AUDIO_BYTES};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmRequest {
    pub system_prompt: String,
    pub user_prompt: String,
    pub preferred_provider: Option<ProviderKind>,
    pub temperature: f32,
    #[serde(default)]
    pub json_mode: bool,
    #[serde(default)]
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmResponse {
    pub content: String,
    pub provider: String,
    pub model: String,
    pub latency_ms: u64,
}

/// Interface abstraite du routeur LLM (permet de brancher un mock déterministe en tests).
#[async_trait]
pub trait LlmBackend: Send + Sync {
    async fn complete(&self, request: &LlmRequest) -> CoreResult<LlmResponse>;
    fn available_providers(&self) -> Vec<ProviderInfo>;
    /// Recharge dynamiquement la configuration des fournisseurs depuis l'environnement.
    fn reload_config(&self) {}
}

//! Diagnostics live des fournisseurs LLM (test de connectivité rapide) et détection d'Ollama local.

use std::time::{Duration, Instant};

use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::llm::providers::{call_endpoint, non_empty_env, ProviderConfig};
use crate::llm::{LlmRequest, ProviderKind};

/// Résultat d'un test de connexion réel sur un fournisseur LLM (sans jamais exposer la clé API).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderTestResult {
    /// Identifiant du fournisseur testé.
    pub kind: ProviderKind,
    /// Nom lisible du fournisseur.
    pub label: String,
    /// Indique si le fournisseur a répondu positivement.
    pub ok: bool,
    /// Latence mesurée en millisecondes.
    pub latency_ms: u64,
    /// Message de statut lisible pour l'interface utilisateur.
    pub detail: String,
}

/// État du démon local Ollama et liste des modèles déjà téléchargés sur la machine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaStatus {
    /// `true` si le serveur local Ollama répond sur `/api/tags`.
    pub reachable: bool,
    /// URL de base configurée (`OLLAMA_BASE_URL`).
    pub base_url: String,
    /// Modèle configuré (`OLLAMA_MODEL`).
    pub configured_model: String,
    /// Liste des modèles installés localement dans Ollama.
    pub installed_models: Vec<String>,
    /// Message lisible résumant l'état hors-ligne.
    pub detail: String,
}

/// Dérive l'endpoint `/api/tags` d'Ollama depuis `OLLAMA_BASE_URL` (ex. `http://127.0.0.1:11434/v1`).
pub fn ollama_tags_url_from_base(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    let host_root = trimmed.strip_suffix("/v1").unwrap_or(trimmed);
    format!("{host_root}/api/tags")
}

/// Vérifie la disponibilité du serveur local Ollama et liste ses modèles installés.
pub async fn check_ollama_status() -> OllamaStatus {
    let base_url =
        non_empty_env("OLLAMA_BASE_URL").unwrap_or_else(|| "http://127.0.0.1:11434/v1".to_string());
    let configured_model =
        non_empty_env("OLLAMA_MODEL").unwrap_or_else(|| "qwen2.5:3b".to_string());
    let tags_url = ollama_tags_url_from_base(&base_url);

    let client = Client::new();
    let resp = match client
        .get(&tags_url)
        .timeout(Duration::from_secs(3))
        .send()
        .await
    {
        Ok(r) => r,
        Err(_) => {
            return OllamaStatus {
                reachable: false,
                base_url,
                configured_model,
                installed_models: Vec::new(),
                detail:
                    "Ollama local non détecté (installez Ollama pour le mode 100 % hors-ligne)."
                        .to_string(),
            };
        }
    };

    if !resp.status().is_success() {
        return OllamaStatus {
            reachable: false,
            base_url,
            configured_model,
            installed_models: Vec::new(),
            detail: format!("Ollama a répondu HTTP {}", resp.status()),
        };
    }

    let body = resp.text().await.unwrap_or_default();
    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
    let models: Vec<String> = parsed["models"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|m| m["name"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let detail = if models.is_empty() {
        format!(
            "Ollama actif, aucun modèle téléchargé (exécutez : ollama pull {configured_model})."
        )
    } else {
        format!(
            "Ollama local prêt ({} modèle(s) : {}).",
            models.len(),
            models
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        )
    };

    OllamaStatus {
        reachable: true,
        base_url,
        configured_model,
        installed_models: models,
        detail,
    }
}

/// Teste en direct la connectivité d'un fournisseur LLM avec un micro-appel borné à 12 secondes.
pub async fn test_provider_connection(kind: ProviderKind) -> ProviderTestResult {
    let started = Instant::now();
    if kind == ProviderKind::Ollama {
        let status = check_ollama_status().await;
        return ProviderTestResult {
            kind,
            label: "Ollama (Hors-ligne)".to_string(),
            ok: status.reachable && !status.installed_models.is_empty(),
            latency_ms: started.elapsed().as_millis() as u64,
            detail: status.detail,
        };
    }

    let config = ProviderConfig::from_env();
    let Some(endpoint) = config.endpoints.into_iter().find(|ep| ep.kind == kind) else {
        return ProviderTestResult {
            kind,
            label: kind.as_str().to_string(),
            ok: false,
            latency_ms: 0,
            detail: "Clé API non configurée dans les paramètres locaux.".to_string(),
        };
    };

    let mut fast_endpoint = endpoint;
    fast_endpoint.timeout_secs = 12;

    let ping_req = LlmRequest {
        system_prompt: "Réponds uniquement OK.".to_string(),
        user_prompt: "Ping".to_string(),
        preferred_provider: Some(kind),
        temperature: 0.0,
        json_mode: false,
        max_tokens: Some(8),
    };

    let client = Client::new();
    match call_endpoint(&client, &fast_endpoint, &ping_req).await {
        Ok(resp) => ProviderTestResult {
            kind,
            label: fast_endpoint.label,
            ok: true,
            latency_ms: resp.latency_ms,
            detail: format!(
                "Connexion vérifiée ({}, {} ms).",
                resp.model, resp.latency_ms
            ),
        },
        Err(err) => ProviderTestResult {
            kind,
            label: fast_endpoint.label,
            ok: false,
            latency_ms: started.elapsed().as_millis() as u64,
            detail: format!("Échec du test : {err}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_ollama_tags_url_from_v1_or_root_base() {
        assert_eq!(
            ollama_tags_url_from_base("http://127.0.0.1:11434/v1"),
            "http://127.0.0.1:11434/api/tags"
        );
        assert_eq!(
            ollama_tags_url_from_base("http://localhost:11434/v1/"),
            "http://localhost:11434/api/tags"
        );
        assert_eq!(
            ollama_tags_url_from_base("http://localhost:11434"),
            "http://localhost:11434/api/tags"
        );
    }

    #[tokio::test]
    async fn unconfigured_provider_returns_clean_error_without_network() {
        // Claude n'est pas configuré dans l'environnement de test
        std::env::remove_var("ANTHROPIC_API_KEY");
        let res = test_provider_connection(ProviderKind::Claude).await;
        assert!(!res.ok);
        assert!(res.detail.contains("non configurée"));
    }
}

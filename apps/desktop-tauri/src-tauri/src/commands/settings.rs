//! Commandes IPC sécurisées de configuration des clés API locales (`.env` dans AppData)
//! et rechargement à chaud du routeur Multi-LLMs + connecteurs externes.
//!
//! Règles de sécurité appliquées :
//! - **Liste blanche stricte** : seules les variables documentées de SunuArchi peuvent être modifiées.
//! - **Aucun secret renvoyé en clair** : `get_api_settings` retourne uniquement `configured` et un
//!   aperçu masqué (`sk-5••••3489`) pour chaque clé secrète.
//! - **Protection anti-injection `.env`** : tout caractère de contrôle (`\r`, `\n`, `\0`) est rejeté.
//! - **Rechargement à chaud** : chaque sauvegarde met à jour le fichier `.env` local puis recharge
//!   immédiatement [`sunuarchi_core::SunuArchiEngine::reload_providers`].

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::Serialize;
use sunuarchi_core::{
    check_ollama_status, test_provider_connection, OllamaStatus, ProviderKind, ProviderTestResult,
};
use tauri::State;

use crate::state::DesktopState;

/// Métadonnées statiques d'une variable de configuration autorisée dans SunuArchi.
#[derive(Debug, Clone, Copy)]
struct SettingSpec {
    key: &'static str,
    label: &'static str,
    category: &'static str,
    is_secret: bool,
    placeholder: &'static str,
}

/// Liste blanche exhaustive des clés modifiables depuis l'interface Desktop.
const SETTING_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "DEEPSEEK_API_KEY",
        label: "DeepSeek API Key",
        category: "llm",
        is_secret: true,
        placeholder: "sk-...",
    },
    SettingSpec {
        key: "GROQ_API_KEY",
        label: "Groq API Key (LLM + Voix Whisper)",
        category: "llm",
        is_secret: true,
        placeholder: "gsk_...",
    },
    SettingSpec {
        key: "GROQ_API_KEY_BACKUP",
        label: "Groq API Key (Secours)",
        category: "llm",
        is_secret: true,
        placeholder: "gsk_...",
    },
    SettingSpec {
        key: "GEMINI_API_KEY",
        label: "Google Gemini API Key",
        category: "llm",
        is_secret: true,
        placeholder: "AIza...",
    },
    SettingSpec {
        key: "ANTHROPIC_API_KEY",
        label: "Anthropic Claude API Key",
        category: "llm",
        is_secret: true,
        placeholder: "sk-ant-...",
    },
    SettingSpec {
        key: "OPENAI_API_KEY",
        label: "OpenAI API Key",
        category: "llm",
        is_secret: true,
        placeholder: "sk-proj-...",
    },
    SettingSpec {
        key: "OLLAMA_BASE_URL",
        label: "Ollama URL (Hors-ligne)",
        category: "llm",
        is_secret: false,
        placeholder: "http://127.0.0.1:11434/v1",
    },
    SettingSpec {
        key: "OLLAMA_MODEL",
        label: "Modèle Ollama local",
        category: "llm",
        is_secret: false,
        placeholder: "qwen2.5:3b",
    },
    SettingSpec {
        key: "TRELLO_API_KEY",
        label: "Trello API Key",
        category: "connector",
        is_secret: true,
        placeholder: "Clé API Trello",
    },
    SettingSpec {
        key: "TRELLO_TOKEN",
        label: "Trello Token",
        category: "connector",
        is_secret: true,
        placeholder: "ATTA...",
    },
    SettingSpec {
        key: "CLICKUP_API_TOKEN",
        label: "ClickUp Personal Token",
        category: "connector",
        is_secret: true,
        placeholder: "pk_...",
    },
    SettingSpec {
        key: "CLICKUP_LIST_ID",
        label: "ClickUp List ID",
        category: "connector",
        is_secret: false,
        placeholder: "901234567890",
    },
    SettingSpec {
        key: "GITHUB_TOKEN",
        label: "GitHub Personal Access Token",
        category: "connector",
        is_secret: true,
        placeholder: "ghp_... ou github_pat_...",
    },
    SettingSpec {
        key: "GITHUB_REPO",
        label: "Dépôt GitHub cible (owner/repo)",
        category: "connector",
        is_secret: false,
        placeholder: "nosleepman1/sunuarchi",
    },
    SettingSpec {
        key: "GITHUB_OAUTH_CLIENT_ID",
        label: "GitHub OAuth Client ID (Device Flow 1-clic)",
        category: "connector",
        is_secret: false,
        placeholder: "Ov23li...",
    },
    SettingSpec {
        key: "SLACK_WEBHOOK_URL",
        label: "Slack Incoming Webhook URL",
        category: "connector",
        is_secret: true,
        placeholder: "https://hooks.slack.com/services/...",
    },
    SettingSpec {
        key: "GMAIL_USER",
        label: "Adresse Gmail expéditrice",
        category: "connector",
        is_secret: false,
        placeholder: "equipe@gmail.com",
    },
    SettingSpec {
        key: "GMAIL_APP_PASSWORD",
        label: "Mot de passe d'application Gmail",
        category: "connector",
        is_secret: true,
        placeholder: "xxxx xxxx xxxx xxxx",
    },
];

/// Représentation sécurisée (jamais de secret en clair) d'une variable de configuration.
#[derive(Debug, Clone, Serialize)]
pub struct ApiSettingItem {
    /// Nom exact de la variable d'environnement (`DEEPSEEK_API_KEY`, `GITHUB_REPO`, etc.).
    pub key: String,
    /// Libellé lisible pour l'interface utilisateur.
    pub label: String,
    /// Catégorie fonctionnelle (`llm` ou `connector`).
    pub category: String,
    /// Indique si la valeur est sensible (masquée dans l'aperçu).
    pub is_secret: bool,
    /// Indique si la variable est actuellement renseignée.
    pub configured: bool,
    /// Valeur masquée pour les secrets (`sk-5••••3489`) ou valeur courante pour les champs non secrets.
    pub value_preview: String,
    /// Exemple de format attendu.
    pub placeholder: String,
}

/// Photographie complète de la configuration locale exposée à l'écran Paramètres.
#[derive(Debug, Clone, Serialize)]
pub struct SettingsSnapshot {
    /// Emplacement sur disque du fichier `.env` géré par l'application.
    pub env_path: String,
    /// Dossier utilisateur local (`sunuarchi.db`, `exports/`, `.env`).
    pub data_dir: String,
    /// Liste ordonnée des clés LLMs et connecteurs.
    pub items: Vec<ApiSettingItem>,
}

/// Retourne l'état actuel des clés API locales (secrets toujours masqués) et le chemin du `.env`.
#[tauri::command]
pub fn get_api_settings(state: State<'_, DesktopState>) -> SettingsSnapshot {
    build_snapshot(&state.env_path, &state.data_dir)
}

/// Sauvegarde les clés fournies dans le fichier `.env` local, supprime celles demandées dans
/// `clear_keys`, met à jour l'environnement du processus et recharge à chaud le routeur Multi-LLMs.
///
/// Les champs secrets transmis vides dans `updates` sont ignorés afin de ne jamais écraser
/// accidentellement une clé déjà enregistrée.
///
/// # Errors
/// Retourne une erreur si une clé est hors liste blanche, contient un retour à la ligne,
/// ou si l'écriture sur disque échoue.
#[tauri::command]
pub fn save_api_settings(
    state: State<'_, DesktopState>,
    updates: HashMap<String, String>,
    clear_keys: Option<Vec<String>>,
) -> Result<SettingsSnapshot, String> {
    let clears: HashSet<String> = clear_keys.unwrap_or_default().into_iter().collect();
    let validated = validate_updates(&updates, &clears)?;

    upsert_env_file(&state.env_path, &validated, &clears)?;

    for key in &clears {
        std::env::remove_var(key);
    }
    for (key, value) in &validated {
        std::env::set_var(key, value);
    }

    state.engine.reload_providers();
    Ok(build_snapshot(&state.env_path, &state.data_dir))
}

/// Teste en direct la connectivité d'un fournisseur LLM configuré sans exposer sa clé API.
#[tauri::command]
pub async fn test_llm_provider(kind: ProviderKind) -> ProviderTestResult {
    test_provider_connection(kind).await
}

/// Vérifie la disponibilité du serveur local Ollama et liste ses modèles déjà installés.
#[tauri::command]
pub async fn check_ollama_local() -> OllamaStatus {
    check_ollama_status().await
}

fn build_snapshot(env_path: &Path, data_dir: &Path) -> SettingsSnapshot {
    let items = SETTING_SPECS
        .iter()
        .map(|spec| {
            let current = std::env::var(spec.key)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty());
            let configured = current.is_some();
            let value_preview = match current {
                Some(val) if spec.is_secret => mask_secret(&val),
                Some(val) => val,
                None => String::new(),
            };
            ApiSettingItem {
                key: spec.key.to_string(),
                label: spec.label.to_string(),
                category: spec.category.to_string(),
                is_secret: spec.is_secret,
                configured,
                value_preview,
                placeholder: spec.placeholder.to_string(),
            }
        })
        .collect();

    SettingsSnapshot {
        env_path: env_path.to_string_lossy().to_string(),
        data_dir: data_dir.to_string_lossy().to_string(),
        items,
    }
}

/// Masque une chaîne secrète en ne conservant au maximum que les 4 premiers et 4 derniers caractères.
fn mask_secret(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() < 12 {
        return "••••••••".to_string();
    }
    let prefix: String = chars[..4].iter().collect();
    let suffix: String = chars[chars.len() - 4..].iter().collect();
    format!("{prefix}••••{suffix}")
}

fn find_spec(key: &str) -> Option<&'static SettingSpec> {
    SETTING_SPECS.iter().find(|spec| spec.key == key)
}

fn validate_updates(
    updates: &HashMap<String, String>,
    clears: &HashSet<String>,
) -> Result<HashMap<String, String>, String> {
    for key in clears {
        if find_spec(key).is_none() {
            return Err(format!("Clé de configuration non autorisée : {key}"));
        }
    }

    let mut clean = HashMap::new();
    for (key, raw_value) in updates {
        if find_spec(key).is_none() {
            return Err(format!("Clé de configuration non autorisée : {key}"));
        }
        if clears.contains(key) {
            continue;
        }
        if raw_value.contains('\n') || raw_value.contains('\r') || raw_value.contains('\0') {
            return Err(format!(
                "Valeur invalide pour {key} : retours à la ligne interdits."
            ));
        }
        let trimmed = raw_value.trim();
        if trimmed.is_empty() {
            continue;
        }
        clean.insert(key.clone(), trimmed.to_string());
    }
    Ok(clean)
}

/// Met à jour ou ajoute des paires `KEY=VALUE` dans un fichier `.env` sans perdre les commentaires
/// ni les variables existantes non concernées.
pub(crate) fn upsert_env_file(
    path: &Path,
    updates: &HashMap<String, String>,
    clears: &HashSet<String>,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Création du dossier de configuration impossible : {e}"))?;
    }

    let existing = std::fs::read_to_string(path).unwrap_or_else(|_| {
        "# SunuArchi — Configuration locale des clés API (jamais partagée)\n".to_string()
    });

    let mut handled: HashSet<String> = HashSet::new();
    let mut output_lines: Vec<String> = Vec::new();

    for line in existing.lines() {
        let trimmed = line.trim();
        if let Some((raw_key, _)) = trimmed.split_once('=') {
            let key = raw_key.trim();
            if !trimmed.starts_with('#') && find_spec(key).is_some() {
                if clears.contains(key) {
                    output_lines.push(format!("{key}="));
                    handled.insert(key.to_string());
                    continue;
                }
                if let Some(new_val) = updates.get(key) {
                    output_lines.push(format!("{key}={new_val}"));
                    handled.insert(key.to_string());
                    continue;
                }
            }
        }
        output_lines.push(line.to_string());
    }

    for spec in SETTING_SPECS {
        if handled.contains(spec.key) {
            continue;
        }
        if let Some(new_val) = updates.get(spec.key) {
            output_lines.push(format!("{}={new_val}", spec.key));
        }
    }

    let mut final_content = output_lines.join("\n");
    if !final_content.ends_with('\n') {
        final_content.push('\n');
    }

    let tmp_path = path.with_extension("env.tmp");
    std::fs::write(&tmp_path, final_content.as_bytes())
        .map_err(|e| format!("Écriture temporaire .env impossible : {e}"))?;

    if std::fs::rename(&tmp_path, path).is_err() {
        std::fs::write(path, final_content.as_bytes())
            .map_err(|e| format!("Sauvegarde .env impossible : {e}"))?;
        let _ = std::fs::remove_file(&tmp_path);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_secret_never_leaks_full_value() {
        assert_eq!(mask_secret("short"), "••••••••");
        assert_eq!(mask_secret("sk-1234567890abcdef"), "sk-1••••cdef");
        assert!(!mask_secret("sk-1234567890abcdef").contains("567890"));
    }

    #[test]
    fn rejects_disallowed_keys_and_newline_injection() {
        let mut bad_key = HashMap::new();
        bad_key.insert("PATH".to_string(), "/tmp/evil".to_string());
        assert!(validate_updates(&bad_key, &HashSet::new()).is_err());

        let mut bad_val = HashMap::new();
        bad_val.insert(
            "DEEPSEEK_API_KEY".to_string(),
            "sk-ok\nEVIL_VAR=1".to_string(),
        );
        assert!(validate_updates(&bad_val, &HashSet::new()).is_err());
    }

    #[test]
    fn upsert_env_file_preserves_unrelated_lines_and_updates_keys() {
        let dir = std::env::temp_dir().join("sunuarchi-settings-test-upsert");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let env_file = dir.join(".env");
        std::fs::write(
            &env_file,
            "# Custom comment\nCUSTOM_FLAG=keep_me\nDEEPSEEK_API_KEY=old_key\n",
        )
        .expect("seed .env");

        let mut updates = HashMap::new();
        updates.insert("DEEPSEEK_API_KEY".to_string(), "sk-new-secret".to_string());
        updates.insert(
            "GITHUB_REPO".to_string(),
            "nosleepman1/sunuarchi".to_string(),
        );

        upsert_env_file(&env_file, &updates, &HashSet::new()).expect("upsert");
        let saved = std::fs::read_to_string(&env_file).expect("read saved");
        assert!(saved.contains("# Custom comment"));
        assert!(saved.contains("CUSTOM_FLAG=keep_me"));
        assert!(saved.contains("DEEPSEEK_API_KEY=sk-new-secret"));
        assert!(saved.contains("GITHUB_REPO=nosleepman1/sunuarchi"));
        assert!(!saved.contains("old_key"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clear_keys_blanks_existing_entries() {
        let dir = std::env::temp_dir().join("sunuarchi-settings-test-clear");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let env_file = dir.join(".env");
        std::fs::write(&env_file, "GROQ_API_KEY=gsk_old_secret\n").expect("seed .env");

        let mut clears = HashSet::new();
        clears.insert("GROQ_API_KEY".to_string());
        upsert_env_file(&env_file, &HashMap::new(), &clears).expect("clear");

        let saved = std::fs::read_to_string(&env_file).expect("read saved");
        assert!(saved.contains("GROQ_API_KEY=\n"));
        assert!(!saved.contains("gsk_old_secret"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}

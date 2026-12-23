use thiserror::Error;

/// Erreurs typées de la bibliothèque `sunuarchi-core`.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Entrée invalide : {0}")]
    InvalidInput(String),

    #[error("Ressource introuvable : {0}")]
    NotFound(String),

    #[error("Demande hors-sujet (Génie Logiciel uniquement) : {0}")]
    OutOfScope(String),

    #[error("Erreur de configuration : {0}")]
    Config(String),

    #[error("Erreur base de données SQLite : {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Erreur de sérialisation JSON : {0}")]
    Json(#[from] serde_json::Error),

    #[error("Erreur HTTP / réseau : {0}")]
    Http(#[from] reqwest::Error),

    #[error("Erreur d'entrée/sortie fichier : {0}")]
    Io(#[from] std::io::Error),

    #[error("Aucun fournisseur LLM n'a pu répondre : {0}")]
    AllProvidersFailed(String),

    #[error("Erreur du modèle LLM ({provider}) : {message}")]
    LlmProvider { provider: String, message: String },

    #[error("Erreur de validation SQL après {attempts} tentatives : {last_error}")]
    SqlValidationFailed { attempts: u32, last_error: String },

    #[error("Erreur connecteur ({connector}) : {message}")]
    Connector { connector: String, message: String },
}

pub type CoreResult<T> = Result<T, CoreError>;

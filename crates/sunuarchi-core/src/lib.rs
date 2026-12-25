//! `sunuarchi-core` — Cœur métier 100 % Rust de SunuArchi.
//!
//! Architecture découplée :
//! - `model` : contrat JSON unique (`ProjectModel`) partagé par tous les générateurs.
//! - `prompt_loader` : charge dynamiquement `prompts/*.md` et `knowledge/*.md`.
//! - `storage` : base SQLite locale persistante (`sunuarchi.db`) + sandbox SQLite `:memory:`.
//! - `diagrams` : générateurs déterministes (SQL, MCD Merise SVG, Mermaid, PlantUML, StarUML `.mdj`).
//! - `llm` : routeur Multi-LLMs (Groq, DeepSeek, Gemini, Claude, OpenAI, Ollama) + Whisper.
//! - `agents` : orchestration des 4 agents spécialisés + estimation déterministe FCFA.
//! - `connectors` : intégrations Trello, ClickUp, GitHub Issues, Slack, Gmail (Human-in-the-Loop + Dry-Run).

pub mod agents;
pub mod connectors;
pub mod diagrams;
pub mod error;
pub mod llm;
pub mod model;
pub mod prompt_loader;
pub mod storage;

pub use agents::{enrich_sprints_and_endpoints, estimate_project_fcfa, SunuArchiEngine};
pub use connectors::{
    connectors_status, execute_sync, ConnectorStatus, SyncOutcome, SyncRequest, SyncTarget,
};
pub use diagrams::generate_all_artifacts;
pub use error::{CoreError, CoreResult};
pub use llm::{
    check_ollama_status, sanitize_audio_filename, test_provider_connection, transcribe_audio_bytes,
    LlmBackend, LlmRequest, LlmResponse, MultiLlmRouter, OllamaStatus, ProviderConfig,
    ProviderInfo, ProviderKind, ProviderTestResult, MAX_AUDIO_BYTES,
};
pub use model::{
    Actor, AgentStepLog, AnalysisBundle, ApiEndpoint, Association, Attribute, Cardinality,
    CostEstimateFcfa, CostLine, Entity, GeneratedArtifacts, Priority, ProjectModel, SequenceStep,
    Sprint, SprintTask, SqlValidationReport, UseCase,
};
pub use prompt_loader::PromptLoader;
pub use storage::{
    validate_sql_in_sandbox, ArtifactRecord, LocalStore, MessageRecord, ProjectRecord,
    SessionRecord, TaskRecord,
};

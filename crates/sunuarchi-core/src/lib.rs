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
pub mod pdf_export;
pub mod prompt_loader;
pub mod remote;
pub mod storage;
pub mod workspace_fs;

pub use agents::{
    assign_team_to_backlog, build_pruned_project_context, build_tech_architecture_for_model,
    compose_enriched_brief, enrich_sprints_and_endpoints, estimate_project_fcfa,
    run_tech_architect, ActiveRunSnapshot, DiscoveryAnswer, DiscoveryOption, DiscoveryQuestion,
    DiscoveryRound, PrunedProjectContext, RunMode, StreamEvent, SunuArchiEngine,
};
pub use connectors::{
    connectors_status, execute_sync, ConnectorStatus, SyncOutcome, SyncRequest, SyncTarget,
};
pub use diagrams::{
    generate_all_artifacts, generate_ready_to_code_pack, write_ready_to_code_pack, ReadyToCodeFile,
    ReadyToCodePack,
};
pub use error::{CoreError, CoreResult};
pub use llm::{
    check_ollama_status, sanitize_audio_filename, test_provider_connection, transcribe_audio_bytes,
    LlmBackend, LlmRequest, LlmResponse, MultiLlmRouter, OllamaStatus, ProviderConfig,
    ProviderInfo, ProviderKind, ProviderTestResult, MAX_AUDIO_BYTES,
};
pub use model::{
    Actor, AgentStepLog, AnalysisBundle, ApiEndpoint, ArchitectureDecisionRecord, Association,
    Attribute, Cardinality, CostEstimateFcfa, CostLine, Entity, GeneratedArtifacts,
    InfraHostingEstimate, Priority, ProjectModel, SequenceStep, Sprint, SprintTask,
    SqlValidationReport, TeamMember, TechArchitecture, TechLayerChoice, UseCase,
};
pub use pdf_export::{
    find_headless_browser, generate_native_pdf_file, open_path_in_os, sanitize_pdf_stem,
    NativePdfResult,
};
pub use prompt_loader::PromptLoader;
pub use remote::{
    constant_time_eq, detect_lan_ipv4, extract_trycloudflare_url, render_qr_svg, RemoteController,
    RemoteStatus,
};
pub use storage::{
    validate_sql_in_sandbox, ArtifactRecord, LocalStore, MessageRecord, ProjectRecord,
    SessionRecord, TaskRecord,
};
pub use workspace_fs::{
    browse_directories, create_workspace_folder, default_projects_root,
    materialize_project_workspace, validate_safe_workspace_path, BrowseDirectoryResult,
    DirectoryEntry, MaterializeWorkspaceResult,
};

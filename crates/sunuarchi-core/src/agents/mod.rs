pub mod backlog_architect;
pub mod context_graph;
pub mod db_engineer;
pub mod deep_architect;
pub mod discovery;
pub mod json_extract;
pub mod ops_manager;
pub mod orchestrator;
pub mod stream;
pub mod tech_architect;

pub use backlog_architect::{assign_team_to_backlog, normalize_backlog};
pub use context_graph::{build_pruned_project_context, PrunedProjectContext};
pub use deep_architect::{classify_brief_complexity, ComplexityTier};
pub use discovery::{
    compose_enriched_brief, run_discovery_round, DiscoveryAnswer, DiscoveryOption,
    DiscoveryQuestion, DiscoveryRound,
};
pub use ops_manager::{enrich_sprints_and_endpoints, estimate_project_fcfa};
pub use orchestrator::SunuArchiEngine;
pub use stream::{ActiveRunSnapshot, RunMode, StreamEvent};
pub use tech_architect::{build_tech_architecture_for_model, run_tech_architect};

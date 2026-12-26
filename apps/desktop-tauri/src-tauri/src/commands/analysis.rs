//! Commandes IPC d'analyse multi-agents, de cadrage interactif (Discovery) et d'assignation d'équipe.

use std::collections::HashMap;

use sunuarchi_core::{
    AnalysisBundle, DiscoveryAnswer, DiscoveryRound, ProviderKind, TeamMember,
};
use tauri::State;

use crate::state::DesktopState;

/// Exécute un tour de cadrage interactif (style Claude Code) : retourne 3 à 5 questions
/// structurées avec option recommandée, alternatives et champ libre avant génération complète.
///
/// # Errors
/// Retourne un message lisible si le besoin est trop court ou si les fournisseurs IA échouent.
#[tauri::command]
pub async fn discover_requirements(
    state: State<'_, DesktopState>,
    need: String,
    previous_answers: Option<Vec<DiscoveryAnswer>>,
    preferred_provider: Option<ProviderKind>,
) -> Result<DiscoveryRound, String> {
    let answers = previous_answers.unwrap_or_default();
    state
        .engine
        .discover_requirements(&need, &answers, preferred_provider)
        .await
        .map_err(|err| err.to_string())
}

/// Lance la chaîne complète des agents SunuArchi (Deep Architect Multi-Passes + Backlog Pro
/// + Sandbox SQLite + chiffrage FCFA) avec équipe projet optionnelle pour auto-assignation email.
///
/// # Errors
/// Retourne un message d'erreur lisible si l'entrée est invalide, hors-sujet ou si tous les LLMs échouent.
#[tauri::command]
pub async fn analyze_need(
    state: State<'_, DesktopState>,
    need: String,
    preferred_provider: Option<ProviderKind>,
    team_members: Option<Vec<TeamMember>>,
) -> Result<AnalysisBundle, String> {
    let roster = team_members.unwrap_or_default();
    state
        .engine
        .run_analysis_with_team(&need, preferred_provider, "desktop", &roster)
        .await
        .map_err(|err| err.to_string())
}

/// Fait évoluer de manière itérative un projet existant à partir d'une consigne de modification,
/// revalide SQLite et incrémente la version locale.
///
/// # Errors
/// Retourne un message lisible si le projet est introuvable, la consigne invalide ou les LLMs indisponibles.
#[tauri::command]
pub async fn refine_project(
    state: State<'_, DesktopState>,
    project_id: String,
    instruction: String,
    preferred_provider: Option<ProviderKind>,
) -> Result<AnalysisBundle, String> {
    state
        .engine
        .refine_project(&project_id, &instruction, preferred_provider)
        .await
        .map_err(|err| err.to_string())
}

/// Met à jour le roster d'équipe d'un projet, réassigne les tickets par rôle/email (avec
/// surcharges manuelles optionnelles `ticket_key -> email`) et sauvegarde la nouvelle version.
///
/// # Errors
/// Retourne un message lisible si le projet est introuvable ou si la persistance SQLite échoue.
#[tauri::command]
pub async fn assign_team_to_project(
    state: State<'_, DesktopState>,
    project_id: String,
    team_members: Vec<TeamMember>,
    manual_overrides: Option<HashMap<String, String>>,
    auto_assign: Option<bool>,
) -> Result<AnalysisBundle, String> {
    let overrides = manual_overrides.unwrap_or_default();
    state
        .engine
        .assign_team_to_project(
            &project_id,
            team_members,
            &overrides,
            auto_assign.unwrap_or(true),
        )
        .map_err(|err| err.to_string())
}

/// Exécute l'**Agent 05 (Architecte Technique & Cloud)** sur un projet existant pour générer
/// ou adapter son architecture logicielle, sa stack (Front/Back/BDD/Redis/Cloud), ses ADR et
/// son diagramme système Mermaid selon une préférence de stack optionnelle.
///
/// # Errors
/// Retourne un message lisible si le projet est introuvable ou si les fournisseurs IA échouent.
#[tauri::command]
pub async fn generate_tech_architecture(
    state: State<'_, DesktopState>,
    project_id: String,
    stack_preference: Option<String>,
    preferred_provider: Option<ProviderKind>,
) -> Result<AnalysisBundle, String> {
    state
        .engine
        .generate_tech_architecture(
            &project_id,
            stack_preference.as_deref(),
            preferred_provider,
        )
        .await
        .map_err(|err| err.to_string())
}

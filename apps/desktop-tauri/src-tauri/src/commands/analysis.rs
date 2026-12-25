//! Commande IPC d'analyse complète par l'équipe des 4 agents IA.

use sunuarchi_core::{AnalysisBundle, ProviderKind};
use tauri::State;

use crate::state::DesktopState;

/// Lance la chaîne complète des 4 agents SunuArchi sur un besoin Génie Logiciel :
///
/// 1. **Orchestrateur** : filtre hors-sujet et clarifie le besoin.
/// 2. **Architecte GL** : produit le modèle JSON unique et tous les diagrammes.
/// 3. **Ingénieur BDD** : exécute le SQL dans SQLite `:memory:` et auto-corrige si nécessaire.
/// 4. **Gestion & Ops** : génère les sprints Agile et le devis déterministe en FCFA.
///
/// # Arguments
/// * `need` - Description libre du projet logiciel (texte ou transcription vocale).
/// * `preferred_provider` - Fournisseur LLM souhaité (`groq`, `deepseek`, `gemini`, `claude`, `openai`, `ollama`).
///
/// # Errors
/// Retourne un message d'erreur lisible si l'entrée est invalide, hors-sujet ou si tous les LLMs échouent.
#[tauri::command]
pub async fn analyze_need(
    state: State<'_, DesktopState>,
    need: String,
    preferred_provider: Option<ProviderKind>,
) -> Result<AnalysisBundle, String> {
    state
        .engine
        .run_analysis(&need, preferred_provider)
        .await
        .map_err(|err| err.to_string())
}

/// Fait évoluer de manière itérative un projet existant à partir d'une consigne de modification
/// (ex. « Ajoute une entité Livreur avec suivi GPS »), revalide SQLite et incrémente la version.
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

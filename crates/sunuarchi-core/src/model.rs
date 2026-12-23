use serde::{Deserialize, Serialize};

/// Cardinalité Merise académique normalisée (`0,1`, `1,1`, `0,n`, `1,n`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cardinality {
    #[serde(rename = "0,1")]
    ZeroOrOne,
    #[serde(rename = "1,1")]
    OneOnly,
    #[serde(rename = "0,n", alias = "0,N", alias = "0..*")]
    ZeroOrMany,
    #[serde(rename = "1,n", alias = "1,N", alias = "1..*")]
    OneOrMany,
}

impl Cardinality {
    pub fn as_merise(&self) -> &'static str {
        match self {
            Self::ZeroOrOne => "0,1",
            Self::OneOnly => "1,1",
            Self::ZeroOrMany => "0,n",
            Self::OneOrMany => "1,n",
        }
    }

    pub fn is_many(&self) -> bool {
        matches!(self, Self::ZeroOrMany | Self::OneOrMany)
    }

    pub fn as_uml(&self) -> &'static str {
        match self {
            Self::ZeroOrOne => "0..1",
            Self::OneOnly => "1",
            Self::ZeroOrMany => "0..*",
            Self::OneOrMany => "1..*",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    P0,
    P1,
    P2,
}

impl Priority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::P0 => "P0",
            Self::P1 => "P1",
            Self::P2 => "P2",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    pub name: String,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UseCase {
    pub id: String,
    pub actor: String,
    pub title: String,
    #[serde(default)]
    pub includes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attribute {
    pub name: String,
    pub data_type: String,
    #[serde(default)]
    pub primary_key: bool,
    #[serde(default)]
    pub nullable: bool,
    #[serde(default)]
    pub unique: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub attributes: Vec<Attribute>,
    #[serde(default)]
    pub methods: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Association {
    pub name: String,
    pub from_entity: String,
    pub from_card: Cardinality,
    pub to_entity: String,
    pub to_card: Cardinality,
    #[serde(default)]
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SequenceStep {
    pub from: String,
    pub to: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiEndpoint {
    pub method: String,
    pub path: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SprintTask {
    pub title: String,
    pub user_story: String,
    pub priority: Priority,
    pub hours: u32,
    pub role: String,
    #[serde(default)]
    pub acceptance_criteria: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sprint {
    pub number: u32,
    pub goal: String,
    pub tasks: Vec<SprintTask>,
}

/// Source de vérité unique produite par l'Agent Architecte GL.
/// Tous les diagrammes (Merise, UML, PlantUML, StarUML), le SQL et les Sprints en découlent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectModel {
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub domain: String,
    #[serde(default)]
    pub local_payments: Vec<String>,
    #[serde(default)]
    pub actors: Vec<Actor>,
    #[serde(default)]
    pub use_cases: Vec<UseCase>,
    pub entities: Vec<Entity>,
    #[serde(default)]
    pub associations: Vec<Association>,
    #[serde(default)]
    pub sequence_flows: Vec<SequenceStep>,
    #[serde(default)]
    pub api_endpoints: Vec<ApiEndpoint>,
    #[serde(default)]
    pub sprints: Vec<Sprint>,
    #[serde(default)]
    pub clarification_questions: Vec<String>,
}

/// Estimation budgétaire déterministe calculée en Rust pur (zéro hallucination LLM).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostEstimateFcfa {
    pub total_hours: u32,
    pub total_days: u32,
    pub min_fcfa: u64,
    pub max_fcfa: u64,
    pub breakdown: Vec<CostLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostLine {
    pub label: String,
    pub hours: u32,
    pub amount_fcfa: u64,
}

/// Rapport d'exécution réelle du script SQL dans la sandbox SQLite `:memory:`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SqlValidationReport {
    pub valid: bool,
    pub attempts: u32,
    pub tables_created: Vec<String>,
    pub rows_inserted: usize,
    pub sample_checks_passed: usize,
    pub errors: Vec<String>,
}

/// Ensemble complet des artefacts générés de manière déterministe depuis `ProjectModel`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedArtifacts {
    pub sql_ddl: String,
    pub sql_seed: String,
    pub merise_mcd_svg: String,
    pub mermaid_class: String,
    pub mermaid_er: String,
    pub mermaid_sequence: String,
    pub mermaid_activity: String,
    pub plantuml: String,
    pub staruml_mdj: String,
}

/// Trace d'exécution d'un agent ou outil (affichée en direct et sauvegardée dans `tool_logs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentStepLog {
    pub agent: String,
    pub tool: String,
    pub status: String,
    pub duration_ms: u64,
    pub detail: String,
}

/// Résultat global renvoyé par la pipeline complète de SunuArchi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisBundle {
    pub project_id: String,
    pub session_id: String,
    pub provider_used: String,
    pub model: ProjectModel,
    pub artifacts: GeneratedArtifacts,
    pub sql_report: SqlValidationReport,
    pub estimate: CostEstimateFcfa,
    pub step_logs: Vec<AgentStepLog>,
}

/// Nettoie un identifiant pour SQL / Mermaid / PlantUML (ASCII snake_case sûr).
pub fn sanitize_ident(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let mapped = match ch {
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => 'a',
            'î' | 'ï' | 'Î' | 'Ï' => 'i',
            'ô' | 'ö' | 'Ô' | 'Ö' => 'o',
            'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase(),
            _ => '_',
        };
        if mapped == '_' && out.ends_with('_') {
            continue;
        }
        out.push(mapped);
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "item".to_string()
    } else if trimmed.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("t_{trimmed}")
    } else {
        trimmed.to_string()
    }
}

/// Formate un identifiant en PascalCase propre pour les classes UML / StarUML.
pub fn to_pascal_case(raw: &str) -> String {
    sanitize_ident(raw)
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_french_identifiers_safely() {
        assert_eq!(sanitize_ident("Crédit Client (FCFA)"), "credit_client_fcfa");
        assert_eq!(sanitize_ident("123 Commande"), "t_123_commande");
        assert_eq!(to_pascal_case("paiement wave"), "PaiementWave");
    }

    #[test]
    fn cardinality_merise_and_uml_mapping() {
        assert_eq!(Cardinality::ZeroOrMany.as_merise(), "0,n");
        assert_eq!(Cardinality::ZeroOrMany.as_uml(), "0..*");
        assert!(Cardinality::OneOrMany.is_many());
        assert!(!Cardinality::OneOnly.is_many());
    }

    #[test]
    fn deserializes_project_model_json_roundtrip() {
        let json = r#"{
            "name": "BoutikDakar",
            "summary": "Gestion de boutique avec crédit client et Wave",
            "domain": "Commerce",
            "local_payments": ["Wave", "Espèces"],
            "actors": [{"name": "Gérant", "role": "Gère les ventes et le stock"}],
            "use_cases": [{"id": "UC1", "actor": "Gérant", "title": "Enregistrer une vente"}],
            "entities": [
                {
                    "name": "Client",
                    "attributes": [
                        {"name": "id_client", "data_type": "INT", "primary_key": true},
                        {"name": "nom", "data_type": "VARCHAR(100)"}
                    ]
                }
            ],
            "associations": [],
            "sprints": []
        }"#;

        let model: ProjectModel = serde_json::from_str(json).expect("valid ProjectModel JSON");
        assert_eq!(model.name, "BoutikDakar");
        assert_eq!(model.entities.len(), 1);
        assert!(model.entities[0].attributes[0].primary_key);
    }
}

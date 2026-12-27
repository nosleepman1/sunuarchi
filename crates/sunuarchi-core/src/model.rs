use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Cardinalité Merise académique normalisée (`0,1`, `1,1`, `0,n`, `1,n`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cardinality {
    #[serde(rename = "0,1", alias = "0..1")]
    ZeroOrOne,
    #[serde(rename = "1,1", alias = "1", alias = "1..1")]
    OneOnly,
    #[serde(
        rename = "0,n",
        alias = "0,N",
        alias = "0..*",
        alias = "0..n",
        alias = "0..N",
        alias = "*"
    )]
    ZeroOrMany,
    #[serde(
        rename = "1,n",
        alias = "1,N",
        alias = "1..*",
        alias = "1..n",
        alias = "1..N",
        alias = "n",
        alias = "N"
    )]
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

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Priority {
    #[serde(alias = "p0", alias = "urgent", alias = "URGENT")]
    P0,
    #[default]
    #[serde(alias = "p1", alias = "high", alias = "HIGH")]
    P1,
    #[serde(
        alias = "p2",
        alias = "normal",
        alias = "NORMAL",
        alias = "medium",
        alias = "MEDIUM",
        alias = "low",
        alias = "LOW"
    )]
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
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UseCase {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub actor: String,
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub title: String,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub includes: Vec<String>,
}

fn default_data_type() -> String {
    "VARCHAR(255)".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attribute {
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub name: String,
    #[serde(
        default = "default_data_type",
        alias = "type",
        deserialize_with = "deserialize_string_lenient"
    )]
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
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub description: String,
    #[serde(default)]
    pub attributes: Vec<Attribute>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub methods: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Association {
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub name: String,
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub from_entity: String,
    pub from_card: Cardinality,
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub to_entity: String,
    pub to_card: Cardinality,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SequenceStep {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub from: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub to: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiEndpoint {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub method: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub path: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub summary: String,
}

/// Choix technologique justifié pour une couche précise (Frontend, Backend, BDD, Cache, etc.).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechLayerChoice {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub layer: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub technology: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub purpose: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub justification: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub rejected_alternative: String,
    #[serde(default)]
    pub optional: bool,
}

/// Architecture Decision Record (ADR) au standard d'ingénierie logicielle.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureDecisionRecord {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub title: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub decision: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub rationale: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub trade_off: String,
}

/// Palier d'estimation budgétaire d'hébergement cloud / VPS mensuel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfraHostingEstimate {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub environment: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub provider_stack: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub monthly_usd: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub monthly_fcfa: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub notes: String,
}

/// Blueprint complet d'architecture technique, stack, cache, sécurité, ADR et infrastructure
/// produit par l'Agent 05 (Architecte Technique & Cloud).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechArchitecture {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub architecture_style: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub architecture_rationale: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub code_organization: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub folder_tree: String,
    #[serde(default)]
    pub layers: Vec<TechLayerChoice>,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub caching_strategy: String,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub security_controls: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub scalability_notes: Vec<String>,
    #[serde(default)]
    pub adrs: Vec<ArchitectureDecisionRecord>,
    #[serde(default)]
    pub hosting_estimates: Vec<InfraHostingEstimate>,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub architecture_mermaid: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMember {
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub name: String,
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub email: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub role: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SprintTask {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub key: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub epic: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub task_type: String,
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub title: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub user_story: String,
    #[serde(default)]
    pub priority: Priority,
    #[serde(
        default = "default_hours",
        deserialize_with = "deserialize_u32_lenient"
    )]
    pub hours: u32,
    #[serde(default, deserialize_with = "deserialize_u32_zero_lenient")]
    pub story_points: u32,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub role: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub assignee_email: String,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub subtasks: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub dependencies: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub acceptance_criteria: Vec<String>,
}

fn default_hours() -> u32 {
    4
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sprint {
    #[serde(
        default = "default_sprint_num",
        deserialize_with = "deserialize_u32_lenient"
    )]
    pub number: u32,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub goal: String,
    #[serde(default)]
    pub tasks: Vec<SprintTask>,
}

fn default_sprint_num() -> u32 {
    1
}

/// Source de vérité unique produite par l'Agent Architecte GL.
/// Tous les diagrammes (Merise, UML, PlantUML, StarUML), le SQL et les Sprints en découlent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectModel {
    #[serde(deserialize_with = "deserialize_string_lenient")]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub summary: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub domain: String,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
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
    pub team_members: Vec<TeamMember>,
    #[serde(default)]
    pub tech_architecture: Option<TechArchitecture>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub clarification_questions: Vec<String>,
}

/// Estimation budgétaire déterministe calculée en Rust pur (zéro hallucination LLM).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostEstimateFcfa {
    pub total_hours: u32,
    pub total_days: u32,
    #[serde(default = "default_one_u32")]
    pub team_size: u32,
    #[serde(default = "default_one_u32")]
    pub estimated_weeks: u32,
    pub min_fcfa: u64,
    pub max_fcfa: u64,
    pub breakdown: Vec<CostLine>,
}

fn default_one_u32() -> u32 {
    1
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

/// Convertit n'importe quelle valeur JSON produite par un LLM (chaîne, nombre, booléen ou objet
/// `{ "name": "quantite", "type": "INT" }`) en chaîne de caractères exploitable.
fn json_value_to_string(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Null => None,
        serde_json::Value::String(s) => {
            let t = s.trim();
            (!t.is_empty()).then(|| t.to_string())
        }
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Bool(b) => Some(b.to_string()),
        serde_json::Value::Object(map) => {
            const PREFERRED_KEYS: &[&str] = &[
                "name",
                "title",
                "label",
                "text",
                "question",
                "criteria",
                "criterion",
                "description",
                "summary",
                "id",
                "value",
            ];
            for key in PREFERRED_KEYS {
                if let Some(val) = map.get(*key).and_then(json_value_to_string) {
                    return Some(val);
                }
            }
            for val in map.values() {
                if let Some(s) = json_value_to_string(val) {
                    return Some(s);
                }
            }
            None
        }
        serde_json::Value::Array(arr) => {
            let joined: Vec<String> = arr.iter().filter_map(json_value_to_string).collect();
            (!joined.is_empty()).then(|| joined.join(", "))
        }
    }
}

pub(crate) fn deserialize_string_lenient<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    Ok(json_value_to_string(&val).unwrap_or_default())
}

pub(crate) fn deserialize_string_or_vec<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    struct StringOrVecVisitor;

    impl<'de> Visitor<'de> for StringOrVecVisitor {
        type Value = Vec<String>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("null, a string, an object, or a sequence of strings/objects")
        }

        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(Vec::new())
        }

        fn visit_none<E>(self) -> Result<Self::Value, E> {
            Ok(Vec::new())
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
            let trimmed = v.trim();
            if trimmed.is_empty() {
                Ok(Vec::new())
            } else {
                Ok(vec![trimmed.to_string()])
            }
        }

        fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
            self.visit_str(&v)
        }

        fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
        where
            A: de::MapAccess<'de>,
        {
            let val = serde_json::Value::deserialize(de::value::MapAccessDeserializer::new(map))?;
            Ok(json_value_to_string(&val).into_iter().collect())
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let mut items = Vec::new();
            while let Some(elem) = seq.next_element::<serde_json::Value>()? {
                if let Some(s) = json_value_to_string(&elem) {
                    items.push(s);
                }
            }
            Ok(items)
        }
    }

    deserializer.deserialize_any(StringOrVecVisitor)
}

fn deserialize_u32_zero_lenient<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    let parsed = match val {
        serde_json::Value::Null => 0,
        serde_json::Value::Number(n) => n
            .as_u64()
            .or_else(|| n.as_f64().map(|f| f.round().max(0.0) as u64))
            .unwrap_or(0)
            .min(u64::from(u32::MAX)) as u32,
        serde_json::Value::String(s) => s
            .trim()
            .trim_end_matches(['p', 'P', 't', 'T', 's', 'S', 'h', 'H'])
            .trim()
            .parse::<f64>()
            .map(|f| f.round().clamp(0.0, f64::from(u32::MAX)) as u32)
            .unwrap_or(0),
        _ => 0,
    };
    Ok(parsed)
}

fn deserialize_u32_lenient<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    struct LenientU32Visitor;

    impl Visitor<'_> for LenientU32Visitor {
        type Value = u32;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an integer, a float, or a numeric string")
        }

        fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
            Ok(v.clamp(1, u64::from(u32::MAX)) as u32)
        }

        fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
            Ok(v.clamp(1, i64::from(u32::MAX)) as u32)
        }

        fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E> {
            if !v.is_finite() {
                return Ok(1);
            }
            Ok(v.round().clamp(1.0, f64::from(u32::MAX)) as u32)
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            let cleaned = v.trim().trim_end_matches(['h', 'H']).trim();
            let parsed = cleaned
                .parse::<f64>()
                .map_err(|_| E::custom(format!("valeur numérique invalide : {v}")))?;
            self.visit_f64(parsed)
        }
    }

    deserializer.deserialize_any(LenientU32Visitor)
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

    #[test]
    fn deserializes_lenient_deepseek_payload_with_string_criteria_and_float_hours() {
        let json = r#"{
            "name": "DeepSeekTaxiSN",
            "summary": "Réservation de taxis à Dakar",
            "domain": "Transport",
            "local_payments": "Wave",
            "actors": [{"name": "Passager", "role": "Commande un trajet"}],
            "use_cases": [{"id": "UC1", "actor": "Passager", "title": "Réserver", "includes": "Authentification"}],
            "entities": [
                {
                    "name": "Course",
                    "attributes": [{"name": "id_course", "data_type": "INT", "primary_key": true}],
                    "methods": "calculerTarif()"
                },
                {
                    "name": "Chauffeur",
                    "attributes": [{"name": "id_chauffeur", "data_type": "INT", "primary_key": true}],
                    "methods": null
                }
            ],
            "associations": [
                {
                    "name": "Assurer",
                    "from_entity": "Chauffeur",
                    "from_card": "0..n",
                    "to_entity": "Course",
                    "to_card": "1",
                    "attributes": "date_prise_en_charge"
                }
            ],
            "sprints": [
                {
                    "number": "1",
                    "goal": "MVP Réservation",
                    "tasks": [
                        {
                            "title": "API réservation",
                            "user_story": "En tant que passager...",
                            "priority": "urgent",
                            "hours": 4.6,
                            "role": "Backend",
                            "acceptance_criteria": "Retourne 201 Created avec numéro de course"
                        },
                        {
                            "title": "Badge statut",
                            "user_story": "En tant que chauffeur...",
                            "priority": "medium",
                            "hours": 0.2,
                            "role": "Frontend",
                            "acceptance_criteria": null
                        }
                    ]
                }
            ],
            "clarification_questions": null
        }"#;

        let model: ProjectModel =
            serde_json::from_str(json).expect("lenient DeepSeek payload must deserialize");
        assert_eq!(model.local_payments, vec!["Wave"]);
        assert_eq!(model.use_cases[0].includes, vec!["Authentification"]);
        assert_eq!(model.entities[0].methods, vec!["calculerTarif()"]);
        assert!(model.entities[1].methods.is_empty());
        assert_eq!(model.associations[0].from_card, Cardinality::ZeroOrMany);
        assert_eq!(model.associations[0].to_card, Cardinality::OneOnly);
        assert_eq!(
            model.associations[0].attributes,
            vec!["date_prise_en_charge"]
        );
        assert_eq!(model.sprints[0].number, 1);
        assert_eq!(model.sprints[0].tasks[0].priority, Priority::P0);
        assert_eq!(model.sprints[0].tasks[0].hours, 5);
        assert_eq!(
            model.sprints[0].tasks[0].acceptance_criteria,
            vec!["Retourne 201 Created avec numéro de course"]
        );
        assert_eq!(model.sprints[0].tasks[1].priority, Priority::P2);
        assert_eq!(model.sprints[0].tasks[1].hours, 1);
        assert!(model.sprints[0].tasks[1].acceptance_criteria.is_empty());
        assert!(model.clarification_questions.is_empty());
    }

    #[test]
    fn deserializes_groq_objects_inside_string_arrays_and_map_fields() {
        let json = r#"{
            "name": "SunuMarket",
            "summary": {"text": "Marketplace multi-vendeurs au Sénégal"},
            "domain": "E-commerce",
            "local_payments": [{"name": "Wave"}, {"label": "Orange Money"}],
            "entities": [
                {
                    "name": "Commande",
                    "attributes": [
                        {"name": "id", "type": "INTEGER", "primary_key": true}
                    ],
                    "methods": [{"name": "calculerTotal()", "returns": "DECIMAL"}]
                },
                {
                    "name": "Produit",
                    "attributes": [
                        {"name": "id", "data_type": "INTEGER", "primary_key": true}
                    ]
                }
            ],
            "associations": [
                {
                    "name": "Contenir",
                    "from_entity": "Commande",
                    "from_card": "1,n",
                    "to_entity": "Produit",
                    "to_card": "0,n",
                    "attributes": [
                        {"name": "quantite", "data_type": "INTEGER"},
                        {"name": "prix_unitaire", "data_type": "DECIMAL"}
                    ]
                }
            ],
            "sprints": [
                {
                    "number": 1,
                    "goal": "Catalogue",
                    "tasks": [
                        {
                            "title": "Fiche produit",
                            "acceptance_criteria": [{"criteria": "Affiche le prix en FCFA"}]
                        }
                    ]
                }
            ],
            "clarification_questions": [{"question": "Quel taux de commission vendeur ?"}]
        }"#;

        let model: ProjectModel =
            serde_json::from_str(json).expect("Groq map-in-string payload must deserialize");
        assert_eq!(model.summary, "Marketplace multi-vendeurs au Sénégal");
        assert_eq!(model.local_payments, vec!["Wave", "Orange Money"]);
        assert_eq!(model.entities[0].attributes[0].data_type, "INTEGER");
        assert_eq!(model.entities[0].methods, vec!["calculerTotal()"]);
        assert_eq!(
            model.associations[0].attributes,
            vec!["quantite", "prix_unitaire"]
        );
        assert_eq!(
            model.sprints[0].tasks[0].acceptance_criteria,
            vec!["Affiche le prix en FCFA"]
        );
        assert_eq!(
            model.clarification_questions,
            vec!["Quel taux de commission vendeur ?"]
        );
    }
}

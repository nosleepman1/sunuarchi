//! **Agent 05 — Architecte Technique, Stack & Cloud** de SunuArchi.
//!
//! Produit un blueprint d'architecture logicielle et d'infrastructure proportionné à la complexité
//! réelle du projet (sans sur-ingénierie) : style architectural, matrice stack par couche
//! (Frontend, Backend, BDD, Cache Redis, Temps réel/Queues, Stockage Médias, Auth/Sécurité, CI/CD),
//! arborescence de code, ADR (Architecture Decision Records), budget d'hébergement mensuel et
//! diagramme d'architecture système Mermaid vérifié.

use crate::agents::deep_architect::{classify_brief_complexity, select_reasoning_provider, ComplexityTier};
use crate::agents::json_extract::extract_json_object;
use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmBackend, LlmRequest, ProviderKind};
use crate::model::{
    sanitize_ident, ArchitectureDecisionRecord, Entity, InfraHostingEstimate, ProjectModel,
    TechArchitecture, TechLayerChoice,
};

/// Exécute l'**Agent 05 (Architecte Technique & Cloud)** sur un cahier des charges et ses
/// entités validées, avec une préférence de stack optionnelle (ex. `"Laravel + Vue"`, `"Next.js + NestJS"`).
#[allow(clippy::too_many_arguments)]
pub async fn run_tech_architect(
    llm: &dyn LlmBackend,
    brief: &str,
    project_name: &str,
    domain: &str,
    entities: &[Entity],
    local_payments: &[String],
    tier: ComplexityTier,
    stack_preference: Option<&str>,
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<TechArchitecture> {
    let provider = select_reasoning_provider(llm, preferred_provider);
    let entity_names: Vec<String> = entities.iter().map(|e| e.name.clone()).collect();
    let pref_clause = stack_preference
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|pref| {
            format!(
                "PRÉFÉRENCE DE STACK EXPRIMÉE PAR L'UTILISATEUR (À RESPECTER PRIORITAIREMENT) : {pref}\n"
            )
        })
        .unwrap_or_default();

    let tier_guidance = match tier {
        ComplexityTier::Simple => {
            "Projet STANDARD (5–8 entités) : privilégie un Monolithe Modulaire simple et rapide à livrer. \
             ÉVITE toute sur-ingénierie (pas de Kafka, pas de Kubernetes, pas de Redis si non justifié)."
        }
        ComplexityTier::Medium => {
            "Projet INTERMÉDIAIRE (12–18 entités) : privilégie un Monolithe Modulaire Clean / Feature-Sliced \
             avec séparation claire API/Front, PostgreSQL, Redis uniquement si cache/sessions/rate-limit utiles, \
             et stockage objet S3/R2 si médias présents."
        }
        ComplexityTier::Enterprise => {
            "Projet ENTREPRISE (20–35 entités multi-domaines) : privilégie un Monolithe Modulaire orienté \
             Domaines (DDD / Hexagonal ou Clean Architecture) prêt à extraire des services plus tard \
             (explique pourquoi c'est supérieur aux microservices jour 1). Couvre impérativement : Frontend/Mobile, \
             Backend API, Base relationnelle (PostgreSQL), Cache & Pub/Sub (Redis si flux social/recommandation/chat/rate-limit), \
             Temps réel (WebSockets/SSE), Files asynchrones (jobs notifications/PDF), Stockage médias (R2/S3 + URLs signées), \
             Sécurité/Auth et CI/CD + Observabilité."
        }
    };

    let system_prompt = format!(
        "Tu es l'Agent 05 — Staff Architect & Cloud Engineer de SunuArchi.\n\
         Ta mission : concevoir l'architecture logicielle, la stack technologique justifiée, la stratégie \
         de cache (Redis), les contrôles sécurité, les ADR et l'estimation d'hébergement mensuel.\n\
         RÈGLES IMPÉRATIVES :\n\
         1. {tier_guidance}\n\
         2. Chaque choix technologique dans `layers` DOIT comporter une `justification` ancrée dans \
            le besoin réel ET une `rejected_alternative` crédible (jamais de blabla générique).\n\
         3. Pour le cache (`caching_strategy`), explique précisément QUOI mettre en cache (clés, TTL, \
            invalidation, pub/sub ou queues) ou indique honnêtement qu'un cache Redis n'est pas nécessaire en V1.\n\
         4. Produis 4 à 5 ADR (`ADR-01`..`ADR-05`) réalistes et 2 paliers d'hébergement (`MVP / Démarrage` \
            et `Production / Croissance`) avec coûts mensuels réalistes en USD et FCFA (1 USD ≈ 605 FCFA).\n\
         5. Produis un diagramme `architecture_mermaid` en syntaxe Mermaid `flowchart TD` STRICTEMENT VALIDE : \
            tous les libellés entre guillemets `node_id[\"Texte court\"]`, identifiants ASCII snake_case, \
            aucune balise HTML, 6 à 12 nœuds maximum.\n\
         6. `folder_tree` : arborescence ASCII compacte et idiomatique (12 à 22 lignes max) du dépôt recommandé.\n\
         Renvoie UNIQUEMENT ce JSON brut compact :\n\
         {{\n\
           \"architecture_style\": \"...\",\n\
           \"architecture_rationale\": \"...\",\n\
           \"code_organization\": \"...\",\n\
           \"folder_tree\": \"project/\\n├── apps/\\n...\",\n\
           \"layers\": [{{\"layer\": \"...\", \"technology\": \"...\", \"purpose\": \"...\", \"justification\": \"...\", \"rejected_alternative\": \"...\", \"optional\": false}}],\n\
           \"caching_strategy\": \"...\",\n\
           \"security_controls\": [\"...\"],\n\
           \"scalability_notes\": [\"...\"],\n\
           \"adrs\": [{{\"id\": \"ADR-01\", \"title\": \"...\", \"decision\": \"...\", \"rationale\": \"...\", \"trade_off\": \"...\"}}],\n\
           \"hosting_estimates\": [{{\"environment\": \"MVP / Démarrage\", \"provider_stack\": \"...\", \"monthly_usd\": \"0 – 25 $/mois\", \"monthly_fcfa\": \"0 – 15 000 FCFA/mois\", \"notes\": \"...\"}}],\n\
           \"architecture_mermaid\": \"flowchart TD\\n  web[\\\"Frontend Web\\\"] --> api[\\\"Backend API\\\"]\"\n\
         }}"
    );

    let payments_str = if local_payments.is_empty() {
        "Aucun spécifié".to_string()
    } else {
        local_payments.join(", ")
    };

    let user_prompt = format!(
        "{pref_clause}PROJET : {project_name} ({domain}) · Niveau : {}\n\
         PAIEMENTS LOCAUX : {payments_str}\n\
         ENTITÉS 3FN ({}) : {}\n\n\
         CAHIER DES CHARGES :\n{brief}",
        tier.label_fr(),
        entity_names.len(),
        entity_names.join(", ")
    );

    let mut last_error = String::new();
    for attempt in 1..=2_u32 {
        let prompt = if attempt == 1 {
            user_prompt.clone()
        } else {
            format!(
                "Le JSON précédent était tronqué ou invalide ({last_error}).\n\
                 Renvoie un JSON **minifié sur une ligne sans indentation**, concis (1 à 2 phrases par champ, \
                 7 à 9 couches, 4 ADR, 2 paliers cloud) afin de rester largement sous 4500 tokens.\n\n{user_prompt}"
            )
        };

        let resp = llm
            .complete(&LlmRequest {
                system_prompt: system_prompt.clone(),
                user_prompt: prompt,
                preferred_provider: provider,
                temperature: 0.2,
                json_mode: true,
                max_tokens: Some(8192),
            })
            .await?;

        let slice = extract_json_object(&resp.content);
        match serde_json::from_str::<TechArchitecture>(slice) {
            Ok(mut arch) if !arch.layers.is_empty() => {
                normalize_tech_architecture(&mut arch, project_name, local_payments);
                return Ok(arch);
            }
            Ok(_) => last_error = "Liste layers vide".to_string(),
            Err(e) => last_error = e.to_string(),
        }
    }

    Err(CoreError::InvalidInput(format!(
        "Impossible de parser le blueprint d'architecture technique : {last_error}"
    )))
}

/// Régénère ou crée la [`TechArchitecture`] pour un [`ProjectModel`] existant.
pub async fn build_tech_architecture_for_model(
    llm: &dyn LlmBackend,
    model: &ProjectModel,
    stack_preference: Option<&str>,
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<TechArchitecture> {
    let brief = format!(
        "{}\nDomaine : {}\nActeurs : {}\nCas d'usage : {}",
        model.summary,
        model.domain,
        model
            .actors
            .iter()
            .map(|a| format!("{} ({})", a.name, a.role))
            .collect::<Vec<_>>()
            .join(", "),
        model
            .use_cases
            .iter()
            .map(|u| u.title.as_str())
            .collect::<Vec<_>>()
            .join(" ; ")
    );
    let tier = if model.entities.len() >= 18 {
        ComplexityTier::Enterprise
    } else if model.entities.len() >= 10 {
        ComplexityTier::Medium
    } else {
        classify_brief_complexity(&brief)
    };

    run_tech_architect(
        llm,
        &brief,
        &model.name,
        &model.domain,
        &model.entities,
        &model.local_payments,
        tier,
        stack_preference,
        preferred_provider,
    )
    .await
}

/// Normalise et sécurise la sortie de l'Agent 05 : numérotation ADR, contrôle Mermaid valide
/// avec secours déterministe si le diagramme est vide ou malformé.
pub fn normalize_tech_architecture(
    arch: &mut TechArchitecture,
    project_name: &str,
    local_payments: &[String],
) {
    if arch.architecture_style.trim().is_empty() {
        arch.architecture_style = "Monolithe Modulaire (Clean Architecture)".to_string();
    }
    if arch.code_organization.trim().is_empty() {
        arch.code_organization = "Feature-Sliced Monorepo".to_string();
    }
    for (idx, adr) in arch.adrs.iter_mut().enumerate() {
        if adr.id.trim().is_empty() {
            adr.id = format!("ADR-{:02}", idx + 1);
        }
    }
    arch.architecture_mermaid =
        sanitize_or_fallback_mermaid(&arch.architecture_mermaid, arch, project_name, local_payments);
}

fn sanitize_or_fallback_mermaid(
    raw: &str,
    arch: &TechArchitecture,
    project_name: &str,
    local_payments: &[String],
) -> String {
    let cleaned = raw
        .trim()
        .trim_start_matches("```mermaid")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    let looks_valid = (cleaned.starts_with("flowchart ") || cleaned.starts_with("graph "))
        && cleaned.contains("-->")
        && !cleaned.contains("<script")
        && cleaned.lines().count() >= 3;

    if looks_valid {
        return cleaned.to_string();
    }

    // Secours 100 % déterministe dérivé des couches réelles
    let mut lines = vec![
        "flowchart TD".to_string(),
        format!("  client[\"Clients Web / Mobile · {}\"] --> cdn[\"CDN / WAF HTTPS\"]", sanitize_label(project_name)),
        "  cdn --> api[\"Backend API Modulaire\"]".to_string(),
    ];
    for (i, layer) in arch.layers.iter().take(6).enumerate() {
        let low = layer.layer.to_lowercase();
        if low.contains("front") || low.contains("mobile") || low.contains("back") {
            continue;
        }
        let id = format!("layer_{}_{}", i + 1, sanitize_ident(&layer.layer));
        let lbl = sanitize_label(&format!("{} ({})", layer.layer, layer.technology));
        lines.push(format!("  api --> {id}[\"{lbl}\"]"));
    }
    if !local_payments.is_empty() {
        let pay = sanitize_label(&local_payments.join(" / "));
        lines.push(format!("  api --> pay[\"Passerelle Paiement ({pay})\"]"));
    }
    if lines.len() <= 3 {
        lines.push("  api --> db[(\"Base PostgreSQL / SQLite\")]".to_string());
    }
    lines.join("\n")
}

fn sanitize_label(raw: &str) -> String {
    raw.replace(['"', '<', '>', '\n', '\r'], " ").trim().to_string()
}

#[allow(dead_code)]
fn _keep_types(
    _: &TechLayerChoice,
    _: &ArchitectureDecisionRecord,
    _: &InfraHostingEstimate,
) {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_adr_ids_and_builds_fallback_mermaid_when_missing() {
        let mut arch = TechArchitecture {
            architecture_style: "Monolithe Modulaire DDD".to_string(),
            layers: vec![
                TechLayerChoice {
                    layer: "Base de données".to_string(),
                    technology: "PostgreSQL 16".to_string(),
                    ..Default::default()
                },
                TechLayerChoice {
                    layer: "Cache & Temps réel".to_string(),
                    technology: "Redis 7".to_string(),
                    ..Default::default()
                },
            ],
            adrs: vec![ArchitectureDecisionRecord {
                id: String::new(),
                title: "Choix PostgreSQL".to_string(),
                decision: "Utiliser PostgreSQL".to_string(),
                rationale: "Intégrité ACID et JSONB".to_string(),
                trade_off: "Scaling vertical initial".to_string(),
            }],
            architecture_mermaid: "invalid text".to_string(),
            ..Default::default()
        };

        normalize_tech_architecture(&mut arch, "ImmoSocialSN", &["Wave".to_string()]);
        assert_eq!(arch.adrs[0].id, "ADR-01");
        assert!(arch.architecture_mermaid.starts_with("flowchart TD"));
        assert!(arch.architecture_mermaid.contains("PostgreSQL 16"));
        assert!(arch.architecture_mermaid.contains("Redis 7"));
        assert!(arch.architecture_mermaid.contains("Wave"));
    }
}

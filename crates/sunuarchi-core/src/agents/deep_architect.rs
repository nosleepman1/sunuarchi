use std::collections::{HashMap, HashSet};
use std::time::Instant;

use serde::{Deserialize, Deserializer};

use crate::agents::backlog_architect::run_backlog_architect;
use crate::agents::json_extract::extract_json_object;
use crate::agents::stream::StreamEvent;
use crate::agents::tech_architect::run_tech_architect;
use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmBackend, LlmRequest, ProviderKind};
use crate::model::{
    deserialize_string_lenient, deserialize_string_or_vec, sanitize_ident, Actor, AgentStepLog,
    ApiEndpoint, Association, Attribute, Entity, ProjectModel, SequenceStep, Sprint, TeamMember,
    UseCase,
};
use crate::prompt_loader::PromptLoader;

/// Niveau de complexité fonctionnelle détecté sur le cahier des charges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplexityTier {
    /// Besoin court ou mono-domaine (5 à 8 entités, 1 passe rapide).
    Simple,
    /// Projet multi-modules (12 à 18 entités, pipeline multi-passes).
    Medium,
    /// Plateforme complète / mémoire GL / multi-domaines (20 à 32 entités, pipeline multi-passes + critique).
    Enterprise,
}

impl ComplexityTier {
    /// Fourchette cible `(min, max)` d'entités 3FN attendues pour ce niveau de complexité.
    pub fn target_entity_range(self) -> (usize, usize) {
        match self {
            Self::Simple => (5, 8),
            Self::Medium => (12, 18),
            Self::Enterprise => (20, 32),
        }
    }

    /// Nombre recommandé de sprints Agile pour ce niveau de complexité.
    pub fn target_sprint_count(self) -> usize {
        match self {
            Self::Simple => 3,
            Self::Medium => 4,
            Self::Enterprise => 5,
        }
    }

    /// Libellé lisible affiché dans la trace temps réel des agents.
    pub fn label_fr(self) -> &'static str {
        match self {
            Self::Simple => "Standard",
            Self::Medium => "Intermédiaire",
            Self::Enterprise => "Entreprise",
        }
    }
}

/// Module fonctionnel (Bounded Context) extrait en Passe 2A.
#[derive(Debug, Clone, Deserialize)]
pub struct DomainModule {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub responsibility: String,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub expected_entities: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub key_workflows: Vec<String>,
}

/// Plan de décomposition métier produit en Passe 2A (`domain_decomposer`).
#[derive(Debug, Clone, Deserialize)]
pub struct DomainBlueprint {
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub project_name: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub summary: String,
    #[serde(default, deserialize_with = "deserialize_string_lenient")]
    pub domain: String,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    pub local_payments: Vec<String>,
    #[serde(default)]
    pub actors: Vec<Actor>,
    #[serde(default)]
    pub modules: Vec<DomainModule>,
}

#[derive(Debug, Deserialize)]
struct DataModelPayload {
    #[serde(default)]
    entities: Vec<Entity>,
    #[serde(default)]
    associations: Vec<Association>,
}

fn deserialize_vec_or_null<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Deserialize)]
struct CoverageGapPayload {
    #[serde(default, deserialize_with = "deserialize_vec_or_null")]
    missing_entities: Vec<Entity>,
    #[serde(default, deserialize_with = "deserialize_vec_or_null")]
    missing_associations: Vec<Association>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    #[allow(dead_code)]
    audit_notes: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct AppUmlPayload {
    #[serde(default)]
    use_cases: Vec<UseCase>,
    #[serde(default)]
    sequence_flows: Vec<SequenceStep>,
    #[serde(default)]
    api_endpoints: Vec<ApiEndpoint>,
    #[serde(default, deserialize_with = "deserialize_string_or_vec")]
    clarification_questions: Vec<String>,
}

/// Sortie assemblée du pipeline Deep Architect Multi-Passes.
pub struct DeepArchitectOutput {
    pub model: ProjectModel,
    pub provider_used: String,
    pub step_logs: Vec<AgentStepLog>,
}

/// Évalue la complexité fonctionnelle d'un cahier des charges en comptant les domaines métier
/// distincts (social, modération, recommandation, messagerie, contrats/baux, paiements/cautions,
/// incidents/médias, logistique, workflows) et la richesse du brief.
pub fn classify_brief_complexity(brief: &str) -> ComplexityTier {
    let lower = brief.to_lowercase();
    let char_len = brief.chars().count();

    const DOMAIN_GROUPS: &[&[&str]] = &[
        &[
            "admin",
            "utilisateur",
            "propriétaire",
            "proprietaire",
            "bailleur",
            "locataire",
            "rôle",
            "role",
            "compte",
            "profil",
            "vendeur",
            "patient",
            "médecin",
            "medecin",
        ],
        &[
            "bien",
            "maison",
            "appartement",
            "logement",
            "immobilier",
            "locative",
            "catalogue",
            "produit",
            "annonce",
            "publication",
            "propriété",
            "propriete",
        ],
        &[
            "réseau social",
            "reseau social",
            "like",
            "commentaire",
            "réagir",
            "reagir",
            "partag",
            "suivre",
            "abonné",
            "abonne",
            "post",
            "fil d'actualité",
            "avis",
        ],
        &[
            "modère",
            "modere",
            "modération",
            "moderation",
            "recommandation",
            "algorithme",
            "en premier",
            "mise en avant",
            "boost",
            "classement",
            "statistique",
            "analytique",
        ],
        &[
            "discussion",
            "messagerie",
            "message",
            "chat",
            "conversation",
            "notification",
            "alerte",
            "négociation",
            "negociation",
        ],
        &[
            "contrat",
            "bail",
            "location",
            "vente",
            "réservation",
            "reservation",
            "commande",
            "abonnement",
            "dossier",
            "état des lieux",
            "etat des lieux",
        ],
        &[
            "paiement",
            "caution",
            "loyer",
            "quittance",
            "facture",
            "remboursement",
            "commission",
            "portefeuille",
            "escrow",
            "wave",
            "orange money",
            "crédit",
            "credit",
        ],
        &[
            "signalement",
            "incident",
            "photo",
            "image",
            "média",
            "media",
            "pièce jointe",
            "piece jointe",
            "ticket",
            "réclamation",
            "reclamation",
            "maintenance",
            "litige",
        ],
        &[
            "livraison",
            "livreur",
            "gps",
            "localisation",
            "carte",
            "entrepôt",
            "entrepot",
            "inventaire",
            "stock",
            "expédition",
        ],
        &[
            "calendrier",
            "rendez-vous",
            "visite",
            "signature",
            "document",
            "justificatif",
            "workflow",
            "validation",
            "approbation",
        ],
    ];

    let matched_domains = DOMAIN_GROUPS
        .iter()
        .filter(|keywords| keywords.iter().any(|kw| lower.contains(kw)))
        .count();

    const ENTERPRISE_TRIGGERS: &[&str] = &[
        "réseau social",
        "reseau social",
        "marketplace",
        "end to end",
        "end-to-end",
        "erp",
        "plateforme complète",
        "plateforme complete",
        "très complet",
        "tres complet",
        "mémoire",
        "memoire",
        "multi-vendeur",
        "multi-tenant",
        "système de recommandation",
        "systeme de recommandation",
    ];
    let has_enterprise_trigger = ENTERPRISE_TRIGGERS.iter().any(|kw| lower.contains(kw));

    if matched_domains >= 5 || char_len >= 320 || (has_enterprise_trigger && matched_domains >= 3) {
        ComplexityTier::Enterprise
    } else if matched_domains >= 3 || char_len >= 140 || has_enterprise_trigger {
        ComplexityTier::Medium
    } else {
        ComplexityTier::Simple
    }
}

/// Sélectionne en mode Auto (`preferred == None`) le fournisseur le plus fiable pour les passes
/// de raisonnement structuré volumineux (DeepSeek / Claude / Gemini / OpenAI en priorité, avec
/// bascule automatique du routeur si indisponible).
pub fn select_reasoning_provider(
    llm: &dyn LlmBackend,
    preferred: Option<ProviderKind>,
) -> Option<ProviderKind> {
    if preferred.is_some() {
        return preferred;
    }
    let providers = llm.available_providers();
    [
        ProviderKind::DeepSeek,
        ProviderKind::Claude,
        ProviderKind::Gemini,
        ProviderKind::OpenAi,
    ]
    .into_iter()
    .find(|&candidate| {
        providers
            .iter()
            .any(|p| p.kind == candidate && p.configured)
    })
}

/// Exécute le pipeline **Deep Architect Multi-Passes** (Passes 2A -> 2B -> 2C -> 2D -> 2E) :
/// 1. **2A — Domain Decomposer** : découpage en modules métier (Bounded Contexts) + acteurs.
/// 2. **2B — Data Model Architect** : 100 % du budget tokens dédié aux entités 3FN et associations Merise.
/// 3. **2C — Coverage Critic & Gap-Filler** : audit de couverture contre le cahier des charges + fusion déterministe.
/// 4. **2D — App & UML Architect** : cas d'usage UML, séquences métier et endpoints API REST.
/// 5. **2E — Backlog Pro Architect** : 30–75 tickets granulaires (Epics, Checklists, Story Points, emails).
#[allow(clippy::too_many_arguments)]
pub async fn run_deep_architect_pipeline<F>(
    llm: &dyn LlmBackend,
    loader: &PromptLoader,
    run_id: &str,
    full_brief: &str,
    refined_brief: &str,
    tier: ComplexityTier,
    team_members: &[TeamMember],
    preferred_provider: Option<ProviderKind>,
    mut emit: F,
) -> CoreResult<DeepArchitectOutput>
where
    F: FnMut(StreamEvent),
{
    let reasoning_provider = select_reasoning_provider(llm, preferred_provider);
    let base_knowledge = loader.load_knowledge(&[
        "regles_merise_isi.md",
        "regles_uml.md",
        "bareme_projets_senegal.md",
    ]);
    let domain_playbook = loader.load_domain_playbook(full_brief);
    let knowledge = if domain_playbook.is_empty() {
        base_knowledge
    } else if base_knowledge.is_empty() {
        domain_playbook
    } else {
        format!("{base_knowledge}\n\n{domain_playbook}")
    };
    let combined_brief = build_combined_brief(full_brief, refined_brief);
    let mut step_logs: Vec<AgentStepLog> = Vec::new();
    let (min_ent, max_ent) = tier.target_entity_range();

    // === PASSE 2A : Découpage en Domaines & Modules Métier ===
    emit(StreamEvent::StageStarted {
        run_id: run_id.to_string(),
        agent: "Architecte GL".to_string(),
        tool: "domain_decomposer".to_string(),
        label: format!(
            "Architecte GL · découpage modulaire ({}, cible {min_ent}–{max_ent} entités)",
            tier.label_fr()
        ),
    });
    let bp_start = Instant::now();
    let (blueprint, bp_provider) = run_domain_decomposer(
        llm,
        &combined_brief,
        tier,
        reasoning_provider,
    )
    .await?;
    let planned_entities: usize = blueprint
        .modules
        .iter()
        .map(|m| m.expected_entities.len())
        .sum();
    let bp_log = AgentStepLog {
        agent: "Architecte GL".to_string(),
        tool: "domain_decomposer".to_string(),
        status: "ok".to_string(),
        duration_ms: bp_start.elapsed().as_millis() as u64,
        detail: format!(
            "{} modules métier · ~{} entités planifiées ({}, {})",
            blueprint.modules.len(),
            planned_entities,
            tier.label_fr(),
            bp_provider
        ),
    };
    step_logs.push(bp_log.clone());
    emit(StreamEvent::StageCompleted {
        run_id: run_id.to_string(),
        step: bp_log,
    });

    // === PASSE 2B : Modélisation Données 3FN dédiée (budget complet 8192 tokens) ===
    emit(StreamEvent::StageStarted {
        run_id: run_id.to_string(),
        agent: "Architecte GL".to_string(),
        tool: "data_model_architect".to_string(),
        label: "Architecte GL · conception complète des entités 3FN & associations Merise"
            .to_string(),
    });
    let dm_start = Instant::now();
    let (data_payload, dm_provider) = run_data_model_architect(
        llm,
        &combined_brief,
        &blueprint,
        &knowledge,
        tier,
        reasoning_provider,
    )
    .await?;
    let dm_log = AgentStepLog {
        agent: "Architecte GL".to_string(),
        tool: "data_model_architect".to_string(),
        status: "ok".to_string(),
        duration_ms: dm_start.elapsed().as_millis() as u64,
        detail: format!(
            "{} entités, {} associations Merise générées ({dm_provider})",
            data_payload.entities.len(),
            data_payload.associations.len()
        ),
    };
    step_logs.push(dm_log.clone());
    emit(StreamEvent::StageCompleted {
        run_id: run_id.to_string(),
        step: dm_log,
    });

    // === PASSE 2C : Critique de Couverture & Gap-Filler 3FN ===
    emit(StreamEvent::StageStarted {
        run_id: run_id.to_string(),
        agent: "Architecte GL".to_string(),
        tool: "coverage_critic".to_string(),
        label: "Architecte GL · audit de couverture 3FN & détection des entités manquantes"
            .to_string(),
    });
    let critic_start = Instant::now();
    let gap = run_coverage_critic(
        llm,
        &combined_brief,
        &blueprint,
        &data_payload,
        tier,
        reasoning_provider,
    )
    .await;

    let (merged_entities, merged_associations, added_ent, added_assoc, critic_status) = match gap {
        Ok(payload) => {
            let (ents, assocs, ae, aa) = merge_and_normalize_data_model(
                data_payload.entities,
                data_payload.associations,
                payload.missing_entities,
                payload.missing_associations,
            );
            (ents, assocs, ae, aa, "ok")
        }
        Err(_) => {
            let (ents, assocs, _, _) = merge_and_normalize_data_model(
                data_payload.entities,
                data_payload.associations,
                Vec::new(),
                Vec::new(),
            );
            (ents, assocs, 0, 0, "warn")
        }
    };

    let critic_detail = if added_ent > 0 || added_assoc > 0 {
        format!(
            "+{added_ent} entité(s), +{added_assoc} association(s) ajoutées (total : {} entités, {} associations)",
            merged_entities.len(),
            merged_associations.len()
        )
    } else {
        format!(
            "Couverture complète vérifiée ({} entités, {} associations)",
            merged_entities.len(),
            merged_associations.len()
        )
    };
    let critic_log = AgentStepLog {
        agent: "Architecte GL".to_string(),
        tool: "coverage_critic".to_string(),
        status: critic_status.to_string(),
        duration_ms: critic_start.elapsed().as_millis() as u64,
        detail: critic_detail,
    };
    step_logs.push(critic_log.clone());
    emit(StreamEvent::StageCompleted {
        run_id: run_id.to_string(),
        step: critic_log,
    });

    // === PASSE 2D : Architecte Applicatif, UML & API REST ===
    emit(StreamEvent::StageStarted {
        run_id: run_id.to_string(),
        agent: "Architecte GL".to_string(),
        tool: "app_agile_architect".to_string(),
        label: "Architecte GL · cas d'usage UML, séquences & endpoints API REST".to_string(),
    });
    let uml_start = Instant::now();
    let uml_res = run_app_uml_architect(
        llm,
        &combined_brief,
        &blueprint,
        &merged_entities,
        &knowledge,
        reasoning_provider,
    )
    .await;

    let (uml, uml_status) = match uml_res {
        Ok(payload) => (payload, "ok"),
        Err(_) => (
            AppUmlPayload {
                use_cases: Vec::new(),
                sequence_flows: Vec::new(),
                api_endpoints: Vec::new(),
                clarification_questions: Vec::new(),
            },
            "warn",
        ),
    };
    let uml_log = AgentStepLog {
        agent: "Architecte GL".to_string(),
        tool: "app_agile_architect".to_string(),
        status: uml_status.to_string(),
        duration_ms: uml_start.elapsed().as_millis() as u64,
        detail: format!(
            "{} cas d'usage, {} séquences, {} endpoints API",
            uml.use_cases.len(),
            uml.sequence_flows.len(),
            uml.api_endpoints.len(),
        ),
    };
    step_logs.push(uml_log.clone());
    emit(StreamEvent::StageCompleted {
        run_id: run_id.to_string(),
        step: uml_log,
    });

    // === PASSES 2E & 2F EN PARALLÈLE : Backlog Pro + Agent 05 Architecte Tech & Cloud ===
    emit(StreamEvent::StageStarted {
        run_id: run_id.to_string(),
        agent: "Gestion & Ops · Architecte Tech".to_string(),
        tool: "backlog_and_tech_architect".to_string(),
        label: "Backlog Pro (tickets & Epics) + Agent 05 (Stack, Cache Redis, ADR & Cloud)"
            .to_string(),
    });
    let parallel_start = Instant::now();
    let project_name = if blueprint.project_name.trim().is_empty() {
        "ProjetSunuArchi".to_string()
    } else {
        blueprint.project_name.clone()
    };
    let domain = if blueprint.domain.trim().is_empty() {
        "Plateforme Logicielle".to_string()
    } else {
        blueprint.domain.clone()
    };

    let (backlog_res, tech_res) = tokio::join!(
        run_backlog_architect(
            llm,
            &combined_brief,
            &blueprint,
            &merged_entities,
            tier,
            team_members,
            reasoning_provider,
        ),
        run_tech_architect(
            llm,
            &combined_brief,
            &project_name,
            &domain,
            &merged_entities,
            &blueprint.local_payments,
            tier,
            None,
            reasoning_provider,
        ),
    );
    let parallel_ms = parallel_start.elapsed().as_millis() as u64;

    let (sprints, backlog_status): (Vec<Sprint>, &str) = match backlog_res {
        Ok(s) => (s, "ok"),
        Err(_) => (Vec::new(), "warn"),
    };
    let total_tickets: usize = sprints.iter().map(|s| s.tasks.len()).sum();
    let total_ticket_hours: u32 = sprints
        .iter()
        .flat_map(|s| s.tasks.iter())
        .map(|t| t.hours)
        .sum();
    let backlog_log = AgentStepLog {
        agent: "Gestion & Ops".to_string(),
        tool: "backlog_architect".to_string(),
        status: backlog_status.to_string(),
        duration_ms: parallel_ms,
        detail: format!(
            "{total_tickets} tickets granulaires · {} sprints · {total_ticket_hours}h",
            sprints.len()
        ),
    };
    step_logs.push(backlog_log.clone());
    emit(StreamEvent::StageCompleted {
        run_id: run_id.to_string(),
        step: backlog_log,
    });

    let (tech_architecture, tech_log) = match tech_res {
        Ok(arch) => {
            let detail = format!(
                "{} · {} couches · {} ADR",
                arch.architecture_style,
                arch.layers.len(),
                arch.adrs.len()
            );
            (
                Some(arch),
                AgentStepLog {
                    agent: "Architecte Tech & Cloud".to_string(),
                    tool: "tech_stack_architect".to_string(),
                    status: "ok".to_string(),
                    duration_ms: parallel_ms,
                    detail,
                },
            )
        }
        Err(_) => (
            None,
            AgentStepLog {
                agent: "Architecte Tech & Cloud".to_string(),
                tool: "tech_stack_architect".to_string(),
                status: "warn".to_string(),
                duration_ms: parallel_ms,
                detail: "Blueprint technique optionnel ignoré (régénérable à la demande)".to_string(),
            },
        ),
    };
    step_logs.push(tech_log.clone());
    emit(StreamEvent::StageCompleted {
        run_id: run_id.to_string(),
        step: tech_log,
    });

    let summary = if blueprint.summary.trim().is_empty() {
        refined_brief.to_string()
    } else {
        blueprint.summary
    };

    let model = ProjectModel {
        name: project_name,
        summary,
        domain,
        local_payments: blueprint.local_payments,
        actors: blueprint.actors,
        use_cases: uml.use_cases,
        entities: merged_entities,
        associations: merged_associations,
        sequence_flows: uml.sequence_flows,
        api_endpoints: uml.api_endpoints,
        sprints,
        team_members: team_members.to_vec(),
        tech_architecture,
        clarification_questions: uml.clarification_questions,
    };

    Ok(DeepArchitectOutput {
        model,
        provider_used: dm_provider,
        step_logs,
    })
}

fn build_combined_brief(full_brief: &str, refined_brief: &str) -> String {
    let full = full_brief.trim();
    let refined = refined_brief.trim();
    if refined.is_empty() || refined == full {
        full.to_string()
    } else {
        format!("CAHIER DES CHARGES ORIGINAL COMPLET :\n{full}\n\nSYNTHÈSE ORCHESTRATEUR :\n{refined}")
    }
}

async fn run_domain_decomposer(
    llm: &dyn LlmBackend,
    combined_brief: &str,
    tier: ComplexityTier,
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<(DomainBlueprint, String)> {
    let (min_ent, max_ent) = tier.target_entity_range();
    let target_modules = match tier {
        ComplexityTier::Simple => "3 à 4",
        ComplexityTier::Medium => "4 à 6",
        ComplexityTier::Enterprise => "6 à 9",
    };

    let system_prompt = format!(
        "Tu es un Architecte Logiciel Principal (normes Merise 3FN & Domain-Driven Design).\n\
         Ta mission : décomposer rigoureusement le cahier des charges en modules métier distincts \
         (Bounded Contexts) sans JAMAIS simplifier ni fusionner des concepts différents.\n\
         Pour ce niveau de complexité ({}, cible globale : {min_ent} à {max_ent} entités 3FN), \
         identifie {target_modules} modules métier cohérents couvrant 100 % des exigences explicites \
         et implicites (ex. rôles/comptes, catalogue/médias, interactions sociales, modération/audit, \
         recommandation/mise en avant, messagerie/conversations, contrats/baux, cautions/paiements/quittances, \
         signalements d'incidents/photos/interventions, notifications).\n\
         Renvoie UNIQUEMENT un objet JSON brut respectant strictement ce schéma :\n\
         {{\n\
           \"project_name\": \"NomCourtDuProjet\",\n\
           \"summary\": \"Résumé architectural précis en 2 phrases\",\n\
           \"domain\": \"Domaine principal\",\n\
           \"local_payments\": [\"Wave\", \"Orange Money\"],\n\
           \"actors\": [{{\"name\": \"NomActeur\", \"role\": \"Responsabilité précise\"}}],\n\
           \"modules\": [\n\
             {{\n\
               \"name\": \"Nom du module\",\n\
               \"responsibility\": \"Ce que ce module gère\",\n\
               \"expected_entities\": [\"Entite1\", \"Entite2\", \"Entite3\"],\n\
               \"key_workflows\": [\"Flux métier clé 1\"]\n\
             }}\n\
           ]\n\
         }}\n\
         Ne mets AUCUN markdown hors du JSON.",
        tier.label_fr()
    );

    let resp = llm
        .complete(&LlmRequest {
            system_prompt,
            user_prompt: format!("Décompose ce cahier des charges en modules métier :\n{combined_brief}"),
            preferred_provider,
            temperature: 0.15,
            json_mode: true,
            max_tokens: Some(2500),
        })
        .await?;

    let slice = extract_json_object(&resp.content);
    let blueprint: DomainBlueprint = serde_json::from_str(slice).map_err(|e| {
        CoreError::InvalidInput(format!(
            "Impossible de parser le découpage modulaire (Passe 2A) : {e}"
        ))
    })?;
    Ok((blueprint, resp.provider))
}

async fn run_data_model_architect(
    llm: &dyn LlmBackend,
    combined_brief: &str,
    blueprint: &DomainBlueprint,
    knowledge: &str,
    tier: ComplexityTier,
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<(DataModelPayload, String)> {
    let (min_ent, max_ent) = tier.target_entity_range();
    let modules_summary = format_modules_for_prompt(&blueprint.modules);

    let kb_section = if knowledge.is_empty() {
        String::new()
    } else {
        format!("\n\nRÈGLES MÉTIER & NORMES :\n{knowledge}")
    };

    let system_prompt = format!(
        "Tu es l'Agent Architecte Données 3FN de SunuArchi (Merise académique niveau Licence/Master GL & Entreprise).\n\
         Tu produis UNIQUEMENT le modèle conceptuel de données (entities + associations) pour couvrir \
         100 % des modules métier du cahier des charges.\n\
         EXIGENCES DE QUALITÉ NON NÉGOCIABLES :\n\
         1. Produis entre {min_ent} et {max_ent} entités normalisées en 3e Forme Normale (3FN).\n\
         2. Chaque concept métier distinct DOIT avoir sa propre entité (ne fusionne JAMAIS médias/photos \
            dans le parent, ne fusionne JAMAIS caution/paiement/quittance/contrat, ne fusionne JAMAIS \
            conversation et message, ne fusionne JAMAIS signalement et photo d'incident, ne fusionne \
            JAMAIS modération et score de recommandation).\n\
         3. Chaque entité possède 4 à 7 attributs métier pertinents dont EXACTEMENT un attribut \
            `primary_key: true` de type `INT` (ex. `id_bien`, `id_contrat_bail`).\n\
         4. N'ajoute PAS manuellement les clés étrangères dans `attributes` : modélise TOUS les liens \
            dans `associations` avec les cardinalités Merise STRICTES (\"0,1\", \"1,1\", \"0,n\", \"1,n\").\n\
         5. `from_entity` et `to_entity` doivent correspondre EXACTEMENT à un `name` de `entities`.\n\
         6. Laisse `methods` vide (`[]`) et `description` très courte (5 mots max). Écris un JSON **compact sans indentation superflue** (omets `nullable: false` et `unique: false` qui sont les valeurs par défaut) afin de garantir un JSON 100 % complet et jamais tronqué.\n\
         Renvoie UNIQUEMENT ce JSON brut (ni sprints, ni endpoints, ni texte) :\n\
         {{\n\
           \"entities\": [{{\"name\": \"...\", \"description\": \"...\", \"attributes\": [{{\"name\": \"id_...\", \"data_type\": \"INT\", \"primary_key\": true, \"nullable\": false, \"unique\": true}}], \"methods\": []}}],\n\
           \"associations\": [{{\"name\": \"VerbeInfinitif\", \"from_entity\": \"...\", \"from_card\": \"0,n\", \"to_entity\": \"...\", \"to_card\": \"1,1\", \"attributes\": []}}]\n\
         }}{kb_section}"
    );

    let mut last_error = String::new();
    for attempt in 1..=2_u32 {
        let user_prompt = if attempt == 1 {
            format!(
                "BESOIN :\n{combined_brief}\n\n\
                 MODULES MÉTIER ET ENTITÉS CIBLES (Passe 2A) :\n{modules_summary}\n\n\
                 Génère l'intégralité des entités 3FN ({min_ent} à {max_ent}) et leurs associations Merise."
            )
        } else {
            format!(
                "Ta réponse JSON précédente a échoué ou été tronquée ({last_error}).\n\
                 Conserve TOUTES les entités de chaque module ({min_ent} à {max_ent} entités), mais produis \
                 un JSON **minifié (sans sauts de ligne ni espaces d'indentation)**, avec 3 à 5 attributs clés \
                 par entité, `description: \"\"`, `methods: []`, afin de tenir largement sous 6000 tokens.\n\n\
                 MODULES :\n{modules_summary}\n\nBESOIN :\n{combined_brief}"
            )
        };

        let resp = llm
            .complete(&LlmRequest {
                system_prompt: system_prompt.clone(),
                user_prompt,
                preferred_provider,
                temperature: 0.15,
                json_mode: true,
                max_tokens: Some(8192),
            })
            .await?;

        let slice = extract_json_object(&resp.content);
        match serde_json::from_str::<DataModelPayload>(slice) {
            Ok(payload) if !payload.entities.is_empty() => {
                return Ok((payload, resp.provider));
            }
            Ok(_) => last_error = "Liste entities vide".to_string(),
            Err(e) => last_error = e.to_string(),
        }
    }

    Err(CoreError::InvalidInput(format!(
        "Impossible de générer le modèle de données 3FN (Passe 2B) : {last_error}"
    )))
}

async fn run_coverage_critic(
    llm: &dyn LlmBackend,
    combined_brief: &str,
    blueprint: &DomainBlueprint,
    current: &DataModelPayload,
    tier: ComplexityTier,
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<CoverageGapPayload> {
    let (_, max_ent) = tier.target_entity_range();
    let max_additions = max_ent.saturating_sub(current.entities.len()).clamp(4, 10);

    let inventory = format_entities_inventory(&current.entities, &current.associations);
    let modules_summary = format_modules_for_prompt(&blueprint.modules);

    let system_prompt = format!(
        "Tu es un Jury / Architecte Senior Merise chargé d'auditer un MCD existant par rapport au cahier des charges.\n\
         Compare chaque phrase du besoin et chaque module avec les entités déjà présentes.\n\
         Identifie les concepts métier importants encore ABSENTS ou fusionnés à tort (ex. médias/photos séparés, \
         quittances, restitutions de caution, historique de modération, règles/scores de recommandation, \
         notifications, pièces justificatives, états des lieux, favoris/abonnements, interventions techniques).\n\
         Ajoute au maximum {max_additions} entités manquantes vraiment utiles (jamais de doublon avec l'existant) \
         et toutes les associations manquantes (pouvant relier une nouvelle entité à une entité existante ou deux entités existantes).\n\
         Cardinalités STRICTES : \"0,1\", \"1,1\", \"0,n\", \"1,n\". Chaque nouvelle entité a un PK `INT` `primary_key: true`.\n\
         Si le modèle couvre déjà tout, retourne des tableaux vides.\n\
         Renvoie UNIQUEMENT ce JSON brut :\n\
         {{\n\
           \"missing_entities\": [...],\n\
           \"missing_associations\": [...],\n\
           \"audit_notes\": [\"Point d'audit court\"]\n\
         }}"
    );

    let user_prompt = format!(
        "CAHIER DES CHARGES :\n{combined_brief}\n\n\
         MODULES ATTENDUS :\n{modules_summary}\n\n\
         MODÈLE ACTUEL ({} entités, {} associations) :\n{inventory}\n\n\
         Renvoie uniquement les entités et associations MANQUANTES à fusionner.",
        current.entities.len(),
        current.associations.len()
    );

    let resp = llm
        .complete(&LlmRequest {
            system_prompt,
            user_prompt,
            preferred_provider,
            temperature: 0.15,
            json_mode: true,
            max_tokens: Some(4096),
        })
        .await?;

    let slice = extract_json_object(&resp.content);
    let payload: CoverageGapPayload = serde_json::from_str(slice).map_err(|e| {
        CoreError::InvalidInput(format!("Audit de couverture non parsable : {e}"))
    })?;
    Ok(payload)
}

async fn run_app_uml_architect(
    llm: &dyn LlmBackend,
    combined_brief: &str,
    blueprint: &DomainBlueprint,
    entities: &[Entity],
    knowledge: &str,
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<AppUmlPayload> {
    let entity_names: Vec<String> = entities.iter().map(|e| e.name.clone()).collect();
    let actor_names: Vec<String> = blueprint
        .actors
        .iter()
        .map(|a| format!("{} ({})", a.name, a.role))
        .collect();
    let modules_summary = format_modules_for_prompt(&blueprint.modules);

    let kb_section = if knowledge.is_empty() {
        String::new()
    } else {
        format!("\n\nRÉFÉRENTIEL :\n{knowledge}")
    };

    let system_prompt = format!(
        "Tu es l'Agent Architecte Applicatif UML & API REST de SunuArchi.\n\
         À partir des modules métier et de la liste des entités 3FN validées, génère la couche applicative :\n\
         - `use_cases`: 12 à 20 cas d'usage couvrant tous les acteurs et modules.\n\
         - `sequence_flows`: 8 à 14 étapes décrivant le flux bout-en-bout principal.\n\
         - `api_endpoints`: 20 à 38 routes REST réalistes (GET/POST/PATCH/DELETE) alignées sur les entités.\n\
         - `clarification_questions`: 2 à 4 questions architecturales résiduelles.\n\
         Renvoie UNIQUEMENT un objet JSON brut (sans sprints) :\n\
         {{\n\
           \"use_cases\": [{{\"id\": \"UC01\", \"actor\": \"...\", \"title\": \"...\", \"includes\": []}}],\n\
           \"sequence_flows\": [{{\"from\": \"...\", \"to\": \"...\", \"message\": \"...\"}}],\n\
           \"api_endpoints\": [{{\"method\": \"POST\", \"path\": \"/api/...\", \"summary\": \"...\"}}],\n\
           \"clarification_questions\": [\"...\"]\n\
         }}{kb_section}"
    );

    let user_prompt = format!(
        "BESOIN :\n{combined_brief}\n\n\
         ACTEURS : {}\n\
         ENTITÉS VALIDÉES ({}) : {}\n\n\
         MODULES :\n{modules_summary}",
        actor_names.join(" ; "),
        entity_names.len(),
        entity_names.join(", ")
    );

    let resp = llm
        .complete(&LlmRequest {
            system_prompt,
            user_prompt,
            preferred_provider,
            temperature: 0.15,
            json_mode: true,
            max_tokens: Some(4096),
        })
        .await?;

    let slice = extract_json_object(&resp.content);
    let payload: AppUmlPayload = serde_json::from_str(slice).map_err(|e| {
        CoreError::InvalidInput(format!("Impossible de parser la couche applicative : {e}"))
    })?;
    Ok(payload)
}

/// Fusionne et normalise de façon déterministe les entités/associations de la Passe 2B et du
/// Critique de couverture (Passe 2C) : déduplication par identifiant SQL, garantie de PK sur
/// chaque entité, résolution canonique et filtrage des associations pendantes.
pub fn merge_and_normalize_data_model(
    base_entities: Vec<Entity>,
    base_associations: Vec<Association>,
    missing_entities: Vec<Entity>,
    missing_associations: Vec<Association>,
) -> (Vec<Entity>, Vec<Association>, usize, usize) {
    let mut entities: Vec<Entity> = Vec::new();
    let mut slug_to_name: HashMap<String, String> = HashMap::new();

    for raw in base_entities {
        let normalized = ensure_entity_pk(raw);
        let slug = sanitize_ident(&normalized.name);
        if slug_to_name.contains_key(&slug) {
            continue;
        }
        slug_to_name.insert(slug, normalized.name.clone());
        entities.push(normalized);
    }

    let mut added_entities = 0_usize;
    for raw in missing_entities {
        let normalized = ensure_entity_pk(raw);
        let slug = sanitize_ident(&normalized.name);
        if slug_to_name.contains_key(&slug) {
            continue;
        }
        slug_to_name.insert(slug, normalized.name.clone());
        entities.push(normalized);
        added_entities += 1;
    }

    let mut associations: Vec<Association> = Vec::new();
    let mut seen_assocs: HashSet<(String, String, String)> = HashSet::new();

    let mut try_push_assoc = |mut assoc: Association| -> bool {
        let from_slug = sanitize_ident(&assoc.from_entity);
        let to_slug = sanitize_ident(&assoc.to_entity);
        let (Some(from_canonical), Some(to_canonical)) =
            (slug_to_name.get(&from_slug), slug_to_name.get(&to_slug))
        else {
            return false;
        };
        let assoc_slug = sanitize_ident(&assoc.name);
        let key = (from_slug, assoc_slug, to_slug);
        if !seen_assocs.insert(key) {
            return false;
        }
        assoc.from_entity = from_canonical.clone();
        assoc.to_entity = to_canonical.clone();
        associations.push(assoc);
        true
    };

    for assoc in base_associations {
        let _ = try_push_assoc(assoc);
    }

    let mut added_associations = 0_usize;
    for assoc in missing_associations {
        if try_push_assoc(assoc) {
            added_associations += 1;
        }
    }

    (entities, associations, added_entities, added_associations)
}

fn ensure_entity_pk(mut entity: Entity) -> Entity {
    let has_pk = entity.attributes.iter().any(|a| a.primary_key);
    if !has_pk {
        let pk_name = format!("id_{}", sanitize_ident(&entity.name));
        if let Some(existing) = entity
            .attributes
            .iter_mut()
            .find(|a| sanitize_ident(&a.name) == pk_name || sanitize_ident(&a.name) == "id")
        {
            existing.primary_key = true;
            existing.nullable = false;
            existing.unique = true;
        } else {
            entity.attributes.insert(
                0,
                Attribute {
                    name: pk_name,
                    data_type: "INT".to_string(),
                    primary_key: true,
                    nullable: false,
                    unique: true,
                },
            );
        }
    }
    entity
}

fn format_modules_for_prompt(modules: &[DomainModule]) -> String {
    if modules.is_empty() {
        return "- Aucun module pré-découpé".to_string();
    }
    modules
        .iter()
        .enumerate()
        .map(|(idx, m)| {
            format!(
                "{}. {} — {} | Entités attendues : [{}]",
                idx + 1,
                m.name,
                m.responsibility,
                m.expected_entities.join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_entities_inventory(entities: &[Entity], associations: &[Association]) -> String {
    let mut lines = Vec::with_capacity(entities.len() + associations.len() + 2);
    lines.push("Entités :".to_string());
    for e in entities {
        let attrs: Vec<String> = e.attributes.iter().map(|a| a.name.clone()).collect();
        lines.push(format!("- {} ({})", e.name, attrs.join(", ")));
    }
    lines.push("Associations :".to_string());
    for a in associations {
        lines.push(format!(
            "- {} ({}) --[{}]--> {} ({})",
            a.from_entity,
            a.from_card.as_merise(),
            a.name,
            a.to_entity,
            a.to_card.as_merise()
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Cardinality;

    #[test]
    fn classifies_simple_medium_and_enterprise_rental_social_briefs() {
        assert_eq!(
            classify_brief_complexity("Application boutique simple à Dakar avec Wave"),
            ComplexityTier::Simple
        );
        assert_eq!(
            classify_brief_complexity("Je veux une app pour les pharmacies de garde à Dakar"),
            ComplexityTier::Simple
        );
        assert_eq!(
            classify_brief_complexity("Hello je veux build une app marketplace end to end"),
            ComplexityTier::Medium
        );

        let rental_social = "Je veux une application de gestion locative qui se comporte comme \
            un réseau social : les propriétaires publient leurs biens, les utilisateurs réagissent \
            avec likes et commentaires, un admin modère les posts et gère un système de recommandation. \
            Un utilisateur ouvre une discussion avec le propriétaire pour location ou vente, on gère \
            le contrat, le bail, les paiements, la caution, et le locataire peut faire des signalements \
            d'incidents avec photo envoyée directement au bailleur.";
        assert_eq!(
            classify_brief_complexity(rental_social),
            ComplexityTier::Enterprise
        );
    }

    #[test]
    fn merges_critic_gaps_deduplicates_entities_and_drops_dangling_associations() {
        let base_entities = vec![Entity {
            name: "BienImmobilier".to_string(),
            description: "Logement publié".to_string(),
            attributes: vec![Attribute {
                name: "titre".to_string(),
                data_type: "VARCHAR(150)".to_string(),
                primary_key: false,
                nullable: false,
                unique: false,
            }],
            methods: vec![],
        }];

        let missing_entities = vec![
            // Doublon volontaire (même slug)
            Entity {
                name: "BienImmobilier".to_string(),
                description: "Doublon".to_string(),
                attributes: vec![],
                methods: vec![],
            },
            Entity {
                name: "PhotoIncident".to_string(),
                description: "Preuve photo d'un incident".to_string(),
                attributes: vec![Attribute {
                    name: "id_photo".to_string(),
                    data_type: "INT".to_string(),
                    primary_key: true,
                    nullable: false,
                    unique: true,
                }],
                methods: vec![],
            },
        ];

        let missing_assocs = vec![
            Association {
                name: "Illustrer".to_string(),
                from_entity: "BienImmobilier".to_string(),
                from_card: Cardinality::ZeroOrMany,
                to_entity: "PhotoIncident".to_string(),
                to_card: Cardinality::OneOnly,
                attributes: vec![],
            },
            // Association pendante vers entité inexistante
            Association {
                name: "Fantome".to_string(),
                from_entity: "BienImmobilier".to_string(),
                from_card: Cardinality::ZeroOrMany,
                to_entity: "EntiteInexistante".to_string(),
                to_card: Cardinality::OneOnly,
                attributes: vec![],
            },
        ];

        let (ents, assocs, added_e, added_a) =
            merge_and_normalize_data_model(base_entities, vec![], missing_entities, missing_assocs);

        assert_eq!(ents.len(), 2);
        assert_eq!(added_e, 1);
        assert_eq!(assocs.len(), 1);
        assert_eq!(added_a, 1);
        // PK auto-ajoutée sur BienImmobilier qui n'en avait pas
        assert!(ents[0].attributes.iter().any(|a| a.primary_key));
    }
}

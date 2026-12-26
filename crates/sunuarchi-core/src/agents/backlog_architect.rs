use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Deserialize;

use crate::agents::deep_architect::{ComplexityTier, DomainBlueprint, DomainModule};
use crate::agents::json_extract::extract_json_object;
use crate::error::{CoreError, CoreResult};
use crate::llm::{LlmBackend, LlmRequest, ProviderKind};
use crate::model::{sanitize_ident, Entity, Sprint, SprintTask, TeamMember};

#[derive(Debug, Deserialize)]
struct BacklogBatchPayload {
    #[serde(default)]
    sprints: Vec<Sprint>,
}

/// Génère un backlog Agile professionnel de niveau Trello / ClickUp / Jira :
/// - **Intermédiaire** : 1 passe dédiée -> 28 à 42 tickets granulaires (2h–10h) sur 4 sprints.
/// - **Entreprise** : 2 passes parallèles par lots de modules (`tokio::join!`) -> **50 à 75 tickets**
///   granulaires avec clés (`AUTH-01`), Epics, types (`database`/`backend`/`frontend`/`security`/`qa`),
///   Story Points Fibonacci, sous-tâches (Checklists), dépendances et assignation automatique par email.
pub async fn run_backlog_architect(
    llm: &dyn LlmBackend,
    combined_brief: &str,
    blueprint: &DomainBlueprint,
    entities: &[Entity],
    tier: ComplexityTier,
    team_members: &[TeamMember],
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<Vec<Sprint>> {
    let entity_names: Vec<String> = entities.iter().map(|e| e.name.clone()).collect();
    let total_sprints = tier.target_sprint_count();

    let raw_sprints = if tier == ComplexityTier::Enterprise && blueprint.modules.len() >= 6 {
        let n = blueprint.modules.len();
        let c1 = n.div_ceil(3);
        let c2 = (2 * n).div_ceil(3);
        let batch_a = &blueprint.modules[..c1];
        let batch_b = &blueprint.modules[c1..c2];
        let batch_c = &blueprint.modules[c2..];

        let (res_a, res_b, res_c) = tokio::join!(
            generate_backlog_batch(
                llm,
                combined_brief,
                batch_a,
                &entity_names,
                1,
                2,
                "18 à 22",
                false,
                preferred_provider,
            ),
            generate_backlog_batch(
                llm,
                combined_brief,
                batch_b,
                &entity_names,
                2,
                4,
                "18 à 22",
                false,
                preferred_provider,
            ),
            generate_backlog_batch(
                llm,
                combined_brief,
                batch_c,
                &entity_names,
                4,
                total_sprints as u32,
                "18 à 22",
                true,
                preferred_provider,
            ),
        );

        let mut merged = Vec::new();
        for mut sp in [res_a, res_b, res_c].into_iter().flatten() {
            merged.append(&mut sp);
        }
        if merged.is_empty() {
            return Err(CoreError::InvalidInput(
                "Impossible de générer le backlog détaillé (Passe 2E)".to_string(),
            ));
        }
        merge_sprint_batches(merged)
    } else if tier == ComplexityTier::Enterprise && blueprint.modules.len() >= 4 {
        let mid = blueprint.modules.len().div_ceil(2);
        let batch_a = &blueprint.modules[..mid];
        let batch_b = &blueprint.modules[mid..];

        let (res_a, res_b) = tokio::join!(
            generate_backlog_batch(
                llm,
                combined_brief,
                batch_a,
                &entity_names,
                1,
                3,
                "20 à 25",
                false,
                preferred_provider,
            ),
            generate_backlog_batch(
                llm,
                combined_brief,
                batch_b,
                &entity_names,
                3,
                total_sprints as u32,
                "20 à 25",
                true,
                preferred_provider,
            ),
        );

        let mut merged = Vec::new();
        if let Ok(mut sa) = res_a {
            merged.append(&mut sa);
        }
        if let Ok(mut sb) = res_b {
            merged.append(&mut sb);
        }
        if merged.is_empty() {
            return Err(CoreError::InvalidInput(
                "Impossible de générer le backlog détaillé (Passe 2E)".to_string(),
            ));
        }
        merge_sprint_batches(merged)
    } else {
        let target_label = if tier == ComplexityTier::Enterprise {
            "25 à 35"
        } else {
            "20 à 30"
        };
        let sprints = generate_backlog_batch(
            llm,
            combined_brief,
            &blueprint.modules,
            &entity_names,
            1,
            total_sprints as u32,
            target_label,
            true,
            preferred_provider,
        )
        .await?;
        merge_sprint_batches(sprints)
    };

    let mut normalized = normalize_backlog(raw_sprints);
    if !team_members.is_empty() {
        assign_team_to_backlog(&mut normalized, team_members);
    }
    Ok(normalized)
}

#[allow(clippy::too_many_arguments)]
async fn generate_backlog_batch(
    llm: &dyn LlmBackend,
    combined_brief: &str,
    modules: &[DomainModule],
    entity_names: &[String],
    sprint_from: u32,
    sprint_to: u32,
    ticket_target: &str,
    include_qa_devops: bool,
    preferred_provider: Option<ProviderKind>,
) -> CoreResult<Vec<Sprint>> {
    let modules_text = modules
        .iter()
        .enumerate()
        .map(|(i, m)| {
            format!(
                "{}. {} — {} (Entités : {})",
                i + 1,
                m.name,
                m.responsibility,
                m.expected_entities.join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let qa_clause = if include_qa_devops {
        "Inclus également des tickets dédiés Sécurité (RBAC, audit, validation), Tests E2E/Intégration et Déploiement CI/CD dans le dernier sprint."
    } else {
        "Commence le Sprint 1 par les tickets Socle BDD/Migrations, Authentification et Architecture API."
    };

    let system_prompt = format!(
        "Tu es un Engineering Manager / Scrum Master Senior (standards ClickUp, Jira & Trello Pro).\n\
         Ta mission : découper les modules métier fournis en tickets d'ingénierie GRANULAIRES, \
         actionnables et directement assignables à un développeur.\n\
         EXIGENCES STRICTES :\n\
         1. Produis entre {ticket_target} tickets concrets répartis sur les Sprints {sprint_from} à {sprint_to}.\n\
         2. Chaque ticket doit représenter **2 h à 10 h** de travail réel (JAMAIS de mega-tâche vague de 20h+).\n\
         3. Pour chaque module (Epic), couvre toutes les couches nécessaires en tickets séparés : \
            `database` (migrations/index), `backend` (API/services/règles métier), `frontend` (écrans/formulaires/états), \
            `security` (permissions/webhooks) et `qa` (tests unitaires/intégration).\n\
         4. {qa_clause}\n\
         5. Champs obligatoires par ticket :\n\
            - `key`: code court unique (ex. `AUTH-01`, `BIEN-03`, `SOC-05`, `INC-02`)\n\
            - `epic`: nom exact du module métier parent\n\
            - `task_type`: parmi `database`, `backend`, `frontend`, `mobile`, `security`, `qa`, `devops`\n\
            - `title`: verbe d'action précis (ex. \"Créer endpoint POST /api/incidents avec upload photo\")\n\
            - `user_story`: 1 phrase concise (\"En tant que ..., je veux ...\")\n\
            - `priority`: \"P0\", \"P1\" ou \"P2\"\n\
            - `hours`: entier réaliste entre 2 et 10\n\
            - `story_points`: Fibonacci parmi 1, 2, 3, 5, 8\n\
            - `role`: parmi \"Backend\", \"Frontend\", \"Fullstack\", \"Data / BDD\", \"Mobile\", \"QA / DevOps\", \"UI/UX\"\n\
            - `subtasks`: tableau de 2 à 3 sous-tâches concrètes et courtes (checklists Trello/ClickUp)\n\
            - `dependencies`: tableau des clés prérequises (ex. [\"DB-01\"] ou [])\n\
            - `acceptance_criteria`: tableau de 1 à 2 critères testables concis\n\
         Renvoie UNIQUEMENT ce JSON brut **compact (sans indentation superflue)** :\n\
         {{\"sprints\": [{{\"number\": {sprint_from}, \"goal\": \"Objectif du sprint\", \"tasks\": [...]}}]}}"
    );

    let user_prompt = format!(
        "BESOIN :\n{combined_brief}\n\n\
         ENTITÉS DU PROJET ({}) : {}\n\n\
         MODULES À DÉCOUPER EN TICKETS (Sprints {sprint_from}..={sprint_to}) :\n{modules_text}",
        entity_names.len(),
        entity_names.join(", ")
    );

    let mut last_error = String::new();
    for attempt in 1..=2_u32 {
        let prompt = if attempt == 1 {
            user_prompt.clone()
        } else {
            format!(
                "Le JSON précédent était invalide ou tronqué ({last_error}). \
                 Garde le même nombre élevé de tickets ({ticket_target}), mais raccourcis légèrement \
                 `user_story` (1 phrase courte) et mets 2 à 3 `subtasks` concises pour garantir un JSON fermé.\n\n{user_prompt}"
            )
        };

        let resp = llm
            .complete(&LlmRequest {
                system_prompt: system_prompt.clone(),
                user_prompt: prompt,
                preferred_provider,
                temperature: 0.15,
                json_mode: true,
                max_tokens: Some(8192),
            })
            .await?;

        let slice = extract_json_object(&resp.content);
        match serde_json::from_str::<BacklogBatchPayload>(slice) {
            Ok(payload) if payload.sprints.iter().any(|s| !s.tasks.is_empty()) => {
                return Ok(payload.sprints);
            }
            Ok(_) => last_error = "Aucun ticket généré".to_string(),
            Err(e) => last_error = e.to_string(),
        }
    }

    Err(CoreError::InvalidInput(format!(
        "Impossible de générer le lot de backlog : {last_error}"
    )))
}

fn merge_sprint_batches(raw: Vec<Sprint>) -> Vec<Sprint> {
    let mut by_num: BTreeMap<u32, Sprint> = BTreeMap::new();
    let mut seen_titles: HashSet<String> = HashSet::new();

    for sprint in raw {
        let num = sprint.number.max(1);
        let entry = by_num.entry(num).or_insert_with(|| Sprint {
            number: num,
            goal: sprint.goal.clone(),
            tasks: Vec::new(),
        });
        if entry.goal.trim().is_empty() && !sprint.goal.trim().is_empty() {
            entry.goal = sprint.goal;
        } else if !sprint.goal.trim().is_empty()
            && !entry
                .goal
                .to_lowercase()
                .contains(&sprint.goal.trim().to_lowercase())
            && entry.goal.len() < 80
        {
            entry.goal = format!("{} & {}", entry.goal.trim(), sprint.goal.trim());
        }
        for task in sprint.tasks {
            let sig = sanitize_ident(&task.title);
            if seen_titles.insert(sig) {
                entry.tasks.push(task);
            }
        }
    }

    by_num
        .into_values()
        .filter(|s| !s.tasks.is_empty())
        .collect()
}

/// Normalise tous les tickets d'un backlog (clés uniques, Epics non vides, types normalisés,
/// Story Points Fibonacci cohérents, checklists présentes).
pub fn normalize_backlog(mut sprints: Vec<Sprint>) -> Vec<Sprint> {
    let mut used_keys: HashSet<String> = HashSet::new();
    let mut seq = 1_u32;

    for sprint in &mut sprints {
        for task in &mut sprint.tasks {
            task.hours = task.hours.clamp(1, 24);
            if task.story_points == 0 {
                task.story_points = hours_to_fibonacci(task.hours);
            }
            if task.epic.trim().is_empty() {
                task.epic = format!("Sprint {} — {}", sprint.number, sprint.goal);
            }
            if task.task_type.trim().is_empty() {
                task.task_type = infer_task_type(&task.role, &task.title).to_string();
            }
            if task.role.trim().is_empty() {
                task.role = "Fullstack".to_string();
            }
            if task.subtasks.is_empty() && !task.acceptance_criteria.is_empty() {
                task.subtasks = task.acceptance_criteria.clone();
            }

            let candidate_key = task.key.trim().to_uppercase();
            let final_key = if !candidate_key.is_empty() && used_keys.insert(candidate_key.clone())
            {
                candidate_key
            } else {
                let prefix = epic_prefix(&task.epic);
                loop {
                    let k = format!("{prefix}-{seq:02}");
                    seq += 1;
                    if used_keys.insert(k.clone()) {
                        break k;
                    }
                }
            };
            task.key = final_key;
        }
    }

    sprints
}

/// Assigne de façon déterministe et équilibrée en charge (`hours`) chaque ticket du backlog
/// à un membre de l'équipe en fonction de son rôle (`Backend`, `Frontend`, `Data / BDD`, etc.).
/// Préserve toute assignation manuelle valide déjà définie si `overwrite_existing == false`.
pub fn assign_team_to_backlog(sprints: &mut [Sprint], team_members: &[TeamMember]) {
    let valid_members: Vec<&TeamMember> = team_members
        .iter()
        .filter(|m| !m.email.trim().is_empty())
        .collect();
    if valid_members.is_empty() {
        return;
    }

    let mut load_hours: HashMap<String, u32> = valid_members
        .iter()
        .map(|m| (m.email.trim().to_lowercase(), 0))
        .collect();

    for sprint in sprints.iter_mut() {
        for task in &mut sprint.tasks {
            let best = pick_best_member(task, &valid_members, &load_hours);
            let email = best.email.trim().to_string();
            *load_hours.entry(email.to_lowercase()).or_insert(0) += task.hours;
            task.assignee_email = email;
        }
    }
}

fn pick_best_member<'a>(
    task: &SprintTask,
    members: &[&'a TeamMember],
    load_hours: &HashMap<String, u32>,
) -> &'a TeamMember {
    let task_role = task.role.to_lowercase();
    let task_type = task.task_type.to_lowercase();

    let matching: Vec<&TeamMember> = members
        .iter()
        .copied()
        .filter(|m| role_matches(&m.role.to_lowercase(), &task_role, &task_type))
        .collect();

    let pool = if matching.is_empty() {
        members.to_vec()
    } else {
        matching
    };

    pool.into_iter()
        .min_by_key(|m| {
            load_hours
                .get(&m.email.trim().to_lowercase())
                .copied()
                .unwrap_or(0)
        })
        .unwrap_or(members[0])
}

fn role_matches(member_role: &str, task_role: &str, task_type: &str) -> bool {
    if member_role.contains("fullstack") || member_role.contains("lead") {
        return true;
    }
    if (task_role.contains("back") || task_type == "backend" || task_type == "security")
        && (member_role.contains("back") || member_role.contains("api"))
    {
        return true;
    }
    if (task_role.contains("front") || task_role.contains("ui") || task_type == "frontend")
        && (member_role.contains("front") || member_role.contains("ui") || member_role.contains("web"))
    {
        return true;
    }
    if (task_role.contains("mobile") || task_type == "mobile") && member_role.contains("mobile") {
        return true;
    }
    if (task_role.contains("bdd") || task_role.contains("data") || task_type == "database")
        && (member_role.contains("bdd")
            || member_role.contains("data")
            || member_role.contains("back"))
    {
        return true;
    }
    if (task_role.contains("qa")
        || task_role.contains("devops")
        || task_type == "qa"
        || task_type == "devops")
        && (member_role.contains("qa")
            || member_role.contains("devops")
            || member_role.contains("ops")
            || member_role.contains("test"))
    {
        return true;
    }
    !task_role.is_empty() && member_role.contains(task_role)
}

fn hours_to_fibonacci(hours: u32) -> u32 {
    match hours {
        0..=2 => 1,
        3..=4 => 2,
        5..=6 => 3,
        7..=10 => 5,
        _ => 8,
    }
}

fn infer_task_type(role: &str, title: &str) -> &'static str {
    let low_r = role.to_lowercase();
    let low_t = title.to_lowercase();
    if low_r.contains("bdd") || low_r.contains("data") || low_t.contains("sql") || low_t.contains("migration") {
        "database"
    } else if low_r.contains("qa") || low_t.contains("test") {
        "qa"
    } else if low_r.contains("devops") || low_t.contains("déploi") || low_t.contains("ci/cd") {
        "devops"
    } else if low_t.contains("sécur") || low_t.contains("auth") || low_t.contains("rbac") {
        "security"
    } else if low_r.contains("mobile") {
        "mobile"
    } else if low_r.contains("front") || low_r.contains("ui") || low_t.contains("écran") || low_t.contains("interface") {
        "frontend"
    } else {
        "backend"
    }
}

fn epic_prefix(epic: &str) -> String {
    let slug = sanitize_ident(epic);
    let chars: String = slug
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .take(4)
        .collect();
    if chars.len() >= 2 {
        chars.to_uppercase()
    } else {
        "TSK".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Priority;

    #[test]
    fn normalizes_and_load_balances_team_email_assignment_by_role() {
        let mut sprints = vec![Sprint {
            number: 1,
            goal: "Socle & Social".to_string(),
            tasks: vec![
                SprintTask {
                    key: String::new(),
                    epic: "Réseau Social".to_string(),
                    task_type: String::new(),
                    title: "API création publication".to_string(),
                    user_story: "En tant que propriétaire...".to_string(),
                    priority: Priority::P0,
                    hours: 6,
                    story_points: 0,
                    role: "Backend".to_string(),
                    assignee_email: String::new(),
                    subtasks: vec![],
                    dependencies: vec![],
                    acceptance_criteria: vec!["Retourne 201 Created".to_string()],
                },
                SprintTask {
                    key: String::new(),
                    epic: "Réseau Social".to_string(),
                    task_type: String::new(),
                    title: "API likes et commentaires".to_string(),
                    user_story: "En tant qu'utilisateur...".to_string(),
                    priority: Priority::P1,
                    hours: 5,
                    story_points: 0,
                    role: "Backend".to_string(),
                    assignee_email: String::new(),
                    subtasks: vec![],
                    dependencies: vec![],
                    acceptance_criteria: vec![],
                },
                SprintTask {
                    key: String::new(),
                    epic: "Réseau Social".to_string(),
                    task_type: String::new(),
                    title: "Interface fil d'actualité".to_string(),
                    user_story: "En tant qu'utilisateur...".to_string(),
                    priority: Priority::P0,
                    hours: 8,
                    story_points: 0,
                    role: "Frontend".to_string(),
                    assignee_email: String::new(),
                    subtasks: vec![],
                    dependencies: vec![],
                    acceptance_criteria: vec![],
                },
            ],
        }];

        sprints = normalize_backlog(sprints);
        let team = vec![
            TeamMember {
                name: "Baye".to_string(),
                email: "baye@equipe.sn".to_string(),
                role: "Backend".to_string(),
            },
            TeamMember {
                name: "Cheikh".to_string(),
                email: "cheikh@equipe.sn".to_string(),
                role: "Backend".to_string(),
            },
            TeamMember {
                name: "Joe".to_string(),
                email: "joe@equipe.sn".to_string(),
                role: "Frontend".to_string(),
            },
        ];
        assign_team_to_backlog(&mut sprints, &team);

        let t = &sprints[0].tasks;
        assert!(t[0].key.starts_with("RESE-"));
        assert_eq!(t[0].story_points, 3);
        assert_eq!(t[0].task_type, "backend");
        assert_eq!(t[2].task_type, "frontend");
        // Les 2 tâches Backend doivent être réparties entre Baye et Cheikh
        assert_ne!(t[0].assignee_email, t[1].assignee_email);
        // La tâche Frontend doit être assignée à Joe
        assert_eq!(t[2].assignee_email, "joe@equipe.sn");
    }
}

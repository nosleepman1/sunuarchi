use std::collections::BTreeMap;

use crate::agents::backlog_architect::normalize_backlog;
use crate::model::{
    sanitize_ident, ApiEndpoint, CostEstimateFcfa, CostLine, Priority, ProjectModel, Sprint,
    SprintTask,
};

const HOURLY_RATE_MIN_FCFA: u64 = 10_000;
const HOURLY_RATE_MAX_FCFA: u64 = 15_000;

/// Calcule une estimation budgétaire **100 % déterministe** en FCFA (zéro hallucination LLM),
/// calibrée sur la réalité des projets web/mobile PME & freelances à Dakar.
///
/// Lorsque le modèle contient un backlog de tickets détaillés (`sprints` non vides avec heures > 0),
/// la charge totale et la ventilation par Lot/Epic sont calculées **directement depuis la somme
/// exacte des tickets** afin de garantir une cohérence comptable de 100 % entre le backlog
/// Trello/ClickUp et le devis commercial.
pub fn estimate_project_fcfa(model: &ProjectModel) -> CostEstimateFcfa {
    let all_tasks: Vec<(u32, &str, &SprintTask)> = model
        .sprints
        .iter()
        .flat_map(|s| s.tasks.iter().map(move |t| (s.number, s.goal.as_str(), t)))
        .collect();

    let total_ticket_hours: u32 = all_tasks.iter().map(|(_, _, t)| t.hours).sum();

    if total_ticket_hours > 0 && all_tasks.len() >= 10 {
        let mut by_epic: BTreeMap<String, (u32, usize)> = BTreeMap::new();
        for (sprint_num, sprint_goal, task) in &all_tasks {
            let lot_name = if task.epic.trim().is_empty() {
                format!("Sprint {sprint_num} — {sprint_goal}")
            } else {
                task.epic.trim().to_string()
            };
            let entry = by_epic.entry(lot_name).or_insert((0, 0));
            entry.0 += task.hours;
            entry.1 += 1;
        }

        let breakdown: Vec<CostLine> = by_epic
            .into_iter()
            .map(|(epic, (hours, count))| CostLine {
                label: format!("{epic} ({count} ticket(s))"),
                hours,
                amount_fcfa: u64::from(hours) * HOURLY_RATE_MIN_FCFA,
            })
            .collect();

        let total_days = total_ticket_hours.div_ceil(7);
        let team_size = model.team_members.len().max(1) as u32;
        let estimated_weeks = compute_calendar_weeks(total_days, team_size);
        return CostEstimateFcfa {
            total_hours: total_ticket_hours,
            total_days,
            team_size,
            estimated_weeks,
            min_fcfa: u64::from(total_ticket_hours) * HOURLY_RATE_MIN_FCFA,
            max_fcfa: u64::from(total_ticket_hours) * HOURLY_RATE_MAX_FCFA,
            breakdown,
        };
    }

    let entity_count = model.entities.len().max(1) as u32;
    let uc_count = model.use_cases.len().max(entity_count as usize) as u32;
    let payment_gateways = model
        .local_payments
        .iter()
        .filter(|p| {
            let low = p.to_lowercase();
            low.contains("wave")
                || low.contains("orange")
                || low.contains("paydunya")
                || low.contains("free")
        })
        .count() as u32;

    let setup_db_hours = 8 + entity_count * 3;
    let backend_api_hours = 6 + uc_count * 4;
    let frontend_ui_hours = 8 + entity_count * 4;
    let payment_hours = payment_gateways * 10;
    let subtotal = setup_db_hours + backend_api_hours + frontend_ui_hours + payment_hours;
    let qa_deploy_hours = ((subtotal as f64) * 0.15).ceil() as u32;
    let total_hours = subtotal + qa_deploy_hours;
    let total_days = total_hours.div_ceil(7);

    let mut breakdown = vec![
        CostLine {
            label: format!("Conception, socle & BDD ({entity_count} entités)"),
            hours: setup_db_hours,
            amount_fcfa: u64::from(setup_db_hours) * HOURLY_RATE_MIN_FCFA,
        },
        CostLine {
            label: format!("API & logique métier ({uc_count} cas d'usage)"),
            hours: backend_api_hours,
            amount_fcfa: u64::from(backend_api_hours) * HOURLY_RATE_MIN_FCFA,
        },
        CostLine {
            label: "Interfaces utilisateur & tableaux de bord".to_string(),
            hours: frontend_ui_hours,
            amount_fcfa: u64::from(frontend_ui_hours) * HOURLY_RATE_MIN_FCFA,
        },
    ];

    if payment_hours > 0 {
        breakdown.push(CostLine {
            label: format!("Intégration paiements locaux ({payment_gateways} passerelle(s))"),
            hours: payment_hours,
            amount_fcfa: u64::from(payment_hours) * HOURLY_RATE_MIN_FCFA,
        });
    }

    breakdown.push(CostLine {
        label: "Tests, sécurité & mise en production".to_string(),
        hours: qa_deploy_hours,
        amount_fcfa: u64::from(qa_deploy_hours) * HOURLY_RATE_MIN_FCFA,
    });

    let team_size = model.team_members.len().max(1) as u32;
    let estimated_weeks = compute_calendar_weeks(total_days, team_size);
    CostEstimateFcfa {
        total_hours,
        total_days,
        team_size,
        estimated_weeks,
        min_fcfa: u64::from(total_hours) * HOURLY_RATE_MIN_FCFA,
        max_fcfa: u64::from(total_hours) * HOURLY_RATE_MAX_FCFA,
        breakdown,
    }
}

/// Estime la durée calendaire en semaines ouvrées selon le nombre de développeurs
/// (facteur d'efficacité 0.85 au-delà d'un développeur pour intégrer la coordination/revue).
fn compute_calendar_weeks(total_days: u32, team_size: u32) -> u32 {
    let effective_devs = if team_size <= 1 {
        1.0
    } else {
        1.0 + (f64::from(team_size - 1) * 0.82)
    };
    let calendar_days = (f64::from(total_days) / effective_devs).ceil() as u32;
    calendar_days.div_ceil(5).max(1)
}

/// Garantit que le `ProjectModel` contient des endpoints REST et un découpage en Sprints
/// normalisé exploitable par Trello / ClickUp / GitHub Issues même si le LLM les a omis.
pub fn enrich_sprints_and_endpoints(model: &mut ProjectModel) {
    if model.api_endpoints.is_empty() {
        for entity in &model.entities {
            let slug = sanitize_ident(&entity.name);
            model.api_endpoints.push(ApiEndpoint {
                method: "GET".to_string(),
                path: format!("/api/{slug}s"),
                summary: format!("Lister les enregistrements {}", entity.name),
            });
            model.api_endpoints.push(ApiEndpoint {
                method: "POST".to_string(),
                path: format!("/api/{slug}s"),
                summary: format!("Créer un(e) {}", entity.name),
            });
        }
    }

    if model.sprints.is_empty() {
        let mut s1_tasks = vec![SprintTask {
            key: "DB-01".to_string(),
            epic: "Socle & Base de Données".to_string(),
            task_type: "database".to_string(),
            title: "Initialiser le schéma SQLite & migrations".to_string(),
            user_story: format!(
                "En tant que développeur GL, je veux déployer la base validée de {} afin de démarrer le backend sans erreur.",
                model.name
            ),
            priority: Priority::P0,
            hours: 4,
            story_points: 2,
            role: "Data / BDD".to_string(),
            assignee_email: String::new(),
            subtasks: vec![
                "Exécuter les migrations DDL avec PRAGMA foreign_keys = ON".to_string(),
                "Charger le jeu de données fictives de test".to_string(),
            ],
            dependencies: vec![],
            acceptance_criteria: vec![
                "Toutes les tables et clés étrangères passent sans erreur".to_string(),
                "Script de données fictives exécutable".to_string(),
            ],
        }];

        let mut s2_tasks = Vec::new();
        for entity in &model.entities {
            let slug = sanitize_ident(&entity.name);
            s1_tasks.push(SprintTask {
                key: String::new(),
                epic: format!("Module {}", entity.name),
                task_type: "backend".to_string(),
                title: format!("Modèle & CRUD API : {}", entity.name),
                user_story: format!(
                    "En tant qu'utilisateur, je veux créer et consulter {} afin de gérer mon activité.",
                    entity.name
                ),
                priority: Priority::P0,
                hours: 5,
                story_points: 3,
                role: "Backend".to_string(),
                assignee_email: String::new(),
                subtasks: vec![
                    format!("Définir le schéma de validation pour {}", entity.name),
                    format!("Implémenter GET/POST /api/{slug}s"),
                    "Écrire les tests unitaires du contrôleur".to_string(),
                ],
                dependencies: vec!["DB-01".to_string()],
                acceptance_criteria: vec![format!("Endpoints GET/POST /api/{slug}s testés")],
            });
            s2_tasks.push(SprintTask {
                key: String::new(),
                epic: format!("Module {}", entity.name),
                task_type: "frontend".to_string(),
                title: format!("Interface écran : {}", entity.name),
                user_story: format!(
                    "En tant qu'utilisateur, je veux une vue claire pour gérer {} depuis l'interface.",
                    entity.name
                ),
                priority: Priority::P1,
                hours: 6,
                story_points: 3,
                role: "Frontend".to_string(),
                assignee_email: String::new(),
                subtasks: vec![
                    format!("Créer la vue liste & recherche {}", entity.name),
                    "Implémenter le formulaire avec états chargement/erreur".to_string(),
                ],
                dependencies: vec![],
                acceptance_criteria: vec![
                    "Formulaire validé et états chargement/erreur gérés".to_string()
                ],
            });
        }

        let mut s3_tasks = vec![SprintTask {
            key: String::new(),
            epic: "Qualité, Sécurité & Déploiement".to_string(),
            task_type: "qa".to_string(),
            title: "Tests d'intégration, sécurité & déploiement".to_string(),
            user_story: "En tant que chef de projet, je veux valider la sécurité et la résilience avant la mise en production.".to_string(),
            priority: Priority::P1,
            hours: 8,
            story_points: 5,
            role: "QA / DevOps".to_string(),
            assignee_email: String::new(),
            subtasks: vec![
                "Audit sécurité OWASP & contrôle des variables d'environnement".to_string(),
                "Configurer le pipeline CI/CD et la mise en production".to_string(),
            ],
            dependencies: vec![],
            acceptance_criteria: vec![
                "Aucune clé API dans le dépôt Git".to_string(),
                "Tests automatisés verts à 80 %+".to_string(),
            ],
        }];

        if !model.local_payments.is_empty() {
            s3_tasks.insert(
                0,
                SprintTask {
                    key: String::new(),
                    epic: "Paiements Locaux".to_string(),
                    task_type: "security".to_string(),
                    title: format!("Intégration paiement ({})", model.local_payments.join(", ")),
                    user_story:
                        "En tant que client au Sénégal, je veux régler facilement par mobile money."
                            .to_string(),
                    priority: Priority::P0,
                    hours: 10,
                    story_points: 5,
                    role: "Backend".to_string(),
                    assignee_email: String::new(),
                    subtasks: vec![
                        "Intégrer l'initiation de paiement sandbox".to_string(),
                        "Vérifier la signature HMAC des webhooks et l'idempotence".to_string(),
                    ],
                    dependencies: vec![],
                    acceptance_criteria: vec![
                        "Webhook signé vérifié et idempotence garantie".to_string()
                    ],
                },
            );
        }

        model.sprints = vec![
            Sprint {
                number: 1,
                goal: "Socle technique, base de données & API cœur".to_string(),
                tasks: s1_tasks,
            },
            Sprint {
                number: 2,
                goal: "Interfaces métiers & parcours utilisateurs".to_string(),
                tasks: s2_tasks,
            },
            Sprint {
                number: 3,
                goal: "Paiements locaux, tests & mise en production".to_string(),
                tasks: s3_tasks,
            },
        ];
    }

    model.sprints = normalize_backlog(std::mem::take(&mut model.sprints));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Attribute, Entity};

    #[test]
    fn calculates_deterministic_fcfa_estimate_with_wave_gateway() {
        let mut model = ProjectModel {
            name: "TontineSN".to_string(),
            summary: "Gestion de tontines digitales".to_string(),
            domain: "FinTech".to_string(),
            local_payments: vec!["Wave".to_string()],
            actors: vec![],
            use_cases: vec![],
            entities: vec![
                Entity {
                    name: "Membre".to_string(),
                    description: String::new(),
                    attributes: vec![Attribute {
                        name: "id_membre".to_string(),
                        data_type: "INT".to_string(),
                        primary_key: true,
                        nullable: false,
                        unique: true,
                    }],
                    methods: vec![],
                },
                Entity {
                    name: "Cotisation".to_string(),
                    description: String::new(),
                    attributes: vec![Attribute {
                        name: "id_cotisation".to_string(),
                        data_type: "INT".to_string(),
                        primary_key: true,
                        nullable: false,
                        unique: true,
                    }],
                    methods: vec![],
                },
            ],
            associations: vec![],
            sequence_flows: vec![],
            api_endpoints: vec![],
            sprints: vec![],
            team_members: vec![],
            tech_architecture: None,
            clarification_questions: vec![],
        };

        enrich_sprints_and_endpoints(&mut model);
        assert_eq!(model.sprints.len(), 3);
        assert_eq!(model.api_endpoints.len(), 4);

        let est = estimate_project_fcfa(&model);
        assert!(est.total_hours > 40);
        assert!(est.min_fcfa >= 400_000);
        assert!(est.max_fcfa > est.min_fcfa);
        assert!(est.breakdown.iter().any(|l| l.label.contains("paiements")));
    }

    #[test]
    fn aligns_estimate_hours_exactly_with_granular_backlog_tickets() {
        let tasks: Vec<SprintTask> = (1..=12)
            .map(|i| SprintTask {
                key: format!("MOD-{i:02}"),
                epic: if i <= 6 {
                    "Réseau Social".to_string()
                } else {
                    "Contrats & Baux".to_string()
                },
                task_type: "backend".to_string(),
                title: format!("Ticket {i}"),
                user_story: String::new(),
                priority: Priority::P0,
                hours: 5,
                story_points: 3,
                role: "Backend".to_string(),
                assignee_email: String::new(),
                subtasks: vec![],
                dependencies: vec![],
                acceptance_criteria: vec![],
            })
            .collect();

        let model = ProjectModel {
            name: "ImmoPro".to_string(),
            summary: String::new(),
            domain: "Immobilier".to_string(),
            local_payments: vec![],
            actors: vec![],
            use_cases: vec![],
            entities: vec![],
            associations: vec![],
            sequence_flows: vec![],
            api_endpoints: vec![],
            sprints: vec![Sprint {
                number: 1,
                goal: "MVP".to_string(),
                tasks,
            }],
            team_members: vec![],
            tech_architecture: None,
            clarification_questions: vec![],
        };

        let est = estimate_project_fcfa(&model);
        assert_eq!(est.total_hours, 60);
        assert_eq!(est.breakdown.len(), 2);
        assert_eq!(est.min_fcfa, 600_000);
    }
}

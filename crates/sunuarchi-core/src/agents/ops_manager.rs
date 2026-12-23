use crate::model::{
    sanitize_ident, ApiEndpoint, CostEstimateFcfa, CostLine, Priority, ProjectModel, Sprint,
    SprintTask,
};

const HOURLY_RATE_MIN_FCFA: u64 = 10_000;
const HOURLY_RATE_MAX_FCFA: u64 = 15_000;

/// Calcule une estimation budgétaire **100 % déterministe** en FCFA (zéro hallucination LLM),
/// calibrée sur la réalité des projets web/mobile PME & freelances à Dakar.
pub fn estimate_project_fcfa(model: &ProjectModel) -> CostEstimateFcfa {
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

    CostEstimateFcfa {
        total_hours,
        total_days,
        min_fcfa: u64::from(total_hours) * HOURLY_RATE_MIN_FCFA,
        max_fcfa: u64::from(total_hours) * HOURLY_RATE_MAX_FCFA,
        breakdown,
    }
}

/// Garantit que le `ProjectModel` contient des endpoints REST et un découpage en 3 Sprints
/// exploitables par Trello / GitHub Issues même si le LLM les a omis.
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
            title: "Initialiser le schéma SQLite & migrations".to_string(),
            user_story: format!(
                "En tant que développeur GL, je veux déployer la base validée de {} afin de démarrer le backend sans erreur.",
                model.name
            ),
            priority: Priority::P0,
            hours: 4,
            role: "Backend".to_string(),
            acceptance_criteria: vec![
                "Toutes les tables et clés étrangères passent sans erreur".to_string(),
                "Script de données fictives exécutable".to_string(),
            ],
        }];

        let mut s2_tasks = Vec::new();
        for entity in &model.entities {
            s1_tasks.push(SprintTask {
                title: format!("Modèle & CRUD API : {}", entity.name),
                user_story: format!(
                    "En tant qu'utilisateur, je veux créer et consulter {} afin de gérer mon activité.",
                    entity.name
                ),
                priority: Priority::P0,
                hours: 5,
                role: "Backend".to_string(),
                acceptance_criteria: vec![format!("Endpoints GET/POST /api/{}s testés", sanitize_ident(&entity.name))],
            });
            s2_tasks.push(SprintTask {
                title: format!("Interface écran : {}", entity.name),
                user_story: format!(
                    "En tant qu'utilisateur, je veux une vue claire pour gérer {} depuis l'interface.",
                    entity.name
                ),
                priority: Priority::P1,
                hours: 6,
                role: "Frontend".to_string(),
                acceptance_criteria: vec!["Formulaire validé et états chargement/erreur gérés".to_string()],
            });
        }

        let mut s3_tasks = vec![SprintTask {
            title: "Tests d'intégration, sécurité & déploiement".to_string(),
            user_story: "En tant que chef de projet, je veux valider la sécurité et la résilience avant la mise en production.".to_string(),
            priority: Priority::P1,
            hours: 8,
            role: "QA / DevOps".to_string(),
            acceptance_criteria: vec![
                "Aucune clé API dans le dépôt Git".to_string(),
                "Tests automatisés verts à 80 %+".to_string(),
            ],
        }];

        if !model.local_payments.is_empty() {
            s3_tasks.insert(
                0,
                SprintTask {
                    title: format!("Intégration paiement ({})", model.local_payments.join(", ")),
                    user_story:
                        "En tant que client au Sénégal, je veux régler facilement par mobile money."
                            .to_string(),
                    priority: Priority::P0,
                    hours: 10,
                    role: "Backend".to_string(),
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
}

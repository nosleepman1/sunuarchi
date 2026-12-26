pub mod merise_svg;
pub mod mermaid;
pub mod plantuml;
pub mod ready_to_code;
pub mod sql_gen;
pub mod staruml;

pub use ready_to_code::{
    generate_ready_to_code_pack, write_ready_to_code_pack, ReadyToCodeFile, ReadyToCodePack,
};

use crate::model::{GeneratedArtifacts, ProjectModel};

/// Génère de manière 100 % déterministe tous les artefacts (SQL, Merise SVG, Mermaid,
/// PlantUML `.puml`, StarUML `.mdj`) à partir d'un unique `ProjectModel`.
pub fn generate_all_artifacts(model: &ProjectModel) -> GeneratedArtifacts {
    let (sql_ddl, sql_seed) = sql_gen::generate_sqlite_scripts(model);
    GeneratedArtifacts {
        sql_ddl,
        sql_seed,
        merise_mcd_svg: merise_svg::generate_merise_mcd_svg(model),
        mermaid_class: mermaid::generate_mermaid_class(model),
        mermaid_er: mermaid::generate_mermaid_er(model),
        mermaid_sequence: mermaid::generate_mermaid_sequence(model),
        mermaid_activity: mermaid::generate_mermaid_activity(model),
        plantuml: plantuml::generate_plantuml(model),
        staruml_mdj: staruml::generate_staruml_mdj(model),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Actor, Association, Attribute, Cardinality, Entity, UseCase};
    use crate::storage::validate_sql_in_sandbox;

    fn sample_senegal_boutique_model() -> ProjectModel {
        ProjectModel {
            name: "BoutikKeurMassar".to_string(),
            summary: "Gestion de boutique, crédits clients et paiements Wave".to_string(),
            domain: "Commerce".to_string(),
            local_payments: vec!["Wave".to_string(), "Orange Money".to_string()],
            actors: vec![Actor {
                name: "Commerçant".to_string(),
                role: "Enregistre les ventes et encaissements".to_string(),
            }],
            use_cases: vec![UseCase {
                id: "UC1".to_string(),
                actor: "Commerçant".to_string(),
                title: "Enregistrer une vente Wave".to_string(),
                includes: vec![],
            }],
            entities: vec![
                Entity {
                    name: "Client".to_string(),
                    description: "Client de la boutique".to_string(),
                    attributes: vec![
                        Attribute {
                            name: "id_client".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: true,
                            nullable: false,
                            unique: true,
                        },
                        Attribute {
                            name: "nom".to_string(),
                            data_type: "VARCHAR(100)".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: false,
                        },
                        Attribute {
                            name: "telephone".to_string(),
                            data_type: "VARCHAR(20)".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: true,
                        },
                    ],
                    methods: vec!["calculer_solde_credit".to_string()],
                },
                Entity {
                    name: "Produit".to_string(),
                    description: "Article en stock".to_string(),
                    attributes: vec![
                        Attribute {
                            name: "id_produit".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: true,
                            nullable: false,
                            unique: true,
                        },
                        Attribute {
                            name: "libelle".to_string(),
                            data_type: "VARCHAR(120)".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: false,
                        },
                        Attribute {
                            name: "prix_fcfa".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: false,
                        },
                    ],
                    methods: vec![],
                },
                Entity {
                    name: "Vente".to_string(),
                    description: "Vente enregistrée".to_string(),
                    attributes: vec![
                        Attribute {
                            name: "id_vente".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: true,
                            nullable: false,
                            unique: true,
                        },
                        Attribute {
                            name: "montant_fcfa".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: false,
                        },
                    ],
                    methods: vec![],
                },
            ],
            associations: vec![
                Association {
                    name: "Effectuer".to_string(),
                    from_entity: "Client".to_string(),
                    from_card: Cardinality::ZeroOrMany,
                    to_entity: "Vente".to_string(),
                    to_card: Cardinality::OneOnly,
                    attributes: vec![],
                },
                Association {
                    name: "Contenir".to_string(),
                    from_entity: "Vente".to_string(),
                    from_card: Cardinality::OneOrMany,
                    to_entity: "Produit".to_string(),
                    to_card: Cardinality::ZeroOrMany,
                    attributes: vec!["quantite".to_string()],
                },
            ],
            sequence_flows: vec![],
            api_endpoints: vec![],
            sprints: vec![],
            team_members: vec![],
            tech_architecture: None,
            clarification_questions: vec![],
        }
    }

    #[test]
    fn generates_valid_sql_that_passes_sqlite_sandbox_and_all_diagrams() {
        let model = sample_senegal_boutique_model();
        let artifacts = generate_all_artifacts(&model);

        let report = validate_sql_in_sandbox(&artifacts.sql_ddl, Some(&artifacts.sql_seed), 1);
        assert!(report.valid, "SQL sandbox failed: {:?}", report.errors);
        assert!(report.tables_created.contains(&"client".to_string()));
        assert!(report.tables_created.contains(&"vente".to_string()));
        assert!(report.tables_created.contains(&"produit".to_string()));
        // Table de jointure N-N générée automatiquement
        assert!(report.tables_created.iter().any(|t| t.contains("contenir")));

        assert!(artifacts.merise_mcd_svg.starts_with("<svg"));
        assert!(artifacts.merise_mcd_svg.contains("0,n"));
        assert!(artifacts.merise_mcd_svg.contains("1,1"));
        assert!(artifacts.mermaid_class.contains("class Client"));
        assert!(artifacts.mermaid_er.contains("erDiagram"));
        assert!(artifacts.plantuml.contains("@startuml"));
        assert!(artifacts.plantuml.contains("class Vente"));

        let mdj: serde_json::Value =
            serde_json::from_str(&artifacts.staruml_mdj).expect("valid StarUML .mdj JSON");
        assert_eq!(mdj["_type"], "Project");
        assert_eq!(mdj["name"], "BoutikKeurMassar");
    }
}

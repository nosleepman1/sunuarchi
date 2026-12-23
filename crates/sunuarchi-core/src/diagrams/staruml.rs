use std::collections::HashMap;

use serde_json::{json, Value};

use crate::model::{sanitize_ident, to_pascal_case, ProjectModel};

/// Génère un fichier `.mdj` natif au format JSON officiel de **StarUML**
/// (`Project` -> `UMLModel` -> `UMLClass`, `UMLAttribute`, `UMLOperation`, `UMLAssociation`).
pub fn generate_staruml_mdj(model: &ProjectModel) -> String {
    let project_id = "SUNUARCHI_PROJ_001";
    let model_id = "SUNUARCHI_MODEL_001";

    let mut class_ids: HashMap<String, String> = HashMap::new();
    let mut owned_elements: Vec<Value> = Vec::new();

    for (idx, entity) in model.entities.iter().enumerate() {
        let cls_id = format!("SUNUARCHI_CLS_{:03}", idx + 1);
        class_ids.insert(entity.name.to_lowercase(), cls_id.clone());
        class_ids.insert(sanitize_ident(&entity.name), cls_id.clone());

        let attributes: Vec<Value> = entity
            .attributes
            .iter()
            .enumerate()
            .map(|(a_idx, attr)| {
                json!({
                    "_type": "UMLAttribute",
                    "_id": format!("{cls_id}_ATTR_{:02}", a_idx + 1),
                    "_parent": { "$ref": cls_id },
                    "name": sanitize_ident(&attr.name),
                    "type": attr.data_type,
                    "isID": attr.primary_key
                })
            })
            .collect();

        let methods = if entity.methods.is_empty() {
            vec!["create".to_string(), "update".to_string()]
        } else {
            entity.methods.clone()
        };

        let operations: Vec<Value> = methods
            .iter()
            .enumerate()
            .map(|(m_idx, m)| {
                json!({
                    "_type": "UMLOperation",
                    "_id": format!("{cls_id}_OP_{:02}", m_idx + 1),
                    "_parent": { "$ref": cls_id },
                    "name": sanitize_ident(m)
                })
            })
            .collect();

        owned_elements.push(json!({
            "_type": "UMLClass",
            "_id": cls_id,
            "_parent": { "$ref": model_id },
            "name": to_pascal_case(&entity.name),
            "documentation": entity.description,
            "attributes": attributes,
            "operations": operations,
            "ownedElements": []
        }));
    }

    for (idx, assoc) in model.associations.iter().enumerate() {
        let Some(from_id) = class_ids
            .get(&assoc.from_entity.to_lowercase())
            .or_else(|| class_ids.get(&sanitize_ident(&assoc.from_entity)))
        else {
            continue;
        };
        let Some(to_id) = class_ids
            .get(&assoc.to_entity.to_lowercase())
            .or_else(|| class_ids.get(&sanitize_ident(&assoc.to_entity)))
        else {
            continue;
        };

        let assoc_id = format!("SUNUARCHI_ASSOC_{:03}", idx + 1);
        owned_elements.push(json!({
            "_type": "UMLAssociation",
            "_id": assoc_id,
            "_parent": { "$ref": model_id },
            "name": assoc.name,
            "end1": {
                "_type": "UMLAssociationEnd",
                "_id": format!("{assoc_id}_E1"),
                "_parent": { "$ref": assoc_id },
                "reference": { "$ref": from_id },
                "multiplicity": assoc.from_card.as_uml()
            },
            "end2": {
                "_type": "UMLAssociationEnd",
                "_id": format!("{assoc_id}_E2"),
                "_parent": { "$ref": assoc_id },
                "reference": { "$ref": to_id },
                "multiplicity": assoc.to_card.as_uml()
            }
        }));
    }

    let root = json!({
        "_type": "Project",
        "_id": project_id,
        "name": model.name,
        "ownedElements": [
            {
                "_type": "UMLModel",
                "_id": model_id,
                "_parent": { "$ref": project_id },
                "name": format!("Modèle {}", model.name),
                "ownedElements": owned_elements
            }
        ]
    });

    serde_json::to_string_pretty(&root).unwrap_or_else(|_| "{}".to_string())
}

use crate::model::{sanitize_ident, to_pascal_case, ProjectModel};

/// Génère un fichier PlantUML (`.puml`) complet contenant le Diagramme de Classes
/// et les Cas d'Utilisation UML, ouvrable directement dans VS Code / IntelliJ / PlantUML.
pub fn generate_plantuml(model: &ProjectModel) -> String {
    let mut out = String::new();
    out.push_str("@startuml\n");
    out.push_str(&format!(
        "title {} - Architecture UML (SunuArchi)\n",
        model.name
    ));
    out.push_str("skinparam classAttributeIconSize 0\n");
    out.push_str("skinparam monochrome true\n\n");

    for entity in &model.entities {
        let cls = to_pascal_case(&entity.name);
        out.push_str(&format!("class {cls} {{\n"));
        for attr in &entity.attributes {
            let prefix = if attr.primary_key { "{static} +" } else { "+" };
            out.push_str(&format!(
                "  {prefix}{} : {}\n",
                sanitize_ident(&attr.name),
                attr.data_type
            ));
        }
        out.push_str("  --\n");
        if entity.methods.is_empty() {
            out.push_str("  +create()\n  +update()\n  +delete()\n");
        } else {
            for method in &entity.methods {
                out.push_str(&format!("  +{}()\n", sanitize_ident(method)));
            }
        }
        out.push_str("}\n\n");
    }

    for assoc in &model.associations {
        let from = to_pascal_case(&assoc.from_entity);
        let to = to_pascal_case(&assoc.to_entity);
        out.push_str(&format!(
            "{from} \"{}\" -- \"{}\" {to} : {}\n",
            assoc.from_card.as_uml(),
            assoc.to_card.as_uml(),
            assoc.name
        ));
    }

    if !model.actors.is_empty() && !model.use_cases.is_empty() {
        out.push_str("\n' === Cas d'utilisation ===\n");
        for actor in &model.actors {
            let alias = to_pascal_case(&actor.name);
            out.push_str(&format!("actor \"{}\" as {alias}\n", actor.name));
        }
        for uc in &model.use_cases {
            let uc_id = sanitize_ident(&uc.id).to_ascii_uppercase();
            let actor_alias = to_pascal_case(&uc.actor);
            out.push_str(&format!("usecase \"{}\" as {uc_id}\n", uc.title));
            out.push_str(&format!("{actor_alias} --> {uc_id}\n"));
        }
    }

    out.push_str("@enduml\n");
    out
}

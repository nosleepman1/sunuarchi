use crate::model::{sanitize_ident, to_pascal_case, Cardinality, ProjectModel};

/// Diagramme de Classes UML au format Mermaid (`classDiagram`).
pub fn generate_mermaid_class(model: &ProjectModel) -> String {
    let mut out = String::from("classDiagram\n");
    for entity in &model.entities {
        let cls = to_pascal_case(&entity.name);
        out.push_str(&format!("    class {cls} {{\n"));
        for attr in &entity.attributes {
            let col = sanitize_ident(&attr.name);
            let ty = sanitize_mermaid_type(&attr.data_type);
            let pk_mark = if attr.primary_key { " PK" } else { "" };
            out.push_str(&format!("        +{ty} {col}{pk_mark}\n"));
        }
        if entity.methods.is_empty() {
            out.push_str("        +create()\n        +update()\n");
        } else {
            for m in &entity.methods {
                let clean = sanitize_ident(m);
                out.push_str(&format!("        +{clean}()\n"));
            }
        }
        out.push_str("    }\n");
    }

    for assoc in &model.associations {
        let from = to_pascal_case(&assoc.from_entity);
        let to = to_pascal_case(&assoc.to_entity);
        let label = assoc.name.replace('"', "'");
        out.push_str(&format!(
            "    {from} \"{}\" --> \"{}\" {to} : {label}\n",
            assoc.from_card.as_uml(),
            assoc.to_card.as_uml()
        ));
    }
    out
}

/// Modèle Logique de Données (MLD) au format Mermaid (`erDiagram`).
pub fn generate_mermaid_er(model: &ProjectModel) -> String {
    let mut out = String::from("erDiagram\n");
    for entity in &model.entities {
        let table = sanitize_ident(&entity.name).to_ascii_uppercase();
        out.push_str(&format!("    {table} {{\n"));
        for attr in &entity.attributes {
            let col = sanitize_ident(&attr.name);
            let ty = sanitize_mermaid_type(&attr.data_type);
            let key = if attr.primary_key { " PK" } else { "" };
            out.push_str(&format!("        {ty} {col}{key}\n"));
        }
        out.push_str("    }\n");
    }

    for assoc in &model.associations {
        let from = sanitize_ident(&assoc.from_entity).to_ascii_uppercase();
        let to = sanitize_ident(&assoc.to_entity).to_ascii_uppercase();
        let left = crows_foot_left(&assoc.from_card);
        let right = crows_foot_right(&assoc.to_card);
        let label = assoc.name.replace('"', "'");
        out.push_str(&format!("    {from} {left}--{right} {to} : \"{label}\"\n"));
    }
    out
}

/// Diagramme de Séquence UML (`sequenceDiagram`).
pub fn generate_mermaid_sequence(model: &ProjectModel) -> String {
    let mut out = String::from("sequenceDiagram\n");
    if model.sequence_flows.is_empty() {
        let actor = model
            .actors
            .first()
            .map(|a| to_pascal_case(&a.name))
            .unwrap_or_else(|| "Utilisateur".to_string());
        out.push_str(&format!("    actor {actor}\n"));
        out.push_str("    participant UI as Interface\n");
        out.push_str("    participant API as BackendAPI\n");
        out.push_str("    participant DB as SQLiteDB\n");
        out.push_str(&format!("    {actor}->>UI: Soumet une opération métier\n"));
        out.push_str("    UI->>API: Requête JSON validée\n");
        out.push_str("    API->>DB: Transaction SQL\n");
        out.push_str("    DB-->>API: Confirmation\n");
        out.push_str("    API-->>UI: Réponse 200 OK\n");
        return out;
    }

    for step in &model.sequence_flows {
        let from = to_pascal_case(&step.from);
        let to = to_pascal_case(&step.to);
        let msg = step.message.replace('\n', " ");
        out.push_str(&format!("    {from}->>{to}: {msg}\n"));
    }
    out
}

/// Diagramme d'Activité UML (`flowchart TD`).
pub fn generate_mermaid_activity(model: &ProjectModel) -> String {
    let mut out = String::from("flowchart TD\n    Start([Début])\n");
    if model.use_cases.is_empty() {
        out.push_str("    Start --> A1[\"Analyser la demande\"]\n");
        out.push_str("    A1 --> A2[\"Valider les règles métier\"]\n");
        out.push_str("    A2 --> End([Fin])\n");
        return out;
    }

    let mut prev = "Start".to_string();
    for (idx, uc) in model.use_cases.iter().take(8).enumerate() {
        let node = format!("UC{}", idx + 1);
        let title = uc.title.replace('"', "'");
        out.push_str(&format!("    {prev} --> {node}[\"{title}\"]\n"));
        prev = node;
    }
    out.push_str(&format!("    {prev} --> End([Fin])\n"));
    out
}

fn sanitize_mermaid_type(raw: &str) -> String {
    let clean = sanitize_ident(raw);
    if clean.is_empty() {
        "string".to_string()
    } else {
        clean
    }
}

fn crows_foot_left(card: &Cardinality) -> &'static str {
    match card {
        Cardinality::ZeroOrOne => "|o",
        Cardinality::OneOnly => "||",
        Cardinality::ZeroOrMany => "}o",
        Cardinality::OneOrMany => "}|",
    }
}

fn crows_foot_right(card: &Cardinality) -> &'static str {
    match card {
        Cardinality::ZeroOrOne => "o|",
        Cardinality::OneOnly => "||",
        Cardinality::ZeroOrMany => "o{",
        Cardinality::OneOrMany => "|{",
    }
}

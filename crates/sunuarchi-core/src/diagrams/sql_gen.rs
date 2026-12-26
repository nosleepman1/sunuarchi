use std::collections::{HashMap, HashSet};

use crate::model::{sanitize_ident, Association, Attribute, Entity, ProjectModel};

#[derive(Debug, Clone)]
struct ForeignKeySpec {
    column: String,
    ref_table: String,
    ref_column: String,
    nullable: bool,
}

#[derive(Debug, Clone)]
struct JoinTableSpec {
    table_name: String,
    left_col: String,
    left_table: String,
    left_pk: String,
    right_col: String,
    right_table: String,
    right_pk: String,
    extra_cols: Vec<String>,
}

/// Génère `(sql_ddl, sql_seed)` déterministes, topologiquement ordonnés et tolérants aux cycles
/// pour SQLite (`PRAGMA foreign_keys = ON`), même sur des modèles complexes de 25 à 35+ entités.
pub fn generate_sqlite_scripts(model: &ProjectModel) -> (String, String) {
    let mut table_by_entity: HashMap<String, String> = HashMap::new();
    let mut pk_by_table: HashMap<String, String> = HashMap::new();
    let mut entity_by_table: HashMap<String, &Entity> = HashMap::new();
    let mut unique_tables: Vec<String> = Vec::new();
    let mut seen_tables: HashSet<String> = HashSet::new();

    for entity in &model.entities {
        let table = sanitize_ident(&entity.name);
        if !seen_tables.insert(table.clone()) {
            table_by_entity
                .entry(entity.name.to_lowercase())
                .or_insert(table);
            continue;
        }
        let pk = entity_pk_column(entity);
        table_by_entity.insert(entity.name.to_lowercase(), table.clone());
        table_by_entity.insert(table.clone(), table.clone());
        pk_by_table.insert(table.clone(), pk);
        entity_by_table.insert(table.clone(), entity);
        unique_tables.push(table);
    }

    let mut fks_by_table: HashMap<String, Vec<ForeignKeySpec>> = HashMap::new();
    let mut join_tables: Vec<JoinTableSpec> = Vec::new();
    let mut seen_joins: HashSet<String> = seen_tables.clone();

    for assoc in &model.associations {
        classify_association(
            assoc,
            &table_by_entity,
            &pk_by_table,
            &mut fks_by_table,
            &mut join_tables,
            &mut seen_joins,
        );
    }

    let ordered_tables = topological_sort_tables(&unique_tables, &fks_by_table);
    let table_rank: HashMap<String, usize> = ordered_tables
        .iter()
        .enumerate()
        .map(|(idx, t)| (t.clone(), idx))
        .collect();

    let mut ddl = String::from(
        "-- Généré automatiquement par SunuArchi (SQLite)\nPRAGMA foreign_keys = ON;\n\n",
    );
    let mut seed =
        String::from("-- Données fictives de validation (aucune donnée personnelle réelle)\n");

    for (idx, table) in ordered_tables.iter().enumerate() {
        let Some(entity) = entity_by_table.get(table) else {
            continue;
        };
        let fks = fks_by_table.get(table).cloned().unwrap_or_default();
        let back_edges: HashSet<String> = fks
            .iter()
            .filter(|fk| table_rank.get(&fk.ref_table).is_none_or(|&r| r >= idx))
            .map(|fk| fk.column.clone())
            .collect();

        append_create_table(&mut ddl, table, entity, &fks, &back_edges);
        append_seed_inserts(&mut seed, table, entity, &fks, &back_edges);
    }

    for jt in &join_tables {
        append_join_table(&mut ddl, jt);
        append_join_seed(&mut seed, jt);
    }

    (ddl, seed)
}

pub fn entity_pk_column(entity: &Entity) -> String {
    entity
        .attributes
        .iter()
        .find(|a| a.primary_key)
        .map(|a| sanitize_ident(&a.name))
        .unwrap_or_else(|| format!("id_{}", sanitize_ident(&entity.name)))
}

fn allocate_fk_column(
    existing: &[ForeignKeySpec],
    ref_table: &str,
    assoc_name: &str,
) -> Option<String> {
    let base = format!("{ref_table}_id");
    if !existing.iter().any(|fk| fk.column == base) {
        return Some(base);
    }
    let assoc_slug = sanitize_ident(assoc_name);
    let disambiguated = format!("{ref_table}_{assoc_slug}_id");
    if !existing.iter().any(|fk| fk.column == disambiguated) {
        return Some(disambiguated);
    }
    None
}

fn classify_association(
    assoc: &Association,
    table_by_entity: &HashMap<String, String>,
    pk_by_table: &HashMap<String, String>,
    fks_by_table: &mut HashMap<String, Vec<ForeignKeySpec>>,
    join_tables: &mut Vec<JoinTableSpec>,
    seen_joins: &mut HashSet<String>,
) {
    let from_key = assoc.from_entity.to_lowercase();
    let to_key = assoc.to_entity.to_lowercase();
    let Some(from_table) = table_by_entity
        .get(&from_key)
        .or_else(|| table_by_entity.get(&sanitize_ident(&assoc.from_entity)))
    else {
        return;
    };
    let Some(to_table) = table_by_entity
        .get(&to_key)
        .or_else(|| table_by_entity.get(&sanitize_ident(&assoc.to_entity)))
    else {
        return;
    };

    let from_pk = pk_by_table
        .get(from_table)
        .cloned()
        .unwrap_or_else(|| format!("id_{from_table}"));
    let to_pk = pk_by_table
        .get(to_table)
        .cloned()
        .unwrap_or_else(|| format!("id_{to_table}"));

    if assoc.from_card.is_many() && assoc.to_card.is_many() {
        let base_jt = sanitize_ident(&format!("{}_{}_{}", from_table, assoc.name, to_table));
        let mut jt_name = base_jt.clone();
        let mut suffix = 2_u32;
        while !seen_joins.insert(jt_name.clone()) {
            jt_name = format!("{base_jt}_rel_{suffix}");
            suffix += 1;
        }
        let left_col = format!("{from_table}_id");
        let right_col = if from_table == to_table {
            format!("{to_table}_target_id")
        } else {
            format!("{to_table}_id")
        };
        let mut extra_seen: HashSet<String> =
            [left_col.clone(), right_col.clone()].into_iter().collect();
        let extra_cols: Vec<String> = assoc
            .attributes
            .iter()
            .map(|a| sanitize_ident(a))
            .filter(|c| extra_seen.insert(c.clone()))
            .collect();
        join_tables.push(JoinTableSpec {
            table_name: jt_name,
            left_col,
            left_table: from_table.clone(),
            left_pk: from_pk,
            right_col,
            right_table: to_table.clone(),
            right_pk: to_pk,
            extra_cols,
        });
    } else if assoc.from_card.is_many() && !assoc.to_card.is_many() {
        // 1 (from) -> N (to) : la FK va sur `to_table`
        if from_table != to_table {
            let entry = fks_by_table.entry(to_table.clone()).or_default();
            if let Some(col) = allocate_fk_column(entry, from_table, &assoc.name) {
                entry.push(ForeignKeySpec {
                    column: col,
                    ref_table: from_table.clone(),
                    ref_column: from_pk,
                    nullable: assoc.to_card.as_merise().starts_with('0'),
                });
            }
        }
    } else {
        // N (from) -> 1 (to) ou 1 <-> 1 : la FK va sur `from_table`
        if from_table != to_table {
            let entry = fks_by_table.entry(from_table.clone()).or_default();
            if let Some(col) = allocate_fk_column(entry, to_table, &assoc.name) {
                entry.push(ForeignKeySpec {
                    column: col,
                    ref_table: to_table.clone(),
                    ref_column: to_pk,
                    nullable: assoc.from_card.as_merise().starts_with('0'),
                });
            }
        }
    }
}

fn topological_sort_tables(
    tables: &[String],
    fks_by_table: &HashMap<String, Vec<ForeignKeySpec>>,
) -> Vec<String> {
    let mut visited = HashSet::new();
    let mut visiting = HashSet::new();
    let mut order = Vec::with_capacity(tables.len());

    fn visit(
        table: &str,
        fks_by_table: &HashMap<String, Vec<ForeignKeySpec>>,
        visited: &mut HashSet<String>,
        visiting: &mut HashSet<String>,
        order: &mut Vec<String>,
    ) {
        if visited.contains(table) || visiting.contains(table) {
            return;
        }
        visiting.insert(table.to_string());
        if let Some(fks) = fks_by_table.get(table) {
            for fk in fks {
                visit(&fk.ref_table, fks_by_table, visited, visiting, order);
            }
        }
        visiting.remove(table);
        visited.insert(table.to_string());
        order.push(table.to_string());
    }

    for table in tables {
        visit(table, fks_by_table, &mut visited, &mut visiting, &mut order);
    }
    order
}

fn sqlite_type(raw: &str) -> &'static str {
    let upper = raw.to_ascii_uppercase();
    if upper.contains("INT") || upper.contains("BOOL") {
        "INTEGER"
    } else if upper.contains("FLOAT")
        || upper.contains("DOUBLE")
        || upper.contains("DEC")
        || upper.contains("NUM")
        || upper.contains("REAL")
    {
        "REAL"
    } else {
        "TEXT"
    }
}

fn append_create_table(
    ddl: &mut String,
    table: &str,
    entity: &Entity,
    fks: &[ForeignKeySpec],
    back_edges: &HashSet<String>,
) {
    let mut lines: Vec<String> = Vec::new();
    let mut existing_cols: HashSet<String> = HashSet::new();
    let fk_cols: HashMap<&str, &ForeignKeySpec> =
        fks.iter().map(|fk| (fk.column.as_str(), fk)).collect();
    let has_explicit_pk = entity.attributes.iter().any(|a| a.primary_key);

    if !has_explicit_pk {
        let pk = format!("id_{table}");
        existing_cols.insert(pk.clone());
        lines.push(format!("    {pk} INTEGER PRIMARY KEY"));
    }

    for attr in &entity.attributes {
        let col = sanitize_ident(&attr.name);
        if !existing_cols.insert(col.clone()) {
            continue;
        }
        let matching_fk = fk_cols.get(col.as_str()).copied();
        let is_back_edge = back_edges.contains(&col);
        let sql_ty = if attr.primary_key || matching_fk.is_some() {
            "INTEGER"
        } else {
            sqlite_type(&attr.data_type)
        };
        let mut def = format!("    {col} {sql_ty}");
        if attr.primary_key {
            def.push_str(" PRIMARY KEY");
        } else {
            let nullable = attr.nullable
                || is_back_edge
                || matching_fk.is_some_and(|fk| fk.nullable);
            if !nullable {
                def.push_str(" NOT NULL");
            }
            if attr.unique && matching_fk.is_none() {
                def.push_str(" UNIQUE");
            }
        }
        lines.push(def);
    }

    for fk in fks {
        let is_back_edge = back_edges.contains(&fk.column);
        if existing_cols.insert(fk.column.clone()) {
            let null_clause = if fk.nullable || is_back_edge {
                ""
            } else {
                " NOT NULL"
            };
            lines.push(format!("    {} INTEGER{null_clause}", fk.column));
        }
    }

    for fk in fks {
        lines.push(format!(
            "    FOREIGN KEY ({}) REFERENCES {}({}) ON DELETE CASCADE",
            fk.column, fk.ref_table, fk.ref_column
        ));
    }

    ddl.push_str(&format!(
        "CREATE TABLE {table} (\n{}\n);\n\n",
        lines.join(",\n")
    ));
}

fn append_seed_inserts(
    seed: &mut String,
    table: &str,
    entity: &Entity,
    fks: &[ForeignKeySpec],
    back_edges: &HashSet<String>,
) {
    let has_explicit_pk = entity.attributes.iter().any(|a| a.primary_key);
    let fk_col_set: HashSet<&str> = fks.iter().map(|fk| fk.column.as_str()).collect();
    let mut cols: Vec<String> = Vec::new();
    let mut col_types: Vec<(String, &'static str, bool)> = Vec::new();
    let mut seen = HashSet::new();

    if !has_explicit_pk {
        let pk = format!("id_{table}");
        seen.insert(pk.clone());
        cols.push(pk.clone());
        col_types.push((pk, "INTEGER", true));
    }

    for attr in &entity.attributes {
        let col = sanitize_ident(&attr.name);
        if !seen.insert(col.clone()) {
            continue;
        }
        let ty = if attr.primary_key {
            "INTEGER"
        } else if back_edges.contains(&col) {
            "NULL_FK"
        } else if fk_col_set.contains(col.as_str()) {
            "FK"
        } else {
            sqlite_type(&attr.data_type)
        };
        cols.push(col.clone());
        col_types.push((col, ty, attr.primary_key));
    }

    for fk in fks {
        if seen.insert(fk.column.clone()) {
            let ty = if back_edges.contains(&fk.column) {
                "NULL_FK"
            } else {
                "FK"
            };
            cols.push(fk.column.clone());
            col_types.push((fk.column.clone(), ty, false));
        }
    }

    for row_idx in 1..=2_u32 {
        let values: Vec<String> = col_types
            .iter()
            .map(|(col, ty, is_pk)| sample_value(col, ty, *is_pk, row_idx))
            .collect();
        seed.push_str(&format!(
            "INSERT INTO {table} ({}) VALUES ({});\n",
            cols.join(", "),
            values.join(", ")
        ));
    }
}

fn sample_value(col: &str, ty: &str, is_pk: bool, row_idx: u32) -> String {
    if ty == "NULL_FK" {
        return "NULL".to_string();
    }
    if is_pk || ty == "FK" {
        return row_idx.to_string();
    }
    match ty {
        "INTEGER" => {
            if col.contains("montant") || col.contains("prix") || col.contains("fcfa") {
                (row_idx * 12_500).to_string()
            } else if col.contains("quantite") || col.contains("stock") {
                (row_idx * 10).to_string()
            } else {
                row_idx.to_string()
            }
        }
        "REAL" => format!("{}.5", row_idx * 1000),
        _ => {
            if col.contains("email") || col.contains("mail") {
                format!("'demo{row_idx}@exemple.sn'")
            } else if col.contains("tel") || col.contains("phone") {
                format!("'+22177000000{row_idx}'")
            } else if col.contains("date") {
                format!("'2026-12-2{row_idx}'")
            } else if col.contains("nom") {
                if row_idx == 1 {
                    "'Moussa Diop'".to_string()
                } else {
                    "'Aminata Ndiaye'".to_string()
                }
            } else if col.contains("statut") || col.contains("status") {
                if row_idx == 1 {
                    "'ACTIF'".to_string()
                } else {
                    "'EN_ATTENTE'".to_string()
                }
            } else {
                format!("'{col}_demo_{row_idx}'")
            }
        }
    }
}

fn append_join_table(ddl: &mut String, jt: &JoinTableSpec) {
    let mut lines = vec![
        format!("    {} INTEGER NOT NULL", jt.left_col),
        format!("    {} INTEGER NOT NULL", jt.right_col),
    ];
    for extra in &jt.extra_cols {
        if extra != &jt.left_col && extra != &jt.right_col {
            lines.push(format!("    {extra} TEXT"));
        }
    }
    lines.push(format!(
        "    PRIMARY KEY ({}, {})",
        jt.left_col, jt.right_col
    ));
    lines.push(format!(
        "    FOREIGN KEY ({}) REFERENCES {}({}) ON DELETE CASCADE",
        jt.left_col, jt.left_table, jt.left_pk
    ));
    lines.push(format!(
        "    FOREIGN KEY ({}) REFERENCES {}({}) ON DELETE CASCADE",
        jt.right_col, jt.right_table, jt.right_pk
    ));
    ddl.push_str(&format!(
        "CREATE TABLE {} (\n{}\n);\n\n",
        jt.table_name,
        lines.join(",\n")
    ));
}

fn append_join_seed(seed: &mut String, jt: &JoinTableSpec) {
    seed.push_str(&format!(
        "INSERT INTO {} ({}, {}) VALUES (1, 1);\n",
        jt.table_name, jt.left_col, jt.right_col
    ));
}

#[allow(dead_code)]
fn _unused_attr(_: &Attribute) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Cardinality;
    use crate::storage::validate_sql_in_sandbox;

    #[test]
    fn handles_cyclic_fks_and_dual_role_associations_cleanly_in_sqlite() {
        let model = ProjectModel {
            name: "ImmoSocialSN".to_string(),
            summary: "Test cycles & double rôles".to_string(),
            domain: "Immobilier".to_string(),
            local_payments: vec!["Wave".to_string()],
            actors: vec![],
            use_cases: vec![],
            entities: vec![
                Entity {
                    name: "Utilisateur".to_string(),
                    description: String::new(),
                    attributes: vec![
                        Attribute {
                            name: "id_utilisateur".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: true,
                            nullable: false,
                            unique: true,
                        },
                        Attribute {
                            name: "statut".to_string(),
                            data_type: "VARCHAR(30)".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: true,
                        },
                    ],
                    methods: vec![],
                },
                Entity {
                    name: "ContratBail".to_string(),
                    description: String::new(),
                    attributes: vec![
                        Attribute {
                            name: "id_contrat".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: true,
                            nullable: false,
                            unique: true,
                        },
                        // Attribut collisionnant volontairement avec une FK TEXT
                        Attribute {
                            name: "utilisateur_id".to_string(),
                            data_type: "VARCHAR(36)".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: false,
                        },
                    ],
                    methods: vec![],
                },
                Entity {
                    name: "Bien".to_string(),
                    description: String::new(),
                    attributes: vec![Attribute {
                        name: "id_bien".to_string(),
                        data_type: "INT".to_string(),
                        primary_key: true,
                        nullable: false,
                        unique: true,
                    }],
                    methods: vec![],
                },
            ],
            associations: vec![
                // Double association Utilisateur -> ContratBail (bailleur + locataire)
                Association {
                    name: "SignerBailleur".to_string(),
                    from_entity: "Utilisateur".to_string(),
                    from_card: Cardinality::ZeroOrMany,
                    to_entity: "ContratBail".to_string(),
                    to_card: Cardinality::OneOnly,
                    attributes: vec![],
                },
                Association {
                    name: "SignerLocataire".to_string(),
                    from_entity: "Utilisateur".to_string(),
                    from_card: Cardinality::ZeroOrMany,
                    to_entity: "ContratBail".to_string(),
                    to_card: Cardinality::OneOnly,
                    attributes: vec![],
                },
                // Cycle volontaire Bien <-> ContratBail
                Association {
                    name: "PorterSur".to_string(),
                    from_entity: "Bien".to_string(),
                    from_card: Cardinality::ZeroOrMany,
                    to_entity: "ContratBail".to_string(),
                    to_card: Cardinality::OneOnly,
                    attributes: vec![],
                },
                Association {
                    name: "ReferenceBailActif".to_string(),
                    from_entity: "ContratBail".to_string(),
                    from_card: Cardinality::ZeroOrMany,
                    to_entity: "Bien".to_string(),
                    to_card: Cardinality::ZeroOrOne,
                    attributes: vec![],
                },
            ],
            sequence_flows: vec![],
            api_endpoints: vec![],
            sprints: vec![],
            team_members: vec![],
            tech_architecture: None,
            clarification_questions: vec![],
        };

        let (ddl, seed) = generate_sqlite_scripts(&model);
        let report = validate_sql_in_sandbox(&ddl, Some(&seed), 1);
        assert!(report.valid, "SQL sandbox failed: {:?}", report.errors);
        assert!(ddl.contains("utilisateur_id"));
        assert!(ddl.contains("utilisateur_signerlocataire_id"));
    }
}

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

/// Génère `(sql_ddl, sql_seed)` déterministes et topologiquement ordonnés pour SQLite.
pub fn generate_sqlite_scripts(model: &ProjectModel) -> (String, String) {
    let mut table_by_entity: HashMap<String, String> = HashMap::new();
    let mut pk_by_table: HashMap<String, String> = HashMap::new();
    let mut entity_by_table: HashMap<String, &Entity> = HashMap::new();

    for entity in &model.entities {
        let table = sanitize_ident(&entity.name);
        let pk = entity_pk_column(entity);
        table_by_entity.insert(entity.name.to_lowercase(), table.clone());
        table_by_entity.insert(table.clone(), table.clone());
        pk_by_table.insert(table.clone(), pk);
        entity_by_table.insert(table, entity);
    }

    let mut fks_by_table: HashMap<String, Vec<ForeignKeySpec>> = HashMap::new();
    let mut join_tables: Vec<JoinTableSpec> = Vec::new();
    let mut seen_joins: HashSet<String> = HashSet::new();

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

    let ordered_tables = topological_sort_tables(&model.entities, &fks_by_table);

    let mut ddl = String::from(
        "-- Généré automatiquement par SunuArchi (SQLite)\nPRAGMA foreign_keys = ON;\n\n",
    );
    let mut seed =
        String::from("-- Données fictives de validation (aucune donnée personnelle réelle)\n");

    for table in &ordered_tables {
        let Some(entity) = entity_by_table.get(table) else {
            continue;
        };
        let fks = fks_by_table.get(table).cloned().unwrap_or_default();
        append_create_table(&mut ddl, table, entity, &fks);
        append_seed_inserts(&mut seed, table, entity, &fks);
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
        let mut jt_name = sanitize_ident(&format!("{}_{}_{}", from_table, assoc.name, to_table));
        if seen_joins.contains(&jt_name) {
            jt_name = format!("{jt_name}_rel");
        }
        seen_joins.insert(jt_name.clone());
        let left_col = format!("{from_table}_id");
        let right_col = if from_table == to_table {
            format!("{to_table}_target_id")
        } else {
            format!("{to_table}_id")
        };
        join_tables.push(JoinTableSpec {
            table_name: jt_name,
            left_col,
            left_table: from_table.clone(),
            left_pk: from_pk,
            right_col,
            right_table: to_table.clone(),
            right_pk: to_pk,
            extra_cols: assoc.attributes.iter().map(|a| sanitize_ident(a)).collect(),
        });
    } else if assoc.from_card.is_many() && !assoc.to_card.is_many() {
        // 1 (from) -> N (to) : la FK va sur `to_table`
        if from_table != to_table {
            let col = format!("{from_table}_id");
            let entry = fks_by_table.entry(to_table.clone()).or_default();
            if !entry.iter().any(|fk| fk.column == col) {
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
            let col = format!("{to_table}_id");
            let entry = fks_by_table.entry(from_table.clone()).or_default();
            if !entry.iter().any(|fk| fk.column == col) {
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
    entities: &[Entity],
    fks_by_table: &HashMap<String, Vec<ForeignKeySpec>>,
) -> Vec<String> {
    let tables: Vec<String> = entities.iter().map(|e| sanitize_ident(&e.name)).collect();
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

    for table in &tables {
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

fn append_create_table(ddl: &mut String, table: &str, entity: &Entity, fks: &[ForeignKeySpec]) {
    let mut lines: Vec<String> = Vec::new();
    let mut existing_cols: HashSet<String> = HashSet::new();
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
        let sql_ty = if attr.primary_key {
            "INTEGER"
        } else {
            sqlite_type(&attr.data_type)
        };
        let mut def = format!("    {col} {sql_ty}");
        if attr.primary_key {
            def.push_str(" PRIMARY KEY");
        } else {
            if !attr.nullable {
                def.push_str(" NOT NULL");
            }
            if attr.unique {
                def.push_str(" UNIQUE");
            }
        }
        lines.push(def);
    }

    for fk in fks {
        if existing_cols.insert(fk.column.clone()) {
            let null_clause = if fk.nullable { "" } else { " NOT NULL" };
            lines.push(format!("    {} INTEGER{null_clause}", fk.column));
        }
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

fn append_seed_inserts(seed: &mut String, table: &str, entity: &Entity, fks: &[ForeignKeySpec]) {
    let has_explicit_pk = entity.attributes.iter().any(|a| a.primary_key);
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
        } else {
            sqlite_type(&attr.data_type)
        };
        cols.push(col.clone());
        col_types.push((col, ty, attr.primary_key));
    }

    for fk in fks {
        if seen.insert(fk.column.clone()) {
            cols.push(fk.column.clone());
            col_types.push((fk.column.clone(), "FK", false));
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
                "'ACTIF'".to_string()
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

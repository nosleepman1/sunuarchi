use rusqlite::limits::Limit;
use rusqlite::Connection;

use crate::model::SqlValidationReport;

/// Exécute réellement un script DDL (+ données fictives optionnelles) dans une base SQLite
/// isolée en mémoire (`:memory:`) avec `PRAGMA foreign_keys = ON`.
///
/// Ne modifie JAMAIS la base persistante `sunuarchi.db`.
pub fn validate_sql_in_sandbox(
    ddl_sql: &str,
    seed_sql: Option<&str>,
    attempts: u32,
) -> SqlValidationReport {
    let mut errors = Vec::new();

    let conn = match Connection::open_in_memory() {
        Ok(c) => c,
        Err(e) => {
            return SqlValidationReport {
                valid: false,
                attempts,
                tables_created: Vec::new(),
                rows_inserted: 0,
                sample_checks_passed: 0,
                errors: vec![format!("Impossible d'ouvrir la sandbox SQLite : {e}")],
            };
        }
    };

    // Bloque toute commande `ATTACH DATABASE` au niveau du moteur SQLite.
    conn.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0);

    if let Err(e) = conn.execute_batch("PRAGMA foreign_keys = ON;") {
        errors.push(format!("Activation foreign_keys impossible : {e}"));
    }

    if let Err(e) = conn.execute_batch(ddl_sql) {
        errors.push(format!("Erreur DDL SQLite : {e}"));
        return SqlValidationReport {
            valid: false,
            attempts,
            tables_created: Vec::new(),
            rows_inserted: 0,
            sample_checks_passed: 0,
            errors,
        };
    }

    let tables_created = list_user_tables(&conn);
    if tables_created.is_empty() {
        errors.push("Aucune table n'a été créée par le script SQL.".to_string());
        return SqlValidationReport {
            valid: false,
            attempts,
            tables_created,
            rows_inserted: 0,
            sample_checks_passed: 0,
            errors,
        };
    }

    if let Some(seed) = seed_sql {
        let trimmed = seed.trim();
        if !trimmed.is_empty() {
            if let Err(e) = conn.execute_batch(trimmed) {
                errors.push(format!("Erreur insertion données de test : {e}"));
            }
        }
    }

    let mut rows_inserted: usize = 0;
    let mut sample_checks_passed: usize = 0;
    for table in &tables_created {
        let escaped_table = table.replace('"', "\"\"");
        let query = format!("SELECT COUNT(*) FROM \"{escaped_table}\"");
        match conn.query_row(&query, [], |row| row.get::<_, i64>(0)) {
            Ok(count) => {
                rows_inserted += count.max(0) as usize;
                sample_checks_passed += 1;
            }
            Err(e) => errors.push(format!("Erreur SELECT sur {table} : {e}")),
        }
    }

    SqlValidationReport {
        valid: errors.is_empty(),
        attempts,
        tables_created,
        rows_inserted,
        sample_checks_passed,
        errors,
    }
}

fn list_user_tables(conn: &Connection) -> Vec<String> {
    let mut stmt = match conn.prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name ASC",
    ) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };

    stmt.query_map([], |row| row.get::<_, String>(0))
        .ok()
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_good_ddl_and_seed_with_foreign_keys() {
        let ddl = r#"
            CREATE TABLE client (
                id_client INTEGER PRIMARY KEY,
                nom TEXT NOT NULL
            );
            CREATE TABLE commande (
                id_commande INTEGER PRIMARY KEY,
                montant_fcfa INTEGER NOT NULL,
                id_client INTEGER NOT NULL,
                FOREIGN KEY (id_client) REFERENCES client(id_client)
            );
        "#;
        let seed = r#"
            INSERT INTO client (id_client, nom) VALUES (1, 'Moussa Diop');
            INSERT INTO commande (id_commande, montant_fcfa, id_client) VALUES (1, 15000, 1);
        "#;

        let report = validate_sql_in_sandbox(ddl, Some(seed), 1);
        assert!(report.valid, "errors: {:?}", report.errors);
        assert_eq!(report.tables_created, vec!["client", "commande"]);
        assert_eq!(report.rows_inserted, 2);
        assert_eq!(report.sample_checks_passed, 2);
    }

    #[test]
    fn catches_broken_sql_syntax_and_fk_violations() {
        let bad_ddl = "CREATE TABL client (id INTEGER PRIMARY KEY);";
        let report = validate_sql_in_sandbox(bad_ddl, None, 1);
        assert!(!report.valid);
        assert!(!report.errors.is_empty());

        let valid_ddl = r#"
            CREATE TABLE client (id INTEGER PRIMARY KEY);
            CREATE TABLE vente (id INTEGER PRIMARY KEY, client_id INTEGER, FOREIGN KEY (client_id) REFERENCES client(id));
        "#;
        let bad_seed = "INSERT INTO vente (id, client_id) VALUES (1, 999);";
        let fk_report = validate_sql_in_sandbox(valid_ddl, Some(bad_seed), 1);
        assert!(!fk_report.valid);
        assert!(fk_report.errors[0].contains("FOREIGN KEY"));
    }

    #[test]
    fn blocks_attach_database_inside_memory_sandbox() {
        let evil_ddl = r#"
            ATTACH DATABASE './sunuarchi_evil_sandbox_test.db' AS prod;
            CREATE TABLE client (id INTEGER PRIMARY KEY);
        "#;
        let report = validate_sql_in_sandbox(evil_ddl, None, 1);
        assert!(!report.valid);
        assert!(!report.errors.is_empty());
        assert!(!std::path::Path::new("./sunuarchi_evil_sandbox_test.db").exists());
    }
}

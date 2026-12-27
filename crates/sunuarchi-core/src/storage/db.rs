use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::model::{AgentStepLog, GeneratedArtifacts, Sprint};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRecord {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub domain: String,
    pub budget_min_fcfa: u64,
    pub budget_max_fcfa: u64,
    #[serde(default)]
    pub workspace_dir: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub provider: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageRecord {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub agent_name: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRecord {
    pub id: String,
    pub project_id: String,
    pub version: u32,
    pub kind: String,
    pub content: String,
    pub sql_valid: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: String,
    pub project_id: String,
    pub sprint_num: u32,
    pub title: String,
    pub user_story: String,
    pub priority: String,
    pub hours: u32,
    pub role: String,
    pub trello_url: Option<String>,
    pub github_url: Option<String>,
}

const SCHEMA_SQL: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    summary TEXT NOT NULL,
    domain TEXT NOT NULL DEFAULT '',
    budget_min_fcfa INTEGER NOT NULL DEFAULT 0,
    budget_max_fcfa INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    title TEXT NOT NULL,
    provider TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    role TEXT NOT NULL,
    agent_name TEXT NOT NULL DEFAULT '',
    content TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS artifacts (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    version INTEGER NOT NULL,
    kind TEXT NOT NULL,
    content TEXT NOT NULL,
    sql_valid INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS sprints_tasks (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    sprint_num INTEGER NOT NULL,
    title TEXT NOT NULL,
    user_story TEXT NOT NULL,
    priority TEXT NOT NULL,
    hours INTEGER NOT NULL,
    role TEXT NOT NULL,
    trello_url TEXT,
    github_url TEXT,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS tool_logs (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    agent TEXT NOT NULL,
    tool TEXT NOT NULL,
    status TEXT NOT NULL,
    duration_ms INTEGER NOT NULL,
    detail TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE
);
"#;

/// Données consolidées à persister atomiquement à la fin d'une analyse SunuArchi.
pub struct FullAnalysisPersist<'a> {
    /// Nom du projet.
    pub name: &'a str,
    /// Résumé fonctionnel du projet.
    pub summary: &'a str,
    /// Domaine métier.
    pub domain: &'a str,
    /// Estimation basse en FCFA.
    pub budget_min_fcfa: u64,
    /// Estimation haute en FCFA.
    pub budget_max_fcfa: u64,
    /// Fournisseur LLM utilisé pour l'architecture.
    pub provider: &'a str,
    /// Besoin brut saisi par l'utilisateur.
    pub user_need: &'a str,
    /// Modèle JSON sérialisé.
    pub model_json: &'a str,
    /// Ensemble des artefacts déterministes générés.
    pub artifacts: &'a GeneratedArtifacts,
    /// Indique si le script SQL a passé la sandbox SQLite.
    pub sql_valid: bool,
    /// Sprints Agile générés.
    pub sprints: &'a [Sprint],
    /// Journaux d'exécution des agents.
    pub step_logs: &'a [AgentStepLog],
}

/// Base de données locale persistante (`sunuarchi.db`) sauvegardant projets,
/// sessions, messages, versions de diagrammes, sprints et journaux d'outils.
pub struct LocalStore {
    conn: Connection,
}

impl LocalStore {
    pub fn open(path: impl AsRef<Path>) -> CoreResult<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> CoreResult<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> CoreResult<Self> {
        conn.execute_batch(SCHEMA_SQL)?;
        // Migration additive sûre pour les bases existantes sans colonne workspace_dir.
        let _ = conn.execute("ALTER TABLE projects ADD COLUMN workspace_dir TEXT", []);
        Ok(Self { conn })
    }

    pub fn create_project(
        &self,
        name: &str,
        summary: &str,
        domain: &str,
        budget_min_fcfa: u64,
        budget_max_fcfa: u64,
    ) -> CoreResult<ProjectRecord> {
        self.create_project_with_workspace(name, summary, domain, budget_min_fcfa, budget_max_fcfa, None)
    }

    pub fn create_project_with_workspace(
        &self,
        name: &str,
        summary: &str,
        domain: &str,
        budget_min_fcfa: u64,
        budget_max_fcfa: u64,
        workspace_dir: Option<&str>,
    ) -> CoreResult<ProjectRecord> {
        let now = Utc::now().to_rfc3339();
        let clean_ws = workspace_dir
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let record = ProjectRecord {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            summary: summary.to_string(),
            domain: domain.to_string(),
            budget_min_fcfa,
            budget_max_fcfa,
            workspace_dir: clean_ws.clone(),
            created_at: now.clone(),
            updated_at: now,
        };
        self.conn.execute(
            "INSERT INTO projects (id, name, summary, domain, budget_min_fcfa, budget_max_fcfa, workspace_dir, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                record.id,
                record.name,
                record.summary,
                record.domain,
                record.budget_min_fcfa as i64,
                record.budget_max_fcfa as i64,
                record.workspace_dir,
                record.created_at,
                record.updated_at
            ],
        )?;
        Ok(record)
    }

    /// Associe (ou dissocie) un répertoire local du PC (`workspace_dir`) à un projet existant.
    pub fn set_project_workspace(
        &self,
        project_id: &str,
        workspace_dir: Option<&str>,
    ) -> CoreResult<ProjectRecord> {
        let clean_ws = workspace_dir
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let now = Utc::now().to_rfc3339();
        let affected = self.conn.execute(
            "UPDATE projects SET workspace_dir = ?1, updated_at = ?2 WHERE id = ?3",
            params![clean_ws, now, project_id],
        )?;
        if affected == 0 {
            return Err(CoreError::NotFound(format!(
                "Projet introuvable: {project_id}"
            )));
        }
        self.get_project(project_id)?
            .ok_or_else(|| CoreError::NotFound(format!("Projet introuvable: {project_id}")))
    }

    pub fn list_projects(&self) -> CoreResult<Vec<ProjectRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, summary, domain, budget_min_fcfa, budget_max_fcfa, workspace_dir, created_at, updated_at
             FROM projects ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ProjectRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                summary: row.get(2)?,
                domain: row.get(3)?,
                budget_min_fcfa: row.get::<_, i64>(4)?.max(0) as u64,
                budget_max_fcfa: row.get::<_, i64>(5)?.max(0) as u64,
                workspace_dir: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Récupère un projet par son identifiant unique, ou `Ok(None)` s'il n'existe pas.
    ///
    /// # Errors
    /// Retourne une erreur SQLite si la requête échoue.
    pub fn get_project(&self, project_id: &str) -> CoreResult<Option<ProjectRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, summary, domain, budget_min_fcfa, budget_max_fcfa, workspace_dir, created_at, updated_at
             FROM projects WHERE id = ?1",
        )?;
        stmt.query_row(params![project_id], |row| {
            Ok(ProjectRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                summary: row.get(2)?,
                domain: row.get(3)?,
                budget_min_fcfa: row.get::<_, i64>(4)?.max(0) as u64,
                budget_max_fcfa: row.get::<_, i64>(5)?.max(0) as u64,
                workspace_dir: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })
        .optional()
        .map_err(Into::into)
    }

    pub fn create_session(
        &self,
        project_id: &str,
        title: &str,
        provider: &str,
    ) -> CoreResult<SessionRecord> {
        let record = SessionRecord {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.to_string(),
            title: title.to_string(),
            provider: provider.to_string(),
            status: "completed".to_string(),
            created_at: Utc::now().to_rfc3339(),
        };
        self.conn.execute(
            "INSERT INTO sessions (id, project_id, title, provider, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                record.id,
                record.project_id,
                record.title,
                record.provider,
                record.status,
                record.created_at
            ],
        )?;
        Ok(record)
    }

    pub fn list_sessions(&self, project_id: &str) -> CoreResult<Vec<SessionRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, title, provider, status, created_at
             FROM sessions WHERE project_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            Ok(SessionRecord {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                provider: row.get(3)?,
                status: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Récupère la session la plus récente d'un projet donné, ou `Ok(None)` s'il n'en possède pas.
    ///
    /// # Errors
    /// Retourne une erreur SQLite si la requête échoue.
    pub fn get_latest_session(&self, project_id: &str) -> CoreResult<Option<SessionRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, title, provider, status, created_at
             FROM sessions WHERE project_id = ?1 ORDER BY created_at DESC, rowid DESC LIMIT 1",
        )?;
        stmt.query_row(params![project_id], |row| {
            Ok(SessionRecord {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                provider: row.get(3)?,
                status: row.get(4)?,
                created_at: row.get(5)?,
            })
        })
        .optional()
        .map_err(Into::into)
    }

    pub fn append_message(
        &self,
        session_id: &str,
        role: &str,
        agent_name: &str,
        content: &str,
    ) -> CoreResult<MessageRecord> {
        let record = MessageRecord {
            id: Uuid::new_v4().to_string(),
            session_id: session_id.to_string(),
            role: role.to_string(),
            agent_name: agent_name.to_string(),
            content: content.to_string(),
            created_at: Utc::now().to_rfc3339(),
        };
        self.conn.execute(
            "INSERT INTO messages (id, session_id, role, agent_name, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                record.id,
                record.session_id,
                record.role,
                record.agent_name,
                record.content,
                record.created_at
            ],
        )?;
        Ok(record)
    }

    pub fn get_messages(&self, session_id: &str) -> CoreResult<Vec<MessageRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session_id, role, agent_name, content, created_at
             FROM messages WHERE session_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map(params![session_id], |row| {
            Ok(MessageRecord {
                id: row.get(0)?,
                session_id: row.get(1)?,
                role: row.get(2)?,
                agent_name: row.get(3)?,
                content: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn save_artifact(
        &self,
        project_id: &str,
        kind: &str,
        content: &str,
        sql_valid: bool,
    ) -> CoreResult<ArtifactRecord> {
        let next_version: u32 = self.conn.query_row(
            "SELECT COALESCE(MAX(version), 0) + 1 FROM artifacts WHERE project_id = ?1 AND kind = ?2",
            params![project_id, kind],
            |row| row.get(0),
        )?;
        let record = ArtifactRecord {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.to_string(),
            version: next_version,
            kind: kind.to_string(),
            content: content.to_string(),
            sql_valid,
            created_at: Utc::now().to_rfc3339(),
        };
        self.conn.execute(
            "INSERT INTO artifacts (id, project_id, version, kind, content, sql_valid, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                record.id,
                record.project_id,
                record.version,
                record.kind,
                record.content,
                if record.sql_valid { 1 } else { 0 },
                record.created_at
            ],
        )?;
        Ok(record)
    }

    /// Sauvegarde tous les artefacts d'une génération dans la base locale.
    pub fn save_generated_artifacts(
        &self,
        project_id: &str,
        model_json: &str,
        artifacts: &GeneratedArtifacts,
        sql_valid: bool,
    ) -> CoreResult<()> {
        let items = [
            ("model_json", model_json),
            ("sql_ddl", &artifacts.sql_ddl),
            ("sql_seed", &artifacts.sql_seed),
            ("merise_mcd_svg", &artifacts.merise_mcd_svg),
            ("mermaid_class", &artifacts.mermaid_class),
            ("mermaid_er", &artifacts.mermaid_er),
            ("mermaid_sequence", &artifacts.mermaid_sequence),
            ("mermaid_activity", &artifacts.mermaid_activity),
            ("plantuml", &artifacts.plantuml),
            ("staruml_mdj", &artifacts.staruml_mdj),
        ];
        for (kind, content) in items {
            self.save_artifact(project_id, kind, content, sql_valid)?;
        }
        Ok(())
    }

    pub fn get_artifacts(&self, project_id: &str) -> CoreResult<Vec<ArtifactRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, version, kind, content, sql_valid, created_at
             FROM artifacts WHERE project_id = ?1 ORDER BY kind ASC, version DESC",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            Ok(ArtifactRecord {
                id: row.get(0)?,
                project_id: row.get(1)?,
                version: row.get(2)?,
                kind: row.get(3)?,
                content: row.get(4)?,
                sql_valid: row.get::<_, i64>(5)? != 0,
                created_at: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn save_sprints(
        &self,
        project_id: &str,
        sprints: &[Sprint],
    ) -> CoreResult<Vec<TaskRecord>> {
        let mut saved = Vec::new();
        for sprint in sprints {
            for task in &sprint.tasks {
                let rec = TaskRecord {
                    id: Uuid::new_v4().to_string(),
                    project_id: project_id.to_string(),
                    sprint_num: sprint.number,
                    title: task.title.clone(),
                    user_story: task.user_story.clone(),
                    priority: task.priority.as_str().to_string(),
                    hours: task.hours,
                    role: task.role.clone(),
                    trello_url: None,
                    github_url: None,
                };
                self.conn.execute(
                    "INSERT INTO sprints_tasks (id, project_id, sprint_num, title, user_story, priority, hours, role)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        rec.id,
                        rec.project_id,
                        rec.sprint_num,
                        rec.title,
                        rec.user_story,
                        rec.priority,
                        rec.hours,
                        rec.role
                    ],
                )?;
                saved.push(rec);
            }
        }
        Ok(saved)
    }

    pub fn list_tasks(&self, project_id: &str) -> CoreResult<Vec<TaskRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, sprint_num, title, user_story, priority, hours, role, trello_url, github_url
             FROM sprints_tasks WHERE project_id = ?1 ORDER BY sprint_num ASC, priority ASC",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            Ok(TaskRecord {
                id: row.get(0)?,
                project_id: row.get(1)?,
                sprint_num: row.get(2)?,
                title: row.get(3)?,
                user_story: row.get(4)?,
                priority: row.get(5)?,
                hours: row.get(6)?,
                role: row.get(7)?,
                trello_url: row.get(8)?,
                github_url: row.get(9)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn append_tool_logs(&self, session_id: &str, logs: &[AgentStepLog]) -> CoreResult<()> {
        let now = Utc::now().to_rfc3339();
        for log in logs {
            self.conn.execute(
                "INSERT INTO tool_logs (id, session_id, agent, tool, status, duration_ms, detail, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    Uuid::new_v4().to_string(),
                    session_id,
                    log.agent,
                    log.tool,
                    log.status,
                    log.duration_ms as i64,
                    log.detail,
                    now
                ],
            )?;
        }
        Ok(())
    }

    pub fn get_tool_logs(&self, session_id: &str) -> CoreResult<Vec<AgentStepLog>> {
        let mut stmt = self.conn.prepare(
            "SELECT agent, tool, status, duration_ms, detail
             FROM tool_logs WHERE session_id = ?1 ORDER BY rowid ASC",
        )?;
        let rows = stmt.query_map(params![session_id], |row| {
            Ok(AgentStepLog {
                agent: row.get(0)?,
                tool: row.get(1)?,
                status: row.get(2)?,
                duration_ms: row.get::<_, i64>(3)?.max(0) as u64,
                detail: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Persiste atomiquement l'intégralité d'une analyse (projet, session, messages,
    /// artefacts versionnés, tâches Agile et journaux d'outils) dans une seule transaction SQLite.
    ///
    /// Si une étape échoue, toute la transaction est annulée afin d'éviter un projet partiel.
    ///
    /// # Errors
    /// Retourne une erreur SQLite si la transaction ou l'une des insertions échoue.
    pub fn save_full_analysis(
        &mut self,
        data: &FullAnalysisPersist<'_>,
    ) -> CoreResult<(String, String)> {
        let tx = self.conn.transaction()?;
        let now = Utc::now().to_rfc3339();
        let project_id = Uuid::new_v4().to_string();
        let session_id = Uuid::new_v4().to_string();

        tx.execute(
            "INSERT INTO projects (id, name, summary, domain, budget_min_fcfa, budget_max_fcfa, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                project_id,
                data.name,
                data.summary,
                data.domain,
                data.budget_min_fcfa as i64,
                data.budget_max_fcfa as i64,
                now,
                now
            ],
        )?;

        tx.execute(
            "INSERT INTO sessions (id, project_id, title, provider, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                session_id,
                project_id,
                format!("Analyse — {}", data.name),
                data.provider,
                "completed",
                now
            ],
        )?;

        tx.execute(
            "INSERT INTO messages (id, session_id, role, agent_name, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                session_id,
                "user",
                "",
                data.user_need,
                now
            ],
        )?;

        tx.execute(
            "INSERT INTO messages (id, session_id, role, agent_name, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                session_id,
                "assistant",
                "Architecte GL",
                data.summary,
                now
            ],
        )?;

        let artifact_items = [
            ("model_json", data.model_json),
            ("sql_ddl", &data.artifacts.sql_ddl),
            ("sql_seed", &data.artifacts.sql_seed),
            ("merise_mcd_svg", &data.artifacts.merise_mcd_svg),
            ("mermaid_class", &data.artifacts.mermaid_class),
            ("mermaid_er", &data.artifacts.mermaid_er),
            ("mermaid_sequence", &data.artifacts.mermaid_sequence),
            ("mermaid_activity", &data.artifacts.mermaid_activity),
            ("plantuml", &data.artifacts.plantuml),
            ("staruml_mdj", &data.artifacts.staruml_mdj),
        ];
        let sql_valid_int = if data.sql_valid { 1 } else { 0 };
        for (kind, content) in artifact_items {
            let next_version: u32 = tx.query_row(
                "SELECT COALESCE(MAX(version), 0) + 1 FROM artifacts WHERE project_id = ?1 AND kind = ?2",
                params![project_id, kind],
                |row| row.get(0),
            )?;
            tx.execute(
                "INSERT INTO artifacts (id, project_id, version, kind, content, sql_valid, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    Uuid::new_v4().to_string(),
                    project_id,
                    next_version,
                    kind,
                    content,
                    sql_valid_int,
                    now
                ],
            )?;
        }

        for sprint in data.sprints {
            for task in &sprint.tasks {
                tx.execute(
                    "INSERT INTO sprints_tasks (id, project_id, sprint_num, title, user_story, priority, hours, role)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        Uuid::new_v4().to_string(),
                        project_id,
                        sprint.number,
                        task.title,
                        task.user_story,
                        task.priority.as_str(),
                        task.hours,
                        task.role
                    ],
                )?;
            }
        }

        for log in data.step_logs {
            tx.execute(
                "INSERT INTO tool_logs (id, session_id, agent, tool, status, duration_ms, detail, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    Uuid::new_v4().to_string(),
                    session_id,
                    log.agent,
                    log.tool,
                    log.status,
                    log.duration_ms as i64,
                    log.detail,
                    now
                ],
            )?;
        }

        tx.commit()?;
        Ok((project_id, session_id))
    }

    /// Renomme un projet existant et met à jour son horodatage `updated_at`.
    ///
    /// # Errors
    /// Retourne [`CoreError::InvalidInput`] si le nom est vide ou trop long (> 120 car.),
    /// ou [`CoreError::NotFound`] si l'identifiant est inconnu.
    pub fn rename_project(&self, project_id: &str, new_name: &str) -> CoreResult<ProjectRecord> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() || trimmed.chars().count() > 120 {
            return Err(CoreError::InvalidInput(
                "Le nom du projet doit contenir entre 1 et 120 caractères.".to_string(),
            ));
        }
        let now = Utc::now().to_rfc3339();
        let affected = self.conn.execute(
            "UPDATE projects SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![trimmed, now, project_id],
        )?;
        if affected == 0 {
            return Err(CoreError::NotFound(format!(
                "Projet introuvable : {project_id}"
            )));
        }
        self.get_project(project_id)?
            .ok_or_else(|| CoreError::NotFound(format!("Projet introuvable : {project_id}")))
    }

    /// Supprime définitivement un projet et toutes ses données liées (sessions, artefacts,
    /// tâches et journaux d'outils via `ON DELETE CASCADE`).
    ///
    /// # Errors
    /// Retourne [`CoreError::NotFound`] si le projet n'existe pas.
    pub fn delete_project(&self, project_id: &str) -> CoreResult<()> {
        let affected = self
            .conn
            .execute("DELETE FROM projects WHERE id = ?1", params![project_id])?;
        if affected == 0 {
            return Err(CoreError::NotFound(format!(
                "Projet introuvable : {project_id}"
            )));
        }
        Ok(())
    }

    /// Persiste atomiquement une itération (raffinement) sur un projet existant :
    /// met à jour le projet, crée une nouvelle session, incrémente la version de chaque artefact
    /// (préservant l'historique v1, v2, …), rafraîchit les tâches Agile et journalise les agents.
    ///
    /// # Errors
    /// Retourne [`CoreError::NotFound`] si `project_id` est inconnu ou une erreur SQLite.
    pub fn save_refinement_analysis(
        &mut self,
        project_id: &str,
        data: &FullAnalysisPersist<'_>,
    ) -> CoreResult<String> {
        let tx = self.conn.transaction()?;
        let now = Utc::now().to_rfc3339();
        let updated = tx.execute(
            "UPDATE projects
             SET name = ?1, summary = ?2, domain = ?3, budget_min_fcfa = ?4, budget_max_fcfa = ?5, updated_at = ?6
             WHERE id = ?7",
            params![
                data.name,
                data.summary,
                data.domain,
                data.budget_min_fcfa as i64,
                data.budget_max_fcfa as i64,
                now,
                project_id
            ],
        )?;
        if updated == 0 {
            return Err(CoreError::NotFound(format!(
                "Projet introuvable : {project_id}"
            )));
        }

        let session_id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO sessions (id, project_id, title, provider, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                session_id,
                project_id,
                format!("Itération — {}", data.name),
                data.provider,
                "completed",
                now
            ],
        )?;

        tx.execute(
            "INSERT INTO messages (id, session_id, role, agent_name, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                session_id,
                "user",
                "",
                data.user_need,
                now
            ],
        )?;
        tx.execute(
            "INSERT INTO messages (id, session_id, role, agent_name, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                session_id,
                "assistant",
                "Architecte GL",
                data.summary,
                now
            ],
        )?;

        let artifact_items = [
            ("model_json", data.model_json),
            ("sql_ddl", &data.artifacts.sql_ddl),
            ("sql_seed", &data.artifacts.sql_seed),
            ("merise_mcd_svg", &data.artifacts.merise_mcd_svg),
            ("mermaid_class", &data.artifacts.mermaid_class),
            ("mermaid_er", &data.artifacts.mermaid_er),
            ("mermaid_sequence", &data.artifacts.mermaid_sequence),
            ("mermaid_activity", &data.artifacts.mermaid_activity),
            ("plantuml", &data.artifacts.plantuml),
            ("staruml_mdj", &data.artifacts.staruml_mdj),
        ];
        let sql_valid_int = if data.sql_valid { 1 } else { 0 };
        for (kind, content) in artifact_items {
            let next_version: u32 = tx.query_row(
                "SELECT COALESCE(MAX(version), 0) + 1 FROM artifacts WHERE project_id = ?1 AND kind = ?2",
                params![project_id, kind],
                |row| row.get(0),
            )?;
            tx.execute(
                "INSERT INTO artifacts (id, project_id, version, kind, content, sql_valid, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    Uuid::new_v4().to_string(),
                    project_id,
                    next_version,
                    kind,
                    content,
                    sql_valid_int,
                    now
                ],
            )?;
        }

        tx.execute(
            "DELETE FROM sprints_tasks WHERE project_id = ?1",
            params![project_id],
        )?;
        for sprint in data.sprints {
            for task in &sprint.tasks {
                tx.execute(
                    "INSERT INTO sprints_tasks (id, project_id, sprint_num, title, user_story, priority, hours, role)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        Uuid::new_v4().to_string(),
                        project_id,
                        sprint.number,
                        task.title,
                        task.user_story,
                        task.priority.as_str(),
                        task.hours,
                        task.role
                    ],
                )?;
            }
        }

        for log in data.step_logs {
            tx.execute(
                "INSERT INTO tool_logs (id, session_id, agent, tool, status, duration_ms, detail, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    Uuid::new_v4().to_string(),
                    session_id,
                    log.agent,
                    log.tool,
                    log.status,
                    log.duration_ms as i64,
                    log.detail,
                    now
                ],
            )?;
        }

        tx.commit()?;
        Ok(session_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Priority, SprintTask};

    #[test]
    fn persists_projects_sessions_versioned_artifacts_and_logs() {
        let store = LocalStore::open_in_memory().expect("in-memory store");
        let project = store
            .create_project(
                "PharmacieDakar",
                "Gestion de garde",
                "Santé",
                450_000,
                650_000,
            )
            .expect("create project");
        assert_eq!(store.list_projects().expect("list").len(), 1);

        let session = store
            .create_session(&project.id, "Analyse v1", "groq")
            .expect("create session");
        store
            .append_message(&session.id, "user", "", "Je veux une app de pharmacie")
            .expect("append user msg");
        store
            .append_message(&session.id, "assistant", "Architecte", "Modèle prêt")
            .expect("append bot msg");
        assert_eq!(store.get_messages(&session.id).expect("msgs").len(), 2);

        let v1 = store
            .save_artifact(&project.id, "sql_ddl", "CREATE TABLE a (id INT);", true)
            .expect("v1");
        let v2 = store
            .save_artifact(
                &project.id,
                "sql_ddl",
                "CREATE TABLE a (id INT PRIMARY KEY);",
                true,
            )
            .expect("v2");
        assert_eq!(v1.version, 1);
        assert_eq!(v2.version, 2);

        let sprints = vec![Sprint {
            number: 1,
            goal: "Socle BDD".to_string(),
            tasks: vec![SprintTask {
                title: "Créer les tables".to_string(),
                user_story: "En tant que dev...".to_string(),
                priority: Priority::P0,
                hours: 4,
                role: "Backend".to_string(),
                acceptance_criteria: vec!["0 erreur SQLite".to_string()],
                ..Default::default()
            }],
        }];
        let tasks = store.save_sprints(&project.id, &sprints).expect("sprints");
        assert_eq!(tasks.len(), 1);
        assert_eq!(store.list_tasks(&project.id).expect("tasks").len(), 1);

        store
            .append_tool_logs(
                &session.id,
                &[AgentStepLog {
                    agent: "Ingénieur BDD".to_string(),
                    tool: "sql_sandbox".to_string(),
                    status: "ok".to_string(),
                    duration_ms: 12,
                    detail: "3 tables créées".to_string(),
                }],
            )
            .expect("logs");
        assert_eq!(store.get_tool_logs(&session.id).expect("get logs").len(), 1);
    }

    #[test]
    fn gets_project_and_latest_session_reliably() {
        let store = LocalStore::open_in_memory().expect("in-memory store");
        assert!(store.get_project("missing-id").expect("query").is_none());
        assert!(store
            .get_latest_session("missing-id")
            .expect("query")
            .is_none());

        let project = store
            .create_project(
                "SunuBoutik",
                "Gestion boutique",
                "Commerce",
                300_000,
                500_000,
            )
            .expect("create project");
        let fetched = store
            .get_project(&project.id)
            .expect("get project")
            .expect("project exists");
        assert_eq!(fetched.id, project.id);
        assert_eq!(fetched.name, "SunuBoutik");

        let s1 = store
            .create_session(&project.id, "Session 1", "groq")
            .expect("s1");
        let s2 = store
            .create_session(&project.id, "Session 2", "deepseek")
            .expect("s2");
        assert_ne!(s1.id, s2.id);

        let latest = store
            .get_latest_session(&project.id)
            .expect("latest session")
            .expect("session exists");
        assert_eq!(latest.id, s2.id);
        assert_eq!(latest.provider, "deepseek");
    }

    #[test]
    fn saves_full_analysis_atomically_in_single_transaction() {
        let mut store = LocalStore::open_in_memory().expect("in-memory store");
        let artifacts = GeneratedArtifacts {
            sql_ddl: "CREATE TABLE a (id INT PRIMARY KEY);".to_string(),
            sql_seed: "INSERT INTO a VALUES (1);".to_string(),
            merise_mcd_svg: "<svg/>".to_string(),
            mermaid_class: "classDiagram".to_string(),
            mermaid_er: "erDiagram".to_string(),
            mermaid_sequence: "sequenceDiagram".to_string(),
            mermaid_activity: "flowchart TD".to_string(),
            plantuml: "@startuml\n@enduml".to_string(),
            staruml_mdj: "{}".to_string(),
        };
        let sprints = vec![Sprint {
            number: 1,
            goal: "Socle".to_string(),
            tasks: vec![SprintTask {
                title: "Init".to_string(),
                user_story: "En tant que dev".to_string(),
                priority: Priority::P0,
                hours: 4,
                role: "Backend".to_string(),
                acceptance_criteria: vec!["OK".to_string()],
                ..Default::default()
            }],
        }];
        let logs = vec![AgentStepLog {
            agent: "Orchestrateur".to_string(),
            tool: "scope_guard".to_string(),
            status: "ok".to_string(),
            duration_ms: 5,
            detail: "OK".to_string(),
        }];

        let (project_id, session_id) = store
            .save_full_analysis(&FullAnalysisPersist {
                name: "AtomicSN",
                summary: "Test transactionnel",
                domain: "GL",
                budget_min_fcfa: 100_000,
                budget_max_fcfa: 200_000,
                provider: "Mock",
                user_need: "Besoin test",
                model_json: "{}",
                artifacts: &artifacts,
                sql_valid: true,
                sprints: &sprints,
                step_logs: &logs,
            })
            .expect("atomic save must succeed");

        assert!(store.get_project(&project_id).expect("project").is_some());
        assert_eq!(
            store
                .get_latest_session(&project_id)
                .expect("session")
                .expect("exists")
                .id,
            session_id
        );
        assert_eq!(store.get_messages(&session_id).expect("msgs").len(), 2);
        assert_eq!(store.get_artifacts(&project_id).expect("arts").len(), 10);
        assert_eq!(store.list_tasks(&project_id).expect("tasks").len(), 1);
        assert_eq!(store.get_tool_logs(&session_id).expect("logs").len(), 1);
    }

    #[test]
    fn renames_refines_versions_and_deletes_project_with_cascade() {
        let mut store = LocalStore::open_in_memory().expect("db");
        let artifacts = GeneratedArtifacts {
            sql_ddl: "CREATE TABLE t (id INTEGER PRIMARY KEY);".to_string(),
            sql_seed: String::new(),
            merise_mcd_svg: "<svg/>".to_string(),
            mermaid_class: "classDiagram".to_string(),
            mermaid_er: "erDiagram".to_string(),
            mermaid_sequence: "sequenceDiagram".to_string(),
            mermaid_activity: "flowchart TD".to_string(),
            plantuml: "@startuml\n@enduml".to_string(),
            staruml_mdj: "{}".to_string(),
        };
        let sprints = vec![Sprint {
            number: 1,
            goal: "V1".to_string(),
            tasks: vec![SprintTask {
                title: "Init".to_string(),
                user_story: "Story".to_string(),
                priority: Priority::P0,
                hours: 4,
                role: "Backend".to_string(),
                acceptance_criteria: vec![],
                ..Default::default()
            }],
        }];
        let logs = vec![AgentStepLog {
            agent: "Orchestrateur".to_string(),
            tool: "scope_guard".to_string(),
            status: "ok".to_string(),
            duration_ms: 10,
            detail: "OK".to_string(),
        }];

        let (project_id, _) = store
            .save_full_analysis(&FullAnalysisPersist {
                name: "InitialSN",
                summary: "V1",
                domain: "GL",
                budget_min_fcfa: 100_000,
                budget_max_fcfa: 150_000,
                provider: "Mock",
                user_need: "Besoin V1",
                model_json: r#"{"v":1}"#,
                artifacts: &artifacts,
                sql_valid: true,
                sprints: &sprints,
                step_logs: &logs,
            })
            .expect("initial save");

        let renamed = store
            .rename_project(&project_id, "  SunuMarket Pro  ")
            .expect("rename");
        assert_eq!(renamed.name, "SunuMarket Pro");
        assert!(store.rename_project(&project_id, "   ").is_err());

        let refined_session = store
            .save_refinement_analysis(
                &project_id,
                &FullAnalysisPersist {
                    name: "SunuMarket Pro",
                    summary: "V2 avec Livreur",
                    domain: "E-commerce",
                    budget_min_fcfa: 200_000,
                    budget_max_fcfa: 300_000,
                    provider: "Mock",
                    user_need: "Ajoute une table Livreur",
                    model_json: r#"{"v":2}"#,
                    artifacts: &artifacts,
                    sql_valid: true,
                    sprints: &sprints,
                    step_logs: &logs,
                },
            )
            .expect("refinement save");

        assert_eq!(store.list_sessions(&project_id).expect("sessions").len(), 2);
        assert_eq!(
            store
                .get_latest_session(&project_id)
                .expect("latest")
                .expect("some")
                .id,
            refined_session
        );
        // 10 artefacts v1 + 10 artefacts v2 = 20 artefacts versionnés
        let all_arts = store.get_artifacts(&project_id).expect("arts");
        assert_eq!(all_arts.len(), 20);
        let latest_model = all_arts
            .iter()
            .find(|a| a.kind == "model_json")
            .expect("model_json");
        assert_eq!(latest_model.version, 2);
        assert_eq!(latest_model.content, r#"{"v":2}"#);

        store.delete_project(&project_id).expect("delete");
        assert!(store.get_project(&project_id).expect("gone").is_none());
        assert!(store.get_artifacts(&project_id).expect("empty").is_empty());
        assert!(matches!(
            store.delete_project(&project_id),
            Err(CoreError::NotFound(_))
        ));
    }
}

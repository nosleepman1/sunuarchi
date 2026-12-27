use std::path::{Path, PathBuf};

/// Charge les instructions Markdown (`prompts/*.md`) et la base métier (`knowledge/*.md`)
/// au runtime, avec des valeurs de secours embarquées si un fichier est absent ou vide.
#[derive(Debug, Clone)]
pub struct PromptLoader {
    workspace_root: PathBuf,
}

impl PromptLoader {
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            workspace_root: workspace_root.into(),
        }
    }

    /// Charge un fichier dans `prompts/<filename>`, ou renvoie `fallback` si absent/vide.
    pub fn load_prompt(&self, filename: &str, fallback: &str) -> String {
        self.read_non_empty(self.workspace_root.join("prompts").join(filename))
            .unwrap_or_else(|| fallback.to_string())
    }

    /// Charge et concatène plusieurs fichiers de `knowledge/` s'ils existent.
    pub fn load_knowledge(&self, filenames: &[&str]) -> String {
        let mut sections = Vec::new();
        for name in filenames {
            let path = self.workspace_root.join("knowledge").join(name);
            if let Some(content) = self.read_non_empty(path) {
                sections.push(format!("### Connaissance : {name}\n{content}"));
            }
        }
        sections.join("\n\n")
    }

    /// Détecte de manière déterministe le domaine métier du brief et charge uniquement le
    /// playbook spécialisé correspondant (`knowledge/domains/<domaine>.md`) pour éviter
    /// tout gaspillage de tokens.
    pub fn load_domain_playbook(&self, brief: &str) -> String {
        let Some(filename) = detect_domain_playbook_file(brief) else {
            return String::new();
        };
        let path = self
            .workspace_root
            .join("knowledge")
            .join("domains")
            .join(filename);
        self.read_non_empty(path)
            .map(|content| format!("### Playbook Domaine ({filename})\n{content}"))
            .unwrap_or_default()
    }

    fn read_non_empty(&self, path: PathBuf) -> Option<String> {
        read_trimmed(&path)
    }

    pub fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }
}

fn read_trimmed(path: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Détecte le fichier playbook métier correspondant au brief utilisateur (0 appel LLM).
pub fn detect_domain_playbook_file(brief: &str) -> Option<&'static str> {
    let low = brief.to_lowercase();
    let rules: &[(&str, &[&str])] = &[
        (
            "immobilier.md",
            &[
                "immobilier",
                "locatif",
                "locative",
                "loyer",
                "bail",
                "bailleur",
                "locataire",
                "appartement",
                "villa",
                "agence immobili",
            ],
        ),
        (
            "ecommerce.md",
            &[
                "e-commerce",
                "ecommerce",
                "marketplace",
                "boutique",
                "panier",
                "catalogue",
                "vendeur",
                "produit",
                "commande",
            ],
        ),
        (
            "edtech.md",
            &[
                "edtech",
                "école",
                "ecole",
                "étudiant",
                "etudiant",
                "université",
                "universite",
                "formation",
                "cours",
                "scolarit",
                "bulletin",
                "stage",
                "soutenance",
            ],
        ),
        (
            "sante.md",
            &[
                "clinique",
                "hôpital",
                "hopital",
                "santé",
                "sante",
                "médecin",
                "medecin",
                "patient",
                "pharmacie",
                "ordonnance",
                "consultation",
            ],
        ),
        (
            "fintech.md",
            &[
                "fintech",
                "banque",
                "microfinance",
                "portefeuille",
                "wallet",
                "tontine",
                "crédit",
                "credit",
                "virement",
                "kyc",
            ],
        ),
        (
            "logistique.md",
            &[
                "logistique",
                "livraison",
                "livreur",
                "colis",
                "transport",
                "flotte",
                "entrepôt",
                "entrepot",
                "expédition",
            ],
        ),
    ];

    let mut best: Option<(&'static str, usize)> = None;
    for (file, keywords) in rules {
        let hits = keywords.iter().filter(|kw| low.contains(**kw)).count();
        if hits > 0 && best.is_none_or(|(_, prev)| hits > prev) {
            best = Some((file, hits));
        }
    }
    best.map(|(file, _)| file)
}

pub const DEFAULT_ORCHESTRATOR_PROMPT: &str = "\
Tu es l'Agent Orchestrateur de SunuArchi (Génie Logiciel, Sénégal / ISI).
Ta mission :
1. Vérifier si la demande concerne bien la conception, l'analyse, la modélisation, la base de données ou la planification d'un projet logiciel.
2. Si la demande est hors-sujet (cuisine, politique, piratage, question sans rapport avec le logiciel), réponds STRICTEMENT en JSON :
   {\"in_scope\": false, \"reason\": \"explication courte et polie en français\", \"refined_brief\": \"\", \"clarification_questions\": []}
3. Sinon, reformule clairement le besoin technique et propose 2 à 3 questions de clarification utiles (rôles, paiement Wave/Orange Money, règles métier) en JSON STRICT :
   {\"in_scope\": true, \"reason\": \"\", \"refined_brief\": \"...\", \"clarification_questions\": [\"...\"]}
Ne renvoie AUCUN texte hors du JSON.";

pub const DEFAULT_ARCHITECT_PROMPT: &str = "\
Tu es l'Agent Architecte Génie Logiciel de SunuArchi (normes Merise ISI & UML).
À partir du besoin fourni, produis UNIQUEMENT un objet JSON valide respectant strictement le schéma ProjectModel :
- name (string), summary (string), domain (string), local_payments (array of string)
- actors: [{name, role}]
- use_cases: [{id, actor, title, includes}]
- entities: [{name, description, attributes: [{name, data_type, primary_key, nullable, unique}], methods}]
- associations: [{name, from_entity, from_card, to_entity, to_card, attributes}]
  ATTENTION : from_card et to_card doivent être STRICTEMENT parmi \"0,1\", \"1,1\", \"0,n\", \"1,n\".
- sequence_flows: [{from, to, message}]
- api_endpoints: [{method, path, summary}]
- sprints: [{number, goal, tasks: [{title, user_story, priority, hours, role, acceptance_criteria}]}]
  ATTENTION : priority doit être \"P0\", \"P1\" ou \"P2\", et acceptance_criteria doit TOUJOURS être un tableau JSON de chaînes (ex. [\"Critère 1\", \"Critère 2\"]), jamais une chaîne isolée.
- clarification_questions: [string]
Chaque entité doit posséder exactement un attribut primary_key: true de type INT ou INTEGER.
Ne renvoie AUCUN markdown, uniquement le JSON brut.";

pub const DEFAULT_SQL_FIXER_PROMPT: &str = "\
Tu es l'Agent Ingénieur BDD SQLite de SunuArchi.
Le script SQL précédent a échoué lors de son exécution réelle dans SQLite avec PRAGMA foreign_keys = ON.
Corrige le script SQL (CREATE TABLE uniquement, syntaxe SQLite valide, clés étrangères dans le bon ordre de création).
Renvoie UNIQUEMENT le script SQL corrigé, sans balises markdown ni explications.";

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn falls_back_when_prompt_file_is_missing_or_empty() {
        let dir = tempdir().expect("tempdir");
        let loader = PromptLoader::new(dir.path());
        let text = loader.load_prompt("01_orchestrateur.md", "FALLBACK");
        assert_eq!(text, "FALLBACK");
    }

    #[test]
    fn loads_custom_prompt_and_knowledge_files_at_runtime() {
        let dir = tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("prompts")).expect("mkdir prompts");
        std::fs::create_dir_all(dir.path().join("knowledge")).expect("mkdir knowledge");
        std::fs::write(
            dir.path().join("prompts/01_orchestrateur.md"),
            "Prompt écrit par les coéquipiers",
        )
        .expect("write prompt");
        std::fs::write(
            dir.path().join("knowledge/regles_merise_isi.md"),
            "Toujours utiliser 0,n et 1,1",
        )
        .expect("write knowledge");

        let loader = PromptLoader::new(dir.path());
        assert_eq!(
            loader.load_prompt("01_orchestrateur.md", "FALLBACK"),
            "Prompt écrit par les coéquipiers"
        );
        let kb = loader.load_knowledge(&["regles_merise_isi.md", "absent.md"]);
        assert!(kb.contains("Toujours utiliser 0,n et 1,1"));
    }
}

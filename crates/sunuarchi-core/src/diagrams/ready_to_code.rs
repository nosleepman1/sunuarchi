//! Générateur **100 % déterministe** du pack **Ready-to-Code** (zéro appel LLM supplémentaire).
//!
//! Transforme directement un [`AnalysisBundle`] validé en un dossier prêt à ouvrir dans
//! **Google Antigravity**, **Claude Code**, **OpenAI Codex** ou **VS Code** :
//! - `AGENTS.md` (instructions universelles Antigravity / Codex / Cursor)
//! - `CLAUDE.md` (mémoire projet native Claude Code)
//! - `prisma/schema.prisma` (schéma ORM Prisma dérivé des entités 3FN et associations)
//! - `openapi.yaml` (contrat REST OpenAPI 3.1.0 complet avec `components.schemas`)
//! - `BACKLOG.md` (plan d'exécution Agile par Sprint, Epics, sous-tâches et emails assignés)
//! - `sql/schema.sql` & `sql/seed.sql` (DDL + graines validés dans la sandbox SQLite)

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::model::{sanitize_ident, to_pascal_case, AnalysisBundle, Entity, ProjectModel};

/// Fichier individuel généré dans un [`ReadyToCodePack`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyToCodeFile {
    /// Chemin relatif sûr (ex. `AGENTS.md`, `prisma/schema.prisma`, `openapi.yaml`).
    pub path: String,
    /// Rôle lisible affiché dans l'interface utilisateur.
    pub description: String,
    /// Langage pour l'aperçu (`markdown`, `prisma`, `yaml`, `sql`).
    pub language: String,
    /// Contenu complet du fichier.
    pub content: String,
}

/// Pack complet **Ready-to-Code** prêt à exporter sur disque ou copier vers un agent de code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyToCodePack {
    pub project_slug: String,
    pub project_name: String,
    pub files: Vec<ReadyToCodeFile>,
}

/// Génère le pack **Ready-to-Code** complet (7 fichiers) de manière 100 % déterministe
/// depuis un [`AnalysisBundle`].
pub fn generate_ready_to_code_pack(bundle: &AnalysisBundle) -> ReadyToCodePack {
    let model = &bundle.model;
    let slug = sanitize_ident(&model.name);

    let mut files = vec![
        ReadyToCodeFile {
            path: "AGENTS.md".to_string(),
            description: "Contrat d'architecture & feuille de route pour Antigravity, Codex et agents IA".to_string(),
            language: "markdown".to_string(),
            content: generate_agents_md(bundle),
        },
        ReadyToCodeFile {
            path: "CLAUDE.md".to_string(),
            description: "Mémoire projet & garde-fous TDD/Sécurité natifs pour Claude Code".to_string(),
            language: "markdown".to_string(),
            content: generate_claude_md(bundle),
        },
        ReadyToCodeFile {
            path: "prisma/schema.prisma".to_string(),
            description: format!("Schéma ORM Prisma 3FN ({} modèles + relations)", model.entities.len()),
            language: "prisma".to_string(),
            content: generate_prisma_schema(model),
        },
        ReadyToCodeFile {
            path: "openapi.yaml".to_string(),
            description: format!("Spécification OpenAPI 3.1.0 ({} routes + schémas)", model.api_endpoints.len()),
            language: "yaml".to_string(),
            content: generate_openapi_yaml(model),
        },
        ReadyToCodeFile {
            path: "BACKLOG.md".to_string(),
            description: format!(
                "Backlog exécutable ({} tickets · {} sprints · {} h)",
                model.sprints.iter().map(|s| s.tasks.len()).sum::<usize>(),
                model.sprints.len(),
                bundle.estimate.total_hours
            ),
            language: "markdown".to_string(),
            content: generate_backlog_md(bundle),
        },
        ReadyToCodeFile {
            path: "sql/schema.sql".to_string(),
            description: format!(
                "DDL SQLite validé en sandbox ({} tables · 0 erreur)",
                bundle.sql_report.tables_created.len()
            ),
            language: "sql".to_string(),
            content: bundle.artifacts.sql_ddl.clone(),
        },
        ReadyToCodeFile {
            path: "sql/seed.sql".to_string(),
            description: "Jeu de données synthétiques de validation (aucune donnée réelle)".to_string(),
            language: "sql".to_string(),
            content: bundle.artifacts.sql_seed.clone(),
        },
    ];

    if let Some(arch) = &model.tech_architecture {
        files.insert(
            2,
            ReadyToCodeFile {
                path: "ARCHITECTURE.md".to_string(),
                description: format!(
                    "Stack technique, cache, ADR & infra ({} · {} couches)",
                    arch.architecture_style,
                    arch.layers.len()
                ),
                language: "markdown".to_string(),
                content: generate_architecture_md(model, arch),
            },
        );
    }

    ReadyToCodePack {
        project_slug: slug,
        project_name: model.name.clone(),
        files,
    }
}

/// Écrit tous les fichiers du [`ReadyToCodePack`] dans `<export_dir>/<slug>/ready-to-code/`
/// en validant strictement chaque chemin relatif contre tout *path traversal*.
///
/// # Errors
/// Retourne [`CoreError::InvalidInput`] si un chemin relatif est invalide ou [`CoreError::Io`]
/// en cas d'échec disque.
pub fn write_ready_to_code_pack(
    pack: &ReadyToCodePack,
    export_dir: &Path,
) -> CoreResult<(PathBuf, Vec<String>)> {
    let target_dir = export_dir.join(&pack.project_slug).join("ready-to-code");
    std::fs::create_dir_all(&target_dir)?;

    let mut written = Vec::with_capacity(pack.files.len());
    for file in &pack.files {
        let rel = Path::new(&file.path);
        if !is_safe_relative_path(rel) {
            return Err(CoreError::InvalidInput(format!(
                "Chemin de fichier Ready-to-Code invalide : {}",
                file.path
            )));
        }
        let full = target_dir.join(rel);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&full, &file.content)?;
        written.push(file.path.clone());
    }

    Ok((target_dir, written))
}

fn is_safe_relative_path(path: &Path) -> bool {
    if path.is_absolute() || path.as_os_str().is_empty() {
        return false;
    }
    path.components()
        .all(|c| matches!(c, Component::Normal(_)))
}

fn generate_agents_md(bundle: &AnalysisBundle) -> String {
    let m = &bundle.model;
    let total_tickets: usize = m.sprints.iter().map(|s| s.tasks.len()).sum();
    let payments = if m.local_payments.is_empty() {
        "Aucun moyen de paiement local spécifié".to_string()
    } else {
        m.local_payments.join(", ")
    };

    let actors_md = if m.actors.is_empty() {
        "- Utilisateur principal\n".to_string()
    } else {
        m.actors
            .iter()
            .map(|a| format!("- **{}** — {}\n", a.name, a.role))
            .collect()
    };

    let entities_md: String = m
        .entities
        .iter()
        .map(|e| {
            let attrs: Vec<String> = e.attributes.iter().map(|a| a.name.clone()).collect();
            format!("- `{}` ({})\n", to_pascal_case(&e.name), attrs.join(", "))
        })
        .collect();

    let sprints_md: String = m
        .sprints
        .iter()
        .map(|s| {
            let sh: u32 = s.tasks.iter().map(|t| t.hours).sum();
            format!(
                "### Sprint {} — {} ({} tickets · {} h)\n{}\n",
                s.number,
                s.goal,
                s.tasks.len(),
                sh,
                s.tasks
                    .iter()
                    .take(8)
                    .map(|t| format!(
                        "- `[{}]` **{}** ({} · {}h){}",
                        t.key,
                        t.title,
                        t.role,
                        t.hours,
                        if t.assignee_email.trim().is_empty() {
                            String::new()
                        } else {
                            format!(" — `{}`", t.assignee_email.trim())
                        }
                    ))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let tech_section = match &m.tech_architecture {
        Some(arch) => {
            let stack_lines: String = arch
                .layers
                .iter()
                .map(|l| format!("- **{} :** `{}` — {}\n", l.layer, l.technology, l.purpose))
                .collect();
            format!(
                "\n## 3 bis. Architecture Technique & Stack Retenue (Agent 05)\n\
                 - **Style :** {}\n\
                 - **Organisation du code :** {}\n\
                 - **Stratégie de cache :** {}\n\
                 {}\n\
                 > Voir `ARCHITECTURE.md` pour les ADR, l'arborescence cible, les coûts infra et le diagramme système.\n",
                arch.architecture_style,
                arch.code_organization,
                arch.caching_strategy,
                stack_lines
            )
        }
        None => String::new(),
    };

    format!(
        "# AGENTS.md — {name}\n\n\
         > Généré automatiquement par **SunuArchi** (source de vérité unique vérifiée en sandbox SQLite).\n\
         > Ce fichier guide **Google Antigravity**, **Claude Code**, **OpenAI Codex** et tout agent autonome pour implémenter le projet sans dérive d'architecture.\n\n\
         ## 1. Contexte Produit\n\
         - **Projet :** {name}\n\
         - **Domaine :** {domain}\n\
         - **Résumé :** {summary}\n\
         - **Paiements locaux :** {payments}\n\
         - **Périmètre :** {ent_count} entités 3FN · {assoc_count} associations · {tables_count} tables SQLite validées · {ep_count} routes API · {total_tickets} tickets ({hours} h)\n\n\
         ## 2. Acteurs & Rôles\n\
         {actors_md}\n\
         ## 3. Contrats de Source de Vérité (NE PAS DIVERGER)\n\
         Avant d'écrire la moindre route ou table, lis systématiquement ces fichiers générés dans ce dossier :\n\
         1. `sql/schema.sql` & `sql/seed.sql` — DDL SQLite validé (`PRAGMA foreign_keys = ON`, 0 erreur).\n\
         2. `prisma/schema.prisma` — Modèles ORM & relations 3FN alignés sur le MCD.\n\
         3. `openapi.yaml` — Contrat API REST OpenAPI 3.1.0 (endpoints, méthodes et schémas).\n\
         4. `BACKLOG.md` — Découpage exhaustif des {total_tickets} tickets avec sous-tâches et critères d'acceptation.\n\
         {tech_section}\n\
         ## 4. Entités 3FN Validées\n\
         {entities_md}\n\
         ## 5. Règles d'Ingénierie Non Négociables\n\
         - **Validation stricte aux frontières :** Valide chaque payload HTTP avec Zod / Pydantic / class-validator selon le contrat `openapi.yaml`.\n\
         - **Sécurité :** Aucun secret en dur dans le code (variables `.env` uniquement), requêtes paramétrées obligatoires, contrôle RBAC vérifié côté serveur sur chaque route protégée, vérification HMAC + idempotence pour les webhooks paiement ({payments}).\n\
         - **TDD & Qualité :** Écris les tests unitaires et d'intégration par ticket (`BACKLOG.md`) avant de marquer un ticket terminé (objectif >= 80 % de couverture).\n\
         - **Exécution incrémentale :** Implémente **Sprint par Sprint** dans l'ordre ci-dessous, en commençant toujours par les tickets `database` puis `backend`, `security`, `frontend` et `qa`.\n\n\
         ## 6. Ordre d'Exécution Recommandé\n\
         {sprints_md}",
        name = m.name,
        domain = m.domain,
        summary = m.summary,
        ent_count = m.entities.len(),
        assoc_count = m.associations.len(),
        tables_count = bundle.sql_report.tables_created.len(),
        ep_count = m.api_endpoints.len(),
        hours = bundle.estimate.total_hours,
    )
}

fn generate_architecture_md(
    model: &ProjectModel,
    arch: &crate::model::TechArchitecture,
) -> String {
    let layers_table: String = arch
        .layers
        .iter()
        .map(|l| {
            format!(
                "| **{}** | `{}` | {} | {} | {} |\n",
                l.layer, l.technology, l.purpose, l.justification, l.rejected_alternative
            )
        })
        .collect();

    let adrs_md: String = arch
        .adrs
        .iter()
        .map(|a| {
            format!(
                "### {} — {}\n- **Décision :** {}\n- **Justification :** {}\n- **Compromis & mitigation :** {}\n\n",
                a.id, a.title, a.decision, a.rationale, a.trade_off
            )
        })
        .collect();

    let hosting_md: String = arch
        .hosting_estimates
        .iter()
        .map(|h| {
            format!(
                "| **{}** | {} | {} | {} | {} |\n",
                h.environment, h.provider_stack, h.monthly_usd, h.monthly_fcfa, h.notes
            )
        })
        .collect();

    let sec_md: String = arch
        .security_controls
        .iter()
        .map(|s| format!("- {s}\n"))
        .collect();

    let scale_md: String = arch
        .scalability_notes
        .iter()
        .map(|s| format!("- {s}\n"))
        .collect();

    format!(
        "# ARCHITECTURE.md — {}\n\n\
         ## 1. Style Architectural & Organisation\n\
         - **Style retenu :** {}\n\
         - **Justification :** {}\n\
         - **Organisation du code :** {}\n\n\
         ## 2. Diagramme d'Architecture Système\n\
         ```mermaid\n\
         {}\n\
         ```\n\n\
         ## 3. Matrice Stack Technologique\n\
         | Couche | Technologie | Rôle | Justification | Alternative écartée |\n\
         |---|---|---|---|---|\n\
         {layers_table}\n\
         ## 4. Stratégie de Cache (Redis & Performances)\n\
         {}\n\n\
         ## 5. Arborescence Cible du Dépôt\n\
         ```text\n\
         {}\n\
         ```\n\n\
         ## 6. Contrôles de Sécurité & Montée en Charge\n\
         ### Sécurité\n\
         {sec_md}\n\
         ### Scalabilité\n\
         {scale_md}\n\
         ## 7. Architecture Decision Records (ADR)\n\
         {adrs_md}\
         ## 8. Estimation d'Hébergement Mensuel\n\
         | Palier | Stack Cloud / VPS | Coût USD | Coût FCFA | Notes |\n\
         |---|---|---|---|---|\n\
         {hosting_md}",
        model.name,
        arch.architecture_style,
        arch.architecture_rationale,
        arch.code_organization,
        arch.architecture_mermaid,
        arch.caching_strategy,
        arch.folder_tree,
    )
}

fn generate_claude_md(bundle: &AnalysisBundle) -> String {
    let m = &bundle.model;
    let total_tickets: usize = m.sprints.iter().map(|s| s.tasks.len()).sum();
    format!(
        "# CLAUDE.md — {name}\n\n\
         Lis `AGENTS.md` pour le cahier d'architecture complet, puis exécute le développement par Sprint depuis `BACKLOG.md`.\n\n\
         ## Fichiers de référence du dépôt\n\
         - `prisma/schema.prisma` : Schéma de base de données 3FN ({entities} modèles)\n\
         - `sql/schema.sql` & `sql/seed.sql` : DDL SQLite déjà validé en sandbox ({tables} tables, 0 erreur)\n\
         - `openapi.yaml` : Contrat REST OpenAPI 3.1.0 ({endpoints} routes)\n\
         - `BACKLOG.md` : {total_tickets} tickets ordonnés avec checklists et critères Given/When/Then\n\n\
         ## Workflow obligatoire par ticket\n\
         1. Choisis le prochain ticket non coché dans `BACKLOG.md` en respectant `Dépendances`.\n\
         2. Vérifie les entités concernées dans `prisma/schema.prisma` et les routes dans `openapi.yaml`.\n\
         3. Écris d'abord le test qui reproduit le critère d'acceptation (RED), implémente le code minimal propre (GREEN), puis vérifie lint + typecheck + tests.\n\
         4. Ne modifie jamais de secret dans Git et ne casse aucune clé étrangère définie dans `sql/schema.sql`.\n",
        name = m.name,
        entities = m.entities.len(),
        tables = bundle.sql_report.tables_created.len(),
        endpoints = m.api_endpoints.len(),
    )
}

#[derive(Debug, Clone)]
struct PrismaFk {
    field_name: String,
    relation_name: String,
    target_model: String,
    target_pk: String,
    nullable: bool,
    rel_tag: String,
}

#[derive(Debug, Clone)]
struct PrismaBackRef {
    field_name: String,
    source_model: String,
    rel_tag: String,
}

/// Génère un schéma **Prisma ORM** déterministe et propre à partir des entités et associations 3FN.
pub fn generate_prisma_schema(model: &ProjectModel) -> String {
    let mut model_by_slug: HashMap<String, String> = HashMap::new();
    let mut pk_by_slug: HashMap<String, String> = HashMap::new();
    let mut unique_entities: Vec<&Entity> = Vec::new();
    let mut seen_slugs: HashSet<String> = HashSet::new();

    for entity in &model.entities {
        let slug = sanitize_ident(&entity.name);
        if !seen_slugs.insert(slug.clone()) {
            continue;
        }
        let pascal = to_pascal_case(&entity.name);
        let pk = entity
            .attributes
            .iter()
            .find(|a| a.primary_key)
            .map(|a| to_camel_case(&a.name))
            .unwrap_or_else(|| "id".to_string());
        model_by_slug.insert(slug.clone(), pascal);
        pk_by_slug.insert(slug, pk);
        unique_entities.push(entity);
    }

    let mut fks_by_slug: HashMap<String, Vec<PrismaFk>> = HashMap::new();
    let mut back_refs_by_slug: HashMap<String, Vec<PrismaBackRef>> = HashMap::new();
    let mut join_models: Vec<String> = Vec::new();
    let mut rel_counter = 1_usize;

    for assoc in &model.associations {
        let from_slug = sanitize_ident(&assoc.from_entity);
        let to_slug = sanitize_ident(&assoc.to_entity);
        let (Some(from_model), Some(to_model)) =
            (model_by_slug.get(&from_slug), model_by_slug.get(&to_slug))
        else {
            continue;
        };
        let from_pk = pk_by_slug
            .get(&from_slug)
            .cloned()
            .unwrap_or_else(|| "id".to_string());
        let to_pk = pk_by_slug
            .get(&to_slug)
            .cloned()
            .unwrap_or_else(|| "id".to_string());

        if assoc.from_card.is_many() && assoc.to_card.is_many() {
            let jm_name = to_pascal_case(&format!("{}_{}_{}", from_slug, assoc.name, to_slug));
            let left_fk = format!("{}Id", to_camel_case(&from_slug));
            let right_fk = if from_slug == to_slug {
                format!("{}TargetId", to_camel_case(&to_slug))
            } else {
                format!("{}Id", to_camel_case(&to_slug))
            };
            let mut lines = vec![
                format!("model {jm_name} {{"),
                format!("  {left_fk:<24} Int"),
                format!("  {right_fk:<24} Int"),
            ];
            let mut extra_seen: HashSet<String> =
                [left_fk.clone(), right_fk.clone()].into_iter().collect();
            for attr in &assoc.attributes {
                let f = to_camel_case(attr);
                if extra_seen.insert(f.clone()) {
                    lines.push(format!("  {f:<24} String?"));
                }
            }
            lines.push(format!("  @@id([{left_fk}, {right_fk}])"));
            lines.push("}".to_string());
            join_models.push(lines.join("\n"));
            continue;
        }

        if from_slug == to_slug {
            continue;
        }

        let (child_slug, parent_slug, parent_model, parent_pk, child_model, nullable) =
            if assoc.from_card.is_many() && !assoc.to_card.is_many() {
                (
                    to_slug.clone(),
                    from_slug.clone(),
                    from_model.clone(),
                    from_pk,
                    to_model.clone(),
                    assoc.to_card.as_merise().starts_with('0'),
                )
            } else {
                (
                    from_slug.clone(),
                    to_slug.clone(),
                    to_model.clone(),
                    to_pk,
                    from_model.clone(),
                    assoc.from_card.as_merise().starts_with('0'),
                )
            };

        let rel_tag = format!("Rel{}_{}", rel_counter, to_pascal_case(&assoc.name));
        rel_counter += 1;

        let child_fks = fks_by_slug.entry(child_slug.clone()).or_default();
        let base_fk = format!("{}Id", to_camel_case(&parent_slug));
        let (field_name, relation_name) = if child_fks.iter().any(|f| f.field_name == base_fk) {
            let dis = to_camel_case(&format!("{}_{}", parent_slug, assoc.name));
            (format!("{dis}Id"), dis)
        } else {
            (base_fk, to_camel_case(&parent_slug))
        };

        child_fks.push(PrismaFk {
            field_name,
            relation_name,
            target_model: parent_model,
            target_pk: parent_pk,
            nullable,
            rel_tag: rel_tag.clone(),
        });

        let parent_refs = back_refs_by_slug.entry(parent_slug).or_default();
        let base_ref = format!("{}s", to_camel_case(&child_slug));
        let ref_field = if parent_refs.iter().any(|r| r.field_name == base_ref) {
            format!("{}s_{}", to_camel_case(&child_slug), rel_counter)
        } else {
            base_ref
        };
        parent_refs.push(PrismaBackRef {
            field_name: ref_field,
            source_model: child_model,
            rel_tag,
        });
    }

    let mut out = String::from(
        "// Généré automatiquement par SunuArchi depuis le modèle 3FN validé\n\
         generator client {\n\
           provider = \"prisma-client-js\"\n\
         }\n\n\
         datasource db {\n\
           provider = \"sqlite\" // Remplacer par \"postgresql\" en production si nécessaire\n\
           url      = env(\"DATABASE_URL\")\n\
         }\n\n",
    );

    for entity in unique_entities {
        let slug = sanitize_ident(&entity.name);
        let pascal = to_pascal_case(&entity.name);
        let fks = fks_by_slug.get(&slug).cloned().unwrap_or_default();
        let refs = back_refs_by_slug.get(&slug).cloned().unwrap_or_default();

        out.push_str(&format!("model {pascal} {{\n"));
        let mut used_fields: HashSet<String> = HashSet::new();
        let has_pk = entity.attributes.iter().any(|a| a.primary_key);

        if !has_pk {
            used_fields.insert("id".to_string());
            out.push_str("  id                       Int      @id @default(autoincrement())\n");
        }

        for attr in &entity.attributes {
            let field = to_camel_case(&attr.name);
            if !used_fields.insert(field.clone()) {
                continue;
            }
            if attr.primary_key {
                out.push_str(&format!(
                    "  {field:<24} Int      @id @default(autoincrement())\n"
                ));
            } else {
                let ty = prisma_scalar_type(&attr.data_type);
                let opt = if attr.nullable { "?" } else { "" };
                let uniq = if attr.unique { " @unique" } else { "" };
                out.push_str(&format!("  {field:<24} {ty}{opt}{uniq}\n"));
            }
        }

        for fk in &fks {
            let fk_field = if used_fields.insert(fk.field_name.clone()) {
                fk.field_name.clone()
            } else {
                let alt = format!("{}_{}", fk.field_name, sanitize_ident(&fk.rel_tag));
                used_fields.insert(alt.clone());
                alt
            };
            let rel_field = if used_fields.insert(fk.relation_name.clone()) {
                fk.relation_name.clone()
            } else {
                let alt = format!("{}Ref", fk.relation_name);
                used_fields.insert(alt.clone());
                alt
            };
            let opt = if fk.nullable { "?" } else { "" };
            out.push_str(&format!("  {fk_field:<24} Int{opt}\n"));
            out.push_str(&format!(
                "  {rel_field:<24} {}{opt} @relation(\"{}\", fields: [{fk_field}], references: [{}], onDelete: Cascade)\n",
                fk.target_model, fk.rel_tag, fk.target_pk
            ));
        }

        for r in &refs {
            let mut rf = r.field_name.clone();
            if !used_fields.insert(rf.clone()) {
                rf = format!("{rf}List");
                used_fields.insert(rf.clone());
            }
            out.push_str(&format!(
                "  {rf:<24} {}[] @relation(\"{}\")\n",
                r.source_model, r.rel_tag
            ));
        }

        out.push_str(&format!("  @@map(\"{slug}\")\n}}\n\n"));
    }

    for jm in join_models {
        out.push_str(&jm);
        out.push_str("\n\n");
    }

    out
}

/// Génère une spécification **OpenAPI 3.1.0** YAML déterministe depuis les endpoints et entités 3FN.
pub fn generate_openapi_yaml(model: &ProjectModel) -> String {
    let mut out = format!(
        "openapi: 3.1.0\n\
         info:\n\
           title: {}\n\
           version: \"1.0.0\"\n\
           description: {}\n\
         servers:\n\
           - url: http://localhost:3000\n\
             description: Serveur de développement local\n\
         paths:\n",
        yaml_quote(&model.name),
        yaml_quote(&model.summary),
    );

    let mut by_path: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for ep in &model.api_endpoints {
        let normalized_path = normalize_openapi_path(&ep.path);
        let method = ep.method.trim().to_lowercase();
        let valid_method = match method.as_str() {
            "get" | "post" | "put" | "patch" | "delete" => method,
            _ => "get".to_string(),
        };
        let list = by_path.entry(normalized_path).or_default();
        if !list.iter().any(|(m, _)| m == &valid_method) {
            list.push((valid_method, ep.summary.clone()));
        }
    }

    if by_path.is_empty() {
        out.push_str("  /health:\n    get:\n      summary: Vérification de santé\n      responses:\n        \"200\":\n          description: OK\n");
    } else {
        for (path, ops) in by_path {
            out.push_str(&format!("  {}:\n", yaml_quote(&path)));
            let path_params = extract_path_params(&path);
            let tag = infer_route_tag(&path);

            for (method, summary) in ops {
                out.push_str(&format!("    {method}:\n"));
                out.push_str(&format!("      tags: [{}]\n", yaml_quote(&tag)));
                out.push_str(&format!("      summary: {}\n", yaml_quote(&summary)));
                if !path_params.is_empty() {
                    out.push_str("      parameters:\n");
                    for p in &path_params {
                        out.push_str(&format!(
                            "        - name: {p}\n          in: path\n          required: true\n          schema:\n            type: string\n"
                        ));
                    }
                }
                if matches!(method.as_str(), "post" | "put" | "patch") {
                    out.push_str(
                        "      requestBody:\n\
                           required: true\n\
                           content:\n\
                             application/json:\n\
                               schema:\n\
                                 type: object\n",
                    );
                }
                let ok_code = if method == "post" { "201" } else { "200" };
                out.push_str(&format!(
                    "      responses:\n\
                       \"{ok_code}\":\n\
                         description: Succès\n\
                       \"400\":\n\
                         description: Requête invalide\n\
                       \"401\":\n\
                         description: Authentification requise\n"
                ));
            }
        }
    }

    out.push_str("components:\n  schemas:\n");
    let mut seen_schemas: HashSet<String> = HashSet::new();
    for entity in &model.entities {
        let name = to_pascal_case(&entity.name);
        if !seen_schemas.insert(name.clone()) {
            continue;
        }
        out.push_str(&format!("    {name}:\n      type: object\n      properties:\n"));
        let mut required = Vec::new();
        for attr in &entity.attributes {
            let prop = sanitize_ident(&attr.name);
            let (ty, fmt) = openapi_scalar_type(&attr.data_type);
            out.push_str(&format!("        {prop}:\n          type: {ty}\n"));
            if let Some(f) = fmt {
                out.push_str(&format!("          format: {f}\n"));
            }
            if !attr.nullable {
                required.push(prop);
            }
        }
        if !required.is_empty() {
            out.push_str("      required:\n");
            for r in required {
                out.push_str(&format!("        - {r}\n"));
            }
        }
    }

    out
}

fn generate_backlog_md(bundle: &AnalysisBundle) -> String {
    let m = &bundle.model;
    let total_tickets: usize = m.sprints.iter().map(|s| s.tasks.len()).sum();
    let mut out = format!(
        "# BACKLOG.md — {}\n\n\
         - **Total :** {} tickets répartis sur {} sprints\n\
         - **Charge calibrée :** {} heures (~{} jours)\n\
         - **Fourchette marché Dakar :** {} – {} FCFA\n\n",
        m.name,
        total_tickets,
        m.sprints.len(),
        bundle.estimate.total_hours,
        bundle.estimate.total_days,
        bundle.estimate.min_fcfa,
        bundle.estimate.max_fcfa,
    );

    if !m.team_members.is_empty() {
        out.push_str("## Équipe projet\n\n| Nom | Rôle | Email |\n|---|---|---|\n");
        for tm in &m.team_members {
            out.push_str(&format!("| {} | {} | `{}` |\n", tm.name, tm.role, tm.email));
        }
        out.push('\n');
    }

    for sprint in &m.sprints {
        let sh: u32 = sprint.tasks.iter().map(|t| t.hours).sum();
        out.push_str(&format!(
            "## Sprint {} — {} ({} tickets · {} h)\n\n",
            sprint.number,
            sprint.goal,
            sprint.tasks.len(),
            sh
        ));
        for t in &sprint.tasks {
            out.push_str(&format!(
                "### `[{}]` [{}] {} (`{}` · {} h · {} pts)\n",
                t.key,
                t.priority.as_str(),
                t.title,
                t.task_type,
                t.hours,
                t.story_points
            ));
            out.push_str(&format!(
                "- **Epic :** {} | **Rôle :** {}{}\n",
                t.epic,
                t.role,
                if t.assignee_email.trim().is_empty() {
                    String::new()
                } else {
                    format!(" | **Assigné :** `{}`", t.assignee_email.trim())
                }
            ));
            if !t.dependencies.is_empty() {
                out.push_str(&format!(
                    "- **Dépendances :** {}\n",
                    t.dependencies.join(", ")
                ));
            }
            if !t.user_story.trim().is_empty() {
                out.push_str(&format!("- **User Story :** {}\n", t.user_story.trim()));
            }
            if !t.subtasks.is_empty() {
                out.push_str("- **Sous-tâches :**\n");
                for sub in &t.subtasks {
                    out.push_str(&format!("  - [ ] {sub}\n"));
                }
            }
            if !t.acceptance_criteria.is_empty() {
                out.push_str("- **Critères d'acceptation :**\n");
                for c in &t.acceptance_criteria {
                    out.push_str(&format!("  - {c}\n"));
                }
            }
            out.push('\n');
        }
    }

    out
}

fn to_camel_case(raw: &str) -> String {
    let pascal = to_pascal_case(raw);
    let mut chars = pascal.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_lowercase(), chars.as_str()),
        None => "field".to_string(),
    }
}

fn prisma_scalar_type(raw: &str) -> &'static str {
    let upper = raw.to_ascii_uppercase();
    if upper.contains("BOOL") {
        "Boolean"
    } else if upper.contains("DATE") || upper.contains("TIME") {
        "DateTime"
    } else if upper.contains("FLOAT")
        || upper.contains("DOUBLE")
        || upper.contains("DEC")
        || upper.contains("NUM")
        || upper.contains("REAL")
    {
        "Float"
    } else if upper.contains("INT") {
        "Int"
    } else {
        "String"
    }
}

fn openapi_scalar_type(raw: &str) -> (&'static str, Option<&'static str>) {
    let upper = raw.to_ascii_uppercase();
    if upper.contains("BOOL") {
        ("boolean", None)
    } else if upper.contains("DATETIME") || upper.contains("TIMESTAMP") {
        ("string", Some("date-time"))
    } else if upper.contains("DATE") {
        ("string", Some("date"))
    } else if upper.contains("FLOAT")
        || upper.contains("DOUBLE")
        || upper.contains("DEC")
        || upper.contains("NUM")
        || upper.contains("REAL")
    {
        ("number", None)
    } else if upper.contains("INT") {
        ("integer", None)
    } else {
        ("string", None)
    }
}

fn normalize_openapi_path(raw: &str) -> String {
    let trimmed = raw.trim();
    let with_slash = if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("/{trimmed}")
    };
    with_slash
        .split('/')
        .map(|seg| {
            if let Some(param) = seg.strip_prefix(':') {
                format!("{{{}}}", sanitize_ident(param))
            } else {
                seg.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn extract_path_params(path: &str) -> Vec<String> {
    path.split('/')
        .filter_map(|seg| seg.strip_prefix('{').and_then(|s| s.strip_suffix('}')))
        .map(String::from)
        .collect()
}

fn infer_route_tag(path: &str) -> String {
    let seg = path
        .split('/')
        .find(|s| !s.is_empty() && *s != "api" && !s.starts_with('v') && !s.starts_with('{'))
        .unwrap_or("General");
    to_pascal_case(seg)
}

fn yaml_quote(raw: &str) -> String {
    let escaped = raw.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " ");
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;
    use crate::agents::{enrich_sprints_and_endpoints, estimate_project_fcfa};
    use crate::diagrams::generate_all_artifacts;
    use crate::model::{Association, Attribute, Cardinality, SqlValidationReport, TeamMember};

    #[test]
    fn generates_and_writes_complete_ready_to_code_pack_deterministically() {
        let mut model = ProjectModel {
            name: "ImmoSocialSN".to_string(),
            summary: "Réseau social immobilier & gestion locative".to_string(),
            domain: "PropTech".to_string(),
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
                            name: "email".to_string(),
                            data_type: "VARCHAR(120)".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: true,
                        },
                    ],
                    methods: vec![],
                },
                Entity {
                    name: "Incident".to_string(),
                    description: String::new(),
                    attributes: vec![
                        Attribute {
                            name: "id_incident".to_string(),
                            data_type: "INT".to_string(),
                            primary_key: true,
                            nullable: false,
                            unique: true,
                        },
                        Attribute {
                            name: "created_at".to_string(),
                            data_type: "DATETIME".to_string(),
                            primary_key: false,
                            nullable: false,
                            unique: false,
                        },
                    ],
                    methods: vec![],
                },
            ],
            associations: vec![Association {
                name: "Signaler".to_string(),
                from_entity: "Utilisateur".to_string(),
                from_card: Cardinality::ZeroOrMany,
                to_entity: "Incident".to_string(),
                to_card: Cardinality::OneOnly,
                attributes: vec![],
            }],
            sequence_flows: vec![],
            api_endpoints: vec![],
            sprints: vec![],
            team_members: vec![TeamMember {
                name: "Abash".to_string(),
                email: "abash@equipe.sn".to_string(),
                role: "Fullstack".to_string(),
            }],
            tech_architecture: None,
            clarification_questions: vec![],
        };
        enrich_sprints_and_endpoints(&mut model);
        let artifacts = generate_all_artifacts(&model);
        let estimate = estimate_project_fcfa(&model);
        let bundle = AnalysisBundle {
            project_id: "p-rtc".to_string(),
            session_id: "s-rtc".to_string(),
            provider_used: "DeepSeek".to_string(),
            model,
            artifacts,
            sql_report: SqlValidationReport {
                valid: true,
                attempts: 1,
                tables_created: vec!["utilisateur".to_string(), "incident".to_string()],
                rows_inserted: 4,
                sample_checks_passed: 2,
                errors: vec![],
            },
            estimate,
            step_logs: vec![],
        };

        let pack = generate_ready_to_code_pack(&bundle);
        assert_eq!(pack.files.len(), 7);
        assert!(pack.files.iter().any(|f| f.path == "AGENTS.md" && f.content.contains("ImmoSocialSN")));
        assert!(pack.files.iter().any(|f| f.path == "CLAUDE.md" && f.content.contains("BACKLOG.md")));
        assert!(pack.files.iter().any(|f| f.path == "prisma/schema.prisma" && f.content.contains("model Incident") && f.content.contains("@relation")));
        assert!(pack.files.iter().any(|f| f.path == "openapi.yaml" && f.content.contains("openapi: 3.1.0") && f.content.contains("Utilisateur:")));

        let tmp = tempdir().expect("tempdir");
        let (dir, written) = write_ready_to_code_pack(&pack, tmp.path()).expect("write pack");
        assert_eq!(written.len(), 7);
        assert!(dir.join("prisma/schema.prisma").exists());
        assert!(dir.join("openapi.yaml").exists());
        assert!(dir.join("AGENTS.md").exists());
    }
}

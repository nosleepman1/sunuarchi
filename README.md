# SunuArchi

**Atelier Multi-Agents IA pour l'analyse, la modélisation et la structuration de projets en Génie Logiciel.**

> Projet réalisé par l'équipe **L'Aube d'Or** — **ISI Keur Massar** (Filière Génie Logiciel) dans le cadre du **Hackathon Agents IA 2026** (*Tech Galsen × AMEA ISI × Empire du Web*).

---

## 1. Le Problème

En Génie Logiciel — en projet académique à l'ISI comme en prestation client au Sénégal — le véritable goulot d'étranglement n'est pas l'écriture du code, mais le **démarrage** : transformer un besoin client flou (texte ou note vocale) en un cahier des charges clair, des diagrammes **Merise** et **UML** cohérents entre eux, un schéma **SQL** sans erreur, un découpage en **sprints** (Trello / GitHub Issues) et une communication claire vers l'équipe ou le client (Slack / Gmail).

Ce processus manuel prend plusieurs jours, génère des incohérences entre la conception et la base de données, et laisse rarement une traçabilité propre des décisions.

---

## 2. La Solution : SunuArchi

**SunuArchi** est une application Desktop native (**Rust + Tauri v2**), complétée par un **Plugin MCP** (Antigravity, Cursor, Claude Desktop) et une **Extension VS Code**, qui embarque une **équipe de 4 agents IA spécialisés** partageant un même cœur métier en **Rust**.

Contrairement à un simple chatbot, SunuArchi **modélise, vérifie techniquement ses sorties et exécute de vraies actions** :

| Agent | Rôle principal | Sortie vérifiée |
| :--- | :--- | :--- |
| **1. Agent Orchestrateur** | Comprend le besoin (texte ou vocal), filtre le hors-sujet, détecte les ambiguïtés métier et coordonne le flux. | Besoin clarifié, questions ciblées et plan d'exécution. |
| **2. Agent Architecte GL** | Identifie acteurs, cas d'utilisation, entités, attributs, clés et relations (cardinalités Merise + UML). | **Modèle JSON unique** (`contracts/project_model.schema.json`), source de vérité de tous les diagrammes. |
| **3. Agent Ingénieur BDD** | Génère le script SQL, **l'exécute réellement dans une sandbox SQLite (`:memory:`)** et s'auto-corrige en cas d'erreur. | Schéma SQL validé (`0 erreur`) + données de test fictives + routes API. |
| **4. Agent Gestion & Ops** | Découpe le projet en sprints/user stories, calcule un chiffrage déterministe en FCFA et prépare la synchro externe. | Backlog structuré, cartes **Trello**, tâches **ClickUp**, tickets **GitHub Issues**, alertes **Slack** et e-mails **Gmail** (après validation humaine). |

### Fonctionnalités clés
- **Multi-surfaces, 1 seul cœur :** App Desktop native **Rust + Tauri v2**, **Plugin MCP** pour les IDE IA (Antigravity, Cursor, Claude), et **Extension VS Code**.
- **Large gamme de diagrammes (0 erreur de syntaxe) :** générés de façon déterministe depuis le modèle JSON unique — **Merise** (MCD avec ovales/cardinalités `0,n`/`1,1` en SVG, MLD, MPD SQL) et **UML** (Classes, Cas d'utilisation, Séquence, Activité, Composants) avec exports **Mermaid (`.mmd`)**, **PlantUML (`.puml`)**, **StarUML (`.mdj`)** et **SVG**.
- **5 connecteurs métiers sécurisés :** **Trello**, **ClickUp**, **GitHub Issues**, **Slack** et **Gmail**, tous protégés par confirmation humaine (*Human-in-the-Loop*) et dotés d'un **mode Dry-Run hors-ligne** (export local garanti si coupure réseau).
- **Base locale persistante (SQLite) & Itération multi-tours :** sauvegarde tous les projets, sessions, versions d'architecture (`v1 → vN` via `refine_project`), renommage/suppression et journaux d'outils dans `sunuarchi.db`, avec export 1-clic en **Dossier d'Architecture imprimable (PDF/HTML)**.
- **Expérience guidée & OAuth 1-clic :** onboarding interactif au premier lancement (Groq gratuit, DeepSeek, Ollama), diagnostic de connexion LLM/Ollama en direct, **GitHub Device Flow** (code à 8 caractères + sélecteur de dépôt) et **Trello OAuth loopback local**.
- **Portail Web Produit (`apps/web`) :** vitrine Next.js App Router + TypeScript strict + Zod présentant un atelier interactif pré-calculé, les téléchargements dynamiques GitHub Releases (`.exe`, `.vsix`, config MCP) et le guide de démarrage rapide.
- **Connecteur Multi-LLMs universel :** compatible **Groq** (LLM + vocal Whisper), **DeepSeek**, **Gemini**, **Claude**, **OpenAI** et **Ollama local** (secours 100 % hors-ligne avec bascule automatique sur quota/panne réseau).

---

## 3. Architecture du Système

```mermaid
flowchart TB
    subgraph UI["1. Couche Présentation (Clients)"]
        DT["App Desktop<br/>Tauri v2 · Rust + TypeScript"]
        MCP["Plugin MCP<br/>Antigravity · Cursor · Claude"]
        VSC["Extension VS Code<br/>Commandes &amp; Webview"]
    end

    subgraph CORE["2. Cœur Métier 100 % Rust (crates/sunuarchi-core)"]
        A1["1. Orchestrateur<br/>Analyse · Vocal · Garde-fou"]
        A2["2. Architecte GL<br/>Modèle JSON unique"]
        A3["3. Ingénieur BDD<br/>SQLite Sandbox + Auto-fix"]
        A4["4. Gestion &amp; Ops<br/>Sprints · FCFA · Sync"]
        A1 --> A2 --> A3 --> A4
    end

    subgraph SERVICES["3. Services, Moteurs &amp; Connecteurs"]
        LLM["Routeur Multi-LLMs<br/>Groq · DeepSeek · Gemini<br/>Claude · OpenAI · Ollama Offline"]
        DIAG["Moteur Diagrammes<br/>Merise SVG · UML Mermaid<br/>PlantUML .puml · StarUML .mdj"]
        CONN["Connecteurs Externes<br/>Trello · ClickUp · GitHub Issues<br/>Slack · Gmail (Human-in-the-Loop)"]
    end

    subgraph DATA["4. Persistance &amp; Connaissances Locales"]
        DB["SQLite Embarqué (sunuarchi.db)<br/>Projets · Sessions · Artefacts · Logs"]
        MD["Prompts &amp; Base Métier<br/>prompts/*.md · knowledge/*.md"]
    end

    DT --> CORE
    MCP --> CORE
    VSC --> CORE
    CORE --> LLM
    CORE --> DIAG
    CORE --> CONN
    CORE --> DB
    MD -. chargés au runtime .-> CORE
```

### Stack Technique

| Couche | Technologie | Rôle |
| :--- | :--- | :--- |
| **Cœur Multi-Agents** | **Rust** (`Cargo Workspace`, `tokio`, `serde`) | Orchestration des 4 agents, contrat JSON strict, performance native, zéro runtime externe. |
| **Application Desktop** | **Tauri v2** (Backend Rust + Frontend TypeScript/React) | Binaire natif léger (~15 Mo), rendu natif Mermaid/SVG interactif, audio micro, Kanban. |
| **Plugin IDE** | **Rust MCP** (`crates/sunuarchi-mcp`) | Serveur Model Context Protocol branchable dans Antigravity, Cursor et Claude Desktop. |
| **Extension VS Code** | **TypeScript** (`apps/vscode-extension`) | Palette de commandes et injection directe des fichiers générés dans le workspace. |
| **Persistance & Sandbox** | **SQLite** (`rusqlite` bundled) | `sunuarchi.db` pour les sessions/travaux + base `:memory:` isolée pour tester le SQL généré. |
| **Connecteurs & LLMs** | **Rust** (`reqwest`, `lettre`) | Routeur Multi-LLMs + APIs REST Trello, ClickUp, GitHub Issues, Slack + SMTP SSL Gmail. |
| **Connaissances & Prompts** | **Markdown** (`prompts/`, `knowledge/`) | Instructions système des agents et règles métier Merise/UML/Sénégal chargées au démarrage. |

---

## 4. Arborescence du Monorepo

```text
sunuarchi/
├── Cargo.toml                           # Cargo Workspace racine (Rust)
├── README.md                            # Documentation principale du projet
├── .env.exemple                         # Modèle de configuration (aucune clé réelle)
├── .gitignore
│
├── contracts/                           # Contrats partagés (Rust, Tauri, MCP, VS Code)
│   ├── project_model.schema.json        # Schéma JSON unique (Merise, UML, SQL, Sprints)
│   └── api_contract.md                  # Spécification des commandes IPC / HTTP
│
├── crates/                              # Bibliothèques et binaires 100 % Rust
│   ├── sunuarchi-core/                  # Cœur métier partagé
│   │   └── src/
│   │       ├── model.rs                 # Structs ProjectModel (Source de vérité)
│   │       ├── prompt_loader.rs         # Charge prompts/*.md et knowledge/*.md
│   │       ├── llm/                     # Routeur DeepSeek, Gemini, Claude, Groq, Ollama
│   │       ├── agents/                  # Orchestrateur, Architecte, Ingénieur BDD, Ops
│   │       ├── diagrams/                # merise_svg, mermaid, plantuml (.puml), staruml (.mdj)
│   │       ├── connectors/              # trello, clickup, github_issues, slack, gmail (+ Dry-Run)
│   │       └── storage/                 # repository SQLite + sandbox SQLite :memory:
│   │
│   ├── sunuarchi-mcp/                   # Binaire Serveur MCP (Antigravity / Cursor / IDE)
│   └── sunuarchi-server/                # Serveur local Axum (pour l'extension VS Code)
│
├── apps/                                # Interfaces utilisateur & portail produit
│   ├── desktop-tauri/                   # Application Desktop Tauri v2 (Rust + UI TS)
│   │   ├── src-tauri/                   # Pont natif Tauri -> sunuarchi-core (+ OAuth 1-clic)
│   │   └── src/                         # Interface (Onboarding, Chat/Refine, Vocal, Diagrammes, PDF, Sync)
│   ├── vscode-extension/                # Extension compagnon VS Code (TypeScript + Zod)
│   └── web/                             # Portail Produit Next.js App Router (Export statique GitHub Pages)
│
├── prompts/                             # Instructions système des 4 agents (lues au runtime)
│   ├── 01_orchestrateur.md
│   ├── 02_architecte_gl.md
│   ├── 03_ingenieur_bdd.md
│   └── 04_chef_projet_ops.md
│
├── knowledge/                           # Base de connaissances métier GL & Sénégal
│   ├── regles_merise_isi.md             # Conventions MCD/MLD/cardinalités
│   ├── regles_uml.md                    # Conventions Classes, Use Case, Séquence
│   ├── bareme_projets_senegal.md        # Chiffrage FCFA & standards locaux (Wave/OM)
│   └── modeles_sprints.md               # Gabarits User Stories & checklists Agile
│
├── tests/                               # Jeux d'évaluation & cas de démonstration
│   ├── scenarios_demo.md                # Cas réels sénégalais de bout en bout
│   └── cas_pieges.md                    # Entrées hors-sujet, ambiguës et stress tests
│
└── docs/                                # Documentation terrain, guides & présentation
    ├── enquete_terrain.md               # Retours d'étudiants & développeurs GL
    ├── guide_connecteurs.md             # Guide d'obtention des clés gratuites
    └── presentation.md                  # Support de présentation jury
```

---

## 5. Installation, Lancement & Vérification

### Télécharger l'application Desktop Windows (`.exe` tout-en-un)
Téléchargez `SunuArchi_0.2.3_x64-setup.exe` (~7,3 Mo) depuis la page **[GitHub Releases](https://github.com/nosleepman1/sunuarchi/releases/latest)** :
- **100 % autonome** : le backend Rust (`sunuarchi-core`), SQLite, les prompts (`prompts/*.md`) et la base de connaissances (`knowledge/*.md`) sont embarqués directement dans le `.exe` (zéro serveur externe à lancer, installation utilisateur sans droits administrateur).
- **Clés API sécurisées en local** : cliquez sur **Paramètres · Clés API** en bas de la barre latérale pour saisir vos clés (DeepSeek, Groq, Gemini, Trello, ClickUp, GitHub, Slack, Gmail). Elles sont sauvegardées localement dans `%LOCALAPPDATA%\sn.isi.aubedor.sunuarchi\.env` et rechargées à chaud sans redémarrer.

### 1. Configuration des clés en mode développement (`.env`)
```bash
cp .env.exemple .env
```
Renseignez au moins une clé LLM (**DeepSeek, Groq, Gemini, Claude ou OpenAI**) — ou installez **Ollama** (`ollama pull qwen2.5:3b`) pour un usage 100 % hors-ligne.
Pour obtenir les clés gratuites de **Trello, ClickUp, GitHub Issues, Slack et Gmail**, suivez [docs/guide_connecteurs.md](docs/guide_connecteurs.md).

### 2. Lancer les différents composants
- **Application Desktop native (Tauri v2) :**
  ```bash
  cd apps/desktop-tauri && npm install && npm run tauri dev
  ```
- **API locale Axum (`http://127.0.0.1:8000`) :**
  ```bash
  cargo run -p sunuarchi-server
  ```
- **Serveur MCP (Antigravity / Cursor / Claude Desktop) :**
  ```bash
  cargo build -p sunuarchi-mcp
  # Voir le fichier exemple : docs/mcp_config.example.json
  ```
- **Extension VS Code :**
  ```bash
  cd apps/vscode-extension && npm install && npm run compile
  # Ouvrir apps/vscode-extension dans VS Code puis appuyer sur F5
  ```
- **Portail Web Produit (Next.js App Router) :**
  ```bash
  cd apps/web && npm install && npm run dev
  # Build statique GitHub Pages : npm run build (sortie dans apps/web/out/)
  ```

### 3. Tests, Audit & Documentation Rustdoc
```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps --open
```

### Règles de sécurité appliquées
- **Aucune clé API dans le code ni dans l'historique Git** (`.env` ignoré par `.gitignore`, zéro secret renvoyé par `/connectors/status` ou dans les erreurs HTTP).
- **Aucune donnée personnelle réelle** : les tests SQL génèrent exclusivement des données fictives.
- **Validation humaine (*Human-in-the-Loop*)** obligatoire (`confirmed: true`) avant toute écriture sur Trello, ClickUp, GitHub, Slack ou Gmail.
- **Sandbox SQLite durcie** : exécution en `:memory:` avec `PRAGMA foreign_keys = ON` et `SQLITE_LIMIT_ATTACHED = 0` (`ATTACH DATABASE` bloqué).
- **CORS strict** limité aux origines locales (`localhost:1420`, `tauri://localhost`).

---

## 6. Équipe — L'Aube d'Or

- **Campus :** ISI Keur Massar (Dakar, Sénégal)
- **Filière :** Génie Logiciel (Mixité L1 · L2 · L3)
- **Hackathon :** Hackathon Agents IA 2026 — Tech Galsen × AMEA ISI × Empire du Web

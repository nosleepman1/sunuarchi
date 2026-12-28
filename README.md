<div align="center">

# SunuArchi

**Atelier Multi-Agents IA 100 % Rust pour passer d'un brief métier à une architecture logicielle complète, vérifiée et *Ready-to-Code*.**

[![M8ven Score](https://m8ven.ai/badge/mcp/nosleepman1-sunuarchi-8zjmyt?v=fe5bdcf41baacd5e80fb045585652c0e)](https://m8ven.ai/mcp/nosleepman1-sunuarchi-8zjmyt?s=readme)
[![Release](https://img.shields.io/github/v/release/nosleepman1/sunuarchi?label=Release&color=0b6b4d)](https://github.com/nosleepman1/sunuarchi/releases/latest)
[![Rust](https://img.shields.io/badge/Core-100%25%20Rust-111214?logo=rust)](https://www.rust-lang.org/)
[![Tauri v2](https://img.shields.io/badge/Desktop-Tauri%20v2-24C8DB?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Tests](https://img.shields.io/badge/Tests-89%20PASS-15803d)](https://ci.ambo-tech.com)
[![License: MIT](https://img.shields.io/badge/License-MIT-4f46e5.svg)](LICENSE)

[**Portail Web**](https://sunuarchi.vercel.app) · [**Télécharger Windows (.exe)**](https://github.com/nosleepman1/sunuarchi/releases/latest) · [**Extension VS Code (.vsix)**](https://github.com/nosleepman1/sunuarchi/releases/latest) · [**Serveur MCP (M8ven)**](https://m8ven.ai/mcp/nosleepman1/sunuarchi?s=readme)

</div>

---

## Pourquoi SunuArchi ?

Avant d'écrire la première ligne de code, les équipes et étudiants en Génie Logiciel perdent des jours à aligner **cadrage métier**, **MCD Merise**, **diagrammes UML**, **schéma SQL sans erreur**, **choix d'architecture / cache Redis**, **devis commercial PDF** et **backlog Agile**.

**SunuArchi** réunit **5 agents IA spécialisés** autour d'un seul noyau **Rust (`sunuarchi-core`)** et d'un contrat JSON strict (`ProjectModel`), disponibles sur **4 surfaces synchronisées** :

1. **Application Desktop native (`Tauri v2` · 8,2 Mo)** — Workbench 3 panneaux redimensionnable, dossiers de travail PC, aperçu et génération **PDF natif (`.pdf`)**, dictée vocale Whisper.
2. **Pilotage Mobile Remote (`PWA · QR Code · SSE`)** — Lancez des analyses depuis votre téléphone, répondez aux questions multi-étapes, parcourez vos dossiers PC et recevez des **notifications temps réel**.
3. **Serveur MCP natif (`sunuarchi-mcp`)** — Branchable directement dans **Antigravity**, **Claude Code**, **Claude Desktop** et **Cursor** (4 outils déclarés avec annotations booléennes complètes).
4. **Extension VS Code (`.vsix`)** — Génération et injection directe des diagrammes, SQL et fichiers *Ready-to-Code* dans le workspace.

---

## Les 5 Agents Spécialisés

| # | Agent | Responsabilité | Sortie vérifiée |
| :--- | :--- | :--- | :--- |
| **01** | **Orchestrateur** | Cadrage interactif **Q&R multi-étapes**, garde-fou hors-sujet, routage domaine (6 playbooks) et itérations `v1 → vN` avec **Context Graph Pruning (*SynapseCode* PPR + Knapsack)**. | Brief arbitré, questions ciblées et graphe de contexte optimisé (`-40 % à -85 %` tokens). |
| **02** | **Architecte GL** | Modélisation normalisée 3FN (de 5 à **35+ entités** en mode Deep Multi-Passes) + passe critique automatique. | `ProjectModel` unique → **MCD Merise SVG**, **UML Mermaid** (Classes, MLD, Séquence, Activité), **PlantUML** (`.puml`), **StarUML** (`.mdj`). |
| **03** | **Ingénieur BDD** | Compile le DDL + Seed et **l'exécute réellement dans une sandbox SQLite `:memory:`** (`PRAGMA foreign_keys = ON`) avec boucle d'auto-réparation. | `schema.sql` + `seed.sql` prouvés à `0` erreur + endpoints REST. |
| **04** | **Chef de Projet & Ops** | Découpage Agile (Epics, P0/P1/P2, sous-tâches, assignation par email), chiffrage déterministe **FCFA/EUR/USD**, durée en semaines selon la taille d'équipe, **Devis PDF natif A4**. | Backlog pro + **Devis `.pdf`** + synchro **Trello, ClickUp, GitHub Issues, Slack, Gmail** (*Human-in-the-Loop*). |
| **05** | **Architecte Technique & Cloud** | Recommande style d'architecture, stack Front/Back/BDD, stratégie **Cache Redis**, 5 **ADR** justifiés et coûts d'hébergement Cloud mensuels en FCFA. | `ARCHITECTURE.md` + diagramme système Mermaid + estimations Cloud. |

---

## Points forts de la `v1.2.0`

- **Workbench 3 panneaux redimensionnable** : Projets → Conversations imbriquées + dossier PC lié à gauche, conversation fluide au centre, panneau droit **Connecteurs · PDF Live · Diagrammes · Ready-to-Code** pliable et agrandissable.
- **Génération `.pdf` native** : compilation directe en vrai fichier PDF A4 (Devis Commercial & Dossier d'Architecture) sans dépendance externe + prévisualisation live intégrée.
- **Dossiers de travail PC & *Ready-to-Code*** : matérialisation 1-clic dans votre répertoire local (`AGENTS.md`, `CLAUDE.md`, `.agent/rules/`, `ARCHITECTURE.md`, `BACKLOG.md`, `prisma/schema.prisma`, `openapi.yaml`, `sql/`).
- **Mode Remote Mobile PWA v3** : QR Code local + tunnel HTTPS `cloudflared` optionnel, notifications OS + carillon/vibration, explorateur/créateur de dossiers PC depuis le téléphone, dictée vocale.
- **Routeur Multi-LLMs résilient & souverain** : **Groq** (LLM + Whisper), **DeepSeek**, **Gemini**, **Claude**, **OpenAI** et **Ollama local 100 % hors-ligne** avec bascule automatique.

---

## Architecture du Système

```mermaid
flowchart TB
    subgraph CLIENTS["1. Quatre Surfaces Synchronisées"]
        DT["Desktop Native<br/>Tauri v2 · Workbench 3 Panneaux"]
        MOB["Mobile Remote PWA v3<br/>QR Code · SSE · Notifications"]
        MCP["Serveur MCP (stdio)<br/>Antigravity · Claude · Cursor"]
        VSC["Extension VS Code<br/>.vsix · Palette de commandes"]
    end

    subgraph CORE["2. Noyau 100 % Rust (crates/sunuarchi-core)"]
        A1["01 · Orchestrateur<br/>Q&amp;R · Playbooks · Context Graph PPR"]
        A2["02 · Architecte GL<br/>3FN Multi-Passes · ProjectModel"]
        A3["03 · Ingénieur BDD<br/>Sandbox SQLite :memory: + Auto-fix"]
        A4["04 · Gestion &amp; Ops<br/>Sprints · FCFA · PDF Natif"]
        A5["05 · Arch. Technique<br/>Stack · Redis · 5 ADR · Cloud"]
        A1 --> A2 --> A3 --> A4 --> A5
    end

    subgraph ENGINE["3. Moteurs, Connecteurs & Stockage"]
        LLM["Routeur Multi-LLMs + Whisper<br/>Groq · DeepSeek · Gemini · Claude · OpenAI · Ollama"]
        GEN["Générateurs Déterministes<br/>Merise SVG · Mermaid · PlantUML · StarUML · Ready-to-Code · PDF"]
        CONN["5 Connecteurs HITL + Dry-Run<br/>Trello · ClickUp · GitHub · Slack · Gmail"]
        DB["SQLite Local (sunuarchi.db)<br/>Projets · Conversations · Workspaces · Artefacts"]
    end

    DT --> CORE
    MOB --> CORE
    MCP --> CORE
    VSC --> CORE
    CORE --> LLM
    CORE --> GEN
    CORE --> CONN
    CORE --> DB
```

---

## Démarrage rapide

### 1. Installer l'application Desktop Windows (`v1.2.0`)
Téléchargez **`SunuArchi_1.2.0_x64-setup.exe`** (`8,26 Mo`) sur **[GitHub Releases](https://github.com/nosleepman1/sunuarchi/releases/latest)** ou via **[sunuarchi.vercel.app](https://sunuarchi.vercel.app)**.
- Tout est embarqué (moteur Rust, SQLite, prompts, playbooks domaines) — aucune installation Python/Node requise.
- Configurez vos clés API ou **OAuth 1-clic (GitHub / Trello)** depuis **Paramètres → Clés API & OAuth**, ou activez **Ollama** hors-ligne.

### 2. Brancher le Serveur MCP (`sunuarchi-mcp`)
Compilez le binaire MCP puis ajoutez-le à **Claude Desktop**, **Claude Code**, **Antigravity** ou **Cursor** :

```bash
cargo build --release -p sunuarchi-mcp
```

```json
{
  "mcpServers": {
    "sunuarchi": {
      "command": "/chemin/vers/sunuarchi-mcp",
      "env": {
        "GROQ_API_KEY": "gsk_...",
        "SUNUARCHI_DB_PATH": "./sunuarchi.db"
      }
    }
  }
}
```

> Les 4 outils MCP (`sunuarchi_analyze`, `sunuarchi_list_projects`, `sunuarchi_list_providers`, `sunuarchi_list_connectors`) déclarent explicitement leurs 4 annotations booléennes (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) et sont audités sur **[M8ven Trust Index](https://m8ven.ai/mcp/nosleepman1/sunuarchi?s=readme)**.

### 3. Mode développement & tests

```bash
cp .env.exemple .env

# Suite complète Rust (89 tests, clippy strict, rustdoc strict)
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Lancer l'application Desktop Tauri en dev
cd apps/desktop-tauri && npm install && npm run tauri dev

# Lancer le serveur HTTP local (extension VS Code)
cargo run -p sunuarchi-server
```

---

## Sécurité & Souveraineté

- **Zéro secret exposé** : clés API stockées localement dans `%LOCALAPPDATA%` (jamais dans le code ni dans `/connectors/status`), appairage Mobile Remote par jeton 256 bits (`HttpOnly; SameSite=Strict`, comparaison en temps constant).
- **Validation humaine (*Human-in-the-Loop*)** obligatoire (`confirmed: true`) + mode **Dry-Run** avant toute écriture sur Trello, ClickUp, GitHub, Slack ou Gmail.
- **Sandbox SQLite durcie** : exécution isolée `:memory:` avec `PRAGMA foreign_keys = ON` et `SQLITE_LIMIT_ATTACHED = 0`.
- **Protection système de fichiers** : la navigation/matérialisation de dossiers PC bloque toute écriture vers les répertoires système (`Windows`, `Program Files`, `/etc`, `/usr`, etc.).

---

## Arborescence du Monorepo

```text
sunuarchi/
├── crates/
│   ├── sunuarchi-core/        # Cœur Rust : 5 agents, Context Graph PPR, PDF natif, Remote PWA, SQLite, Connecteurs
│   ├── sunuarchi-mcp/         # Serveur MCP JSON-RPC stdio (4 outils annotés & testés)
│   └── sunuarchi-server/      # API HTTP locale Axum (port 8000) pour VS Code & outils externes
├── apps/
│   ├── desktop-tauri/         # Application Desktop Tauri v2 + React 19 + Tailwind v4 + Zod
│   ├── vscode-extension/      # Extension compagnon VS Code (.vsix)
│   └── web/                   # Portail Produit Next.js App Router (https://sunuarchi.vercel.app)
├── prompts/                   # Prompts système des agents (Markdown)
├── knowledge/                 # Règles Merise/UML, barèmes Sénégal & 6 playbooks domaines (knowledge/domains/)
└── docs/                      # Guides connecteurs, contrat MCP et documentation
```

---

## Équipe & Licence

Conçu par l'équipe **L'Aube d'Or** (**ISI Keur Massar**, Dakar — Filière Génie Logiciel) · **Licence [MIT](LICENSE)**.

Si **SunuArchi** vous fait gagner du temps sur vos architectures, vos diagrammes Merise/UML ou vos devis, n'hésitez pas à soutenir le projet avec une **étoile GitHub** ou à ouvrir une *Issue* / *Pull Request* !

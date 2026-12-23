# SunuArchi — Page de Présentation Projet

**Équipe :** L'Aube d'Or · **Campus :** ISI Keur Massar · **Filière :** Génie Logiciel (L1 · L2 · L3)
**Hackathon Agents IA 2026** — *Tech Galsen × AMEA ISI × Empire du Web*

---

## Le Problème en 1 phrase
En Génie Logiciel au Sénégal (projets académiques ISI comme prestations clients), les équipes perdent 2 à 5 jours au démarrage à transformer un besoin flou en diagrammes Merise/UML cohérents, une base SQL sans erreur, un découpage en sprints et un chiffrage réaliste en FCFA.

## Notre Solution : SunuArchi
**SunuArchi** est un atelier Desktop natif (**100 % Rust Core + Tauri v2**), accompagné d'un **Plugin MCP** (Antigravity / IDE) et d'une **Extension VS Code**, qui embarque une **équipe de 4 agents IA spécialisés** :

1. **Agent Orchestrateur** : analyse le besoin (texte ou vocal Whisper), bloque les demandes hors-sujet et relève les zones à clarifier.
2. **Agent Architecte GL** : produit un **Modèle JSON unique** converti de façon déterministe en **MCD Merise SVG** (ovales + `0,n`/`1,1`), **4 vues UML Mermaid**, **PlantUML (`.puml`)** et **StarUML (`.mdj`)**.
3. **Agent Ingénieur BDD** : génère le SQL, **l'exécute réellement dans une sandbox SQLite `:memory:` durcie** (`PRAGMA foreign_keys = ON`, `ATTACH DATABASE` bloqué) et s'auto-corrige jusqu'à `0 erreur`.
4. **Agent Gestion & Ops** : structure 3 Sprints Agile, calcule un **devis déterministe en FCFA** (incluant Wave / Orange Money) et synchronise après validation humaine vers **Trello, ClickUp, GitHub Issues, Slack et Gmail**.

## Ce qui prouve la qualité technique
- **Cœur 100 % Rust** compilé, documenté (**Rustdoc strict 0 warning**), audité (**Clippy `-D warnings` 0 warning**) et couvert par **48+ tests automatisés**.
- **Persistance locale SQLite (`sunuarchi.db`)** en transaction atomique : reprise instantanée des projets et sessions sauvegardés.
- **Résilience totale :** routeur Multi-LLMs (**DeepSeek, Groq, Gemini, Claude, OpenAI**) avec bascule automatique sur **Ollama local hors-ligne** et **mode Dry-Run** sur les 5 connecteurs si internet coupe.
- **Sécurité vérifiée :** CORS strict sur `localhost`, garde-fou *Human-in-the-Loop* (`confirmed: true`), zéro clé dans le dépôt Git, données de test 100 % fictives.

## Dépôt GitHub
https://github.com/nosleepman1/sunuarchi

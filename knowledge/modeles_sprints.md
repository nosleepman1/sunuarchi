# Gabarits Agile — Sprints, User Stories & Checklists

## Format d'une User Story
> **En tant que** `[Acteur métier]`, **je veux** `[Action précise]` **afin de** `[Bénéfice concret]`.

## Niveaux de priorité (mappés sur Trello, ClickUp et GitHub Issues)
- **`P0` (Critique / Urgent)** : indispensable pour le MVP et la démo en direct (BDD validée, parcours principal, sécurité).
- **`P1` (Haute)** : fonctionnalités métier majeures, tableaux de bord, exports.
- **`P2` (Normale)** : améliorations de confort, filtres avancés, personnalisations.

## Critères d'acceptation standards (Génie Logiciel)
- Schéma SQLite validé sans erreur avec `PRAGMA foreign_keys = ON`.
- Entrées utilisateur validées côté serveur (aucune injection SQL / XSS).
- Aucune clé API ni mot de passe dans le code source (`.env` uniquement).
- Cas d'erreur (réseau coupé, champ vide, ressource introuvable) gérés proprement.

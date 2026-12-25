# Modèles de sprints, User Stories et Definition of Done

## Modèle de User Story

**En tant que** [rôle métier], **je veux** [action/capacité] **afin de** [bénéfice vérifiable].

Exemple : « En tant que gestionnaire, je veux suivre les entrées de stock afin d'éviter les ruptures. »

Écrire une story compréhensible par l'utilisateur ; ne pas imposer une solution technique sans raison métier.

Associer à chaque tâche :
- Un titre commençant par un verbe d'action.
- Une priorité P0, P1 ou P2.
- Une estimation en heures entières.
- Un rôle responsable.
- Deux critères d'acceptation vérifiables et différents.

## Gabarit de tâche

```json
{
  "title": "Documenter les routes de commande",
  "user_story": "En tant que développeur, je veux documenter les routes afin que l'équipe puisse les intégrer.",
  "priority": "P1",
  "hours": 4,
  "role": "Backend",
  "acceptance_criteria": [
    "Chaque route précise méthode et chemin.",
    "Les réponses de succès et d'erreur sont décrites."
  ]
}
```

Les rôles attendus dans ce guide sont Backend, Frontend, BDD et DevOps.

Les priorités signifient exactement :
- P0 : critique ou bloquante.
- P1 : importante.
- P2 : confort ou amélioration.

## Sprint 1 — Fondations, BDD et authentification

- Valider le périmètre MVP, les acteurs, les rôles et les principales règles métier.
- Valider le MCD/MLD, préparer le schéma de données et les données de démonstration fictives.
- Initialiser le socle technique, les accès et l'authentification nécessaires.
- Résultat attendu : une base vérifiée et un parcours minimal de connexion, si l'authentification est nécessaire au projet.

## Sprint 2 — Cœur métier, API REST et règles de gestion

- Implémenter les parcours métier prioritaires et leurs contrôles.
- Développer et documenter les routes REST nécessaires au MVP.
- Relier interface, API et base de données ; couvrir les erreurs attendues.
- Résultat attendu : un scénario métier principal démontrable de bout en bout.

## Sprint 3 — Paiements, tests, déploiement et documentation

- Intégrer uniquement les moyens de paiement explicitement demandés ou validés.
- Prévoir un environnement de test pour les paiements. Ne jamais utiliser de vraies transactions pour les démonstrations.
- Tester les parcours nominaux, les erreurs, les permissions et les paiements lorsque ceux-ci sont prévus.
- Préparer le déploiement, les consignes d'installation et la documentation de démonstration.
- Résultat attendu : un MVP vérifié, documenté et présentable.

## Règles générales de planification

- Les trois sprints servent de structure de planification et doivent respecter les dépendances entre tâches.
- Adapter les tâches à la taille et à la complexité réelles du projet.
- Ne pas créer de tâche artificielle : si une fonctionnalité n'est pas nécessaire, ne pas la planifier.
- Chaque sprint de la structure à trois sprints contient au moins une tâche pertinente et un résultat démontrable.
- Ne fabrique pas de tâche pour remplir un sprint ; si nécessaire, rééquilibre le découpage en respectant les dépendances.
- Placer les prérequis avant les travaux qui en dépendent.
- Répartir le travail de façon réaliste selon les capacités connues de l'équipe.
- Les estimations en heures doivent correspondre à la complexité réelle des tâches et aux compétences disponibles.
- Ne pas inventer une capacité de travail ni promettre une date de livraison sans estimation validée.
- Si des informations essentielles manquent, signaler les hypothèses au lieu d'inventer des exigences.

## Definition of Done — projet académique ISI

Une tâche ou fonctionnalité est considérée comme terminée lorsque les conditions applicables sont satisfaites :

- [ ] Les exigences prioritaires et règles métier sont relues avec le porteur du projet.
- [ ] Le MCD est validé et les entités, associations et cardinalités sont cohérentes.
- [ ] Le SQL s'exécute sans erreur ; les contraintes et relations importantes sont testées.
- [ ] Les données de test sont fictives et ne contiennent aucune donnée personnelle réelle.
- [ ] Les routes API sont documentées ; méthodes, chemins et réponses principales sont vérifiés.
- [ ] Les deux critères d'acceptation de chaque tâche sont satisfaits.
- [ ] Les tests utiles sont exécutés et les erreurs connues sont communiquées.
- [ ] Le dépôt Git est propre, les changements sont relus et aucun secret n'est versionné.
- [ ] Les étapes de lancement et de démonstration sont documentées.
- [ ] Les fonctionnalités non terminées sont clairement identifiées et ne sont pas présentées comme validées.

## Labels pour les outils de suivi

| Priorité | Sens | Trello | ClickUp | GitHub Issues |
| --- | --- | --- | --- | --- |
| P0 | Critique / bloquante | `P0` rouge | Urgent | `P0` |
| P1 | Importante | `P1` orange | High | `P1` |
| P2 | Confort / amélioration | `P2` bleu ou gris | Normal | `P2` |

Ajouter un label de sprint séparé (`Sprint 1`, `Sprint 2`, `Sprint 3`) si l'outil le permet.

Adapter les noms et couleurs à l'espace existant, sans changer la signification des priorités.

La présence d'un label ou d'une tâche préparée n'autorise jamais une synchronisation sans validation humaine.
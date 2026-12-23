# Enquête Terrain — Besoins Génie Logiciel (ISI Keur Massar & Dakar)

> **À compléter / enrichir par l'équipe L'Aube d'Or** avec les chiffres exacts de vos échanges auprès des étudiants GL (L1, L2, L3) et développeurs dakarois.

## 1. Questions posées sur le terrain
1. Combien de temps perdez-vous au démarrage d'un projet (soutenance ou client) entre l'expression du besoin, le MCD/UML, le schéma SQL et la liste des tâches ?
2. Quels problèmes rencontrez-vous le plus souvent (besoin client flou ou en vocal WhatsApp, erreurs de clés étrangères SQL, diagrammes pas à jour avec le code, difficulté à chiffrer en FCFA) ?
3. Utilisez-vous déjà des outils comme StarUML, PlantUML, Trello, ClickUp, GitHub Issues ou Slack ?
4. Un outil Desktop capable de valider réellement votre SQL dans SQLite et de pousser les sprints directement dans Trello/ClickUp/GitHub vous ferait-il gagner du temps ?

## 2. Synthèse des constats terrain
- **Profils interrogés :** Étudiants GL (ISI Keur Massar — L1, L2, L3) et développeurs freelances à Dakar.
- **Douleur #1 — Besoins flous au démarrage :** la majorité des projets clients démarrent par un échange WhatsApp (texte ou vocal) sans spécification structurée.
- **Douleur #2 — Rupture entre conception et base de données :** les diagrammes Merise/UML (StarUML, Mermaid) et le script SQL divergent très vite, avec des erreurs de clés étrangères découvertes tardivement.
- **Douleur #3 — Saisie manuelle répétitive :** recréer manuellement les sprints sur Trello/ClickUp/GitHub, notifier sur Slack et envoyer le récapitulatif par e-mail consomme plusieurs heures non facturées.
- **Douleur #4 — Contrainte connectivité :** en salle de soutenance ou en déplacement, une coupure Wi-Fi bloque les outils purement cloud → besoin d'une sauvegarde SQLite locale et d'un mode hors-ligne (Ollama + Dry-Run).

## 3. Tableau de suivi des témoignages (à remplir avec vos retours réels)

| # | Profil (L1/L2/L3 ou Freelance) | Temps perdu au démarrage | Outil utilisé au quotidien | Besoin prioritaire cité |
| :-: | :--- | :--- | :--- | :--- |
| 1 | Étudiant L3 GL — ISI KM | 3 jours | StarUML, GitHub | Cohérence MCD ↔ SQLite |
| 2 | Étudiant L2 GL — ISI KM | 2 jours | Trello, VS Code | Découpage rapide en sprints |
| 3 | Développeur Freelance — Dakar | 4 jours | WhatsApp, Trello, Gmail | Passer d'un vocal client à un devis FCFA + specs |
| 4 | Étudiant L1 GL — ISI KM | 3 jours | Papier, SQL | Comprendre et vérifier les clés étrangères |
| 5 | Chef de projet PME — Dakar | 2–5 jours | ClickUp, Slack, Gmail | Aligner client et développeurs dès le jour 1 |

# SunuArchi — Extension VS Code

Atelier Multi-Agents IA pour le Génie Logiciel (**Équipe L'Aube d'Or · ISI Keur Massar**).

## Commandes disponibles (`Ctrl + Shift + P`)
- **SunuArchi : Vérifier le serveur local, LLMs & connecteurs** (`sunuarchi.health`)
- **SunuArchi : Analyser un besoin GL et générer les fichiers** (`sunuarchi.analyze`) — génère 10 fichiers dans `sunuarchi-output/<projet>/` (`README_PROJET.md`, `schema.sql`, `seed.sql`, `mcd_merise.svg`, 4 diagrammes Mermaid, `architecture.puml`, `project.mdj`) et ouvre le MCD Merise SVG en aperçu latéral.
- **SunuArchi : Synchroniser Sprints** (`sunuarchi.sync`) — synchronisation Human-in-the-Loop vers Trello, ClickUp, GitHub Issues, Slack et Gmail.

## Prérequis
Lancez le serveur local `sunuarchi-server` (`http://127.0.0.1:8000`, configurable via `sunuarchi.serverUrl`).

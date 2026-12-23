# Scénarios de Démonstration — SunuArchi (Contexte Sénégal)

Ces 5 scénarios réels permettent de tester la pipeline complète des 4 agents (MCD Merise SVG, UML Mermaid, PlantUML `.puml`, StarUML `.mdj`, SQLite validé, Sprints, devis FCFA et synchronisation Trello/ClickUp/GitHub/Slack/Gmail).

---

## Scénario 1 — Boutique & Crédit Client (Keur Massar)
> **Prompt :** « Application de gestion pour une boutique à Keur Massar : suivi des produits et stocks, ventes au comptant ou à crédit client, paiements Wave et Orange Money, génération de reçus et alertes de rupture de stock. »
- **Attendus :** 5–7 entités (`Client`, `Produit`, `Vente`, `LigneVente`, `Paiement`, `MouvementStock`), paiements `Wave` + `Orange Money`, SQLite validé à `0 erreur`, 3 sprints, estimation FCFA incluant passerelles mobiles.

## Scénario 2 — Pharmacies de Garde (Dakar)
> **Prompt :** « Plateforme de localisation des pharmacies de garde à Dakar avec recherche de disponibilité de médicaments, réservation en ligne avec ordonnance, suivi de retrait et paiement Wave. »
- **Attendus :** Entités `Pharmacie`, `Medicament`, `Patient`, `Reservation`, `Ordonnance` ; association N-N `Stocker` (table de jointure générée automatiquement) ; diagramme de séquence complet.

## Scénario 3 — Gestion des Stages & Soutenances (ISI)
> **Prompt :** « Système de gestion des stages et soutenances pour étudiants en Génie Logiciel à l'ISI : dépôt de conventions, affectation des encadreurs, planification des jurys par campus (Dieuppeul, Siège, Keur Massar), saisie des notes et archivage des mémoires. »
- **Attendus :** Entités `Etudiant`, `Entreprise`, `Stage`, `Encadreur`, `Soutenance`, `Campus` ; cardinalités `0,n` et `1,1` propres sur le MCD Merise SVG.

## Scénario 4 — Gestion de Tontines Digitales
> **Prompt :** « Application web et mobile de gestion de tontines au Sénégal : création de groupes, calendrier de cotisations mensuelles en FCFA, tirage ou ordre des bénéficiaires, encaissement Wave / Orange Money et rappels automatiques. »
- **Attendus :** Entités `Membre`, `Tontine`, `Cotisation`, `TourBeneficiaire`, `Transaction` ; devis FCFA cohérent avec intégration paiement mobile.

## Scénario 5 — Livraison Urbaine & Coursiers (Dakar)
> **Prompt :** « Plateforme de gestion de livraisons express à Dakar : prise de commande par des marchands, affectation aux livreurs moto, suivi des statuts en temps réel, paiement à la livraison ou par Wave et calcul de la commission journalière. »
- **Attendus :** Entités `Marchand`, `Livreur`, `Colis`, `Course`, `Paiement` ; endpoints REST CRUD complets.

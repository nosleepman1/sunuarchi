# Scénarios de démonstration — Agent 02 Architecte GL

Saisir ou dicter l'énoncé, puis comparer le résultat aux attentes. Le modèle peut varier
un peu : vérifier le sens, pas le mot exact.

## Scénario 1 — Boutique à Keur Massar
**Énoncé :** « Je gère une boutique à Keur Massar. Je veux suivre mon stock, mes fournisseurs
et mes ventes, y compris à crédit. Les clients paient en espèces, Wave ou Orange Money,
parfois en plusieurs fois. »

- **Entités :** Client, Vente, Produit, Paiement, Fournisseur
- **Associations :**
  - `Client 0,n — Effectuer — 0,1 Vente`
  - `Vente 1,n — Contenir — 0,n Produit` (quantite, prix_unitaire)
  - `Vente 0,n — Regler — 1,1 Paiement`
  - `Fournisseur 0,n — Fournir — 1,1 Produit`
- **Paiements :** Wave, Orange Money
- **Endpoints :** `POST /api/ventes`, `GET /api/produits`, `POST /api/paiements`,
  `GET /api/clients/{id}/credits`

## Scénario 2 — Pharmacies de garde à Dakar
**Énoncé :** « Je veux une application qui montre les pharmacies de garde à Dakar par quartier,
avec les médicaments disponibles et leur prix. Chaque pharmacien met à jour sa pharmacie. »

- **Entités :** Quartier, Pharmacie, Garde, Medicament, Pharmacien
- **Associations :**
  - `Quartier 0,n — Situer — 1,1 Pharmacie`
  - `Pharmacie 0,n — Assurer — 0,n Garde`
  - `Pharmacie 0,n — Proposer — 0,n Medicament` (quantite, prix)
  - `Pharmacien 1,1 — Gerer — 1,n Pharmacie`
- **Paiements :** aucun (le besoin n'encaisse rien)
- **Endpoints :** `GET /api/gardes`, `GET /api/pharmacies`, `GET /api/medicaments`,
  `PUT /api/pharmacies/{id}/medicaments`

## Scénario 3 — Stages et soutenances à l'ISI
**Énoncé :** « Je veux gérer les stages des étudiants de l'ISI : l'entreprise d'accueil,
l'encadrant, la programmation des soutenances dans les salles, le jury et les notes. »

- **Entités :** Etudiant, Entreprise, Stage, Enseignant, Soutenance, Salle
- **Associations :**
  - `Etudiant 0,n — Realiser — 1,1 Stage`
  - `Entreprise 0,n — Accueillir — 1,1 Stage`
  - `Enseignant 0,n — Encadrer — 0,1 Stage`
  - `Soutenance 1,1 — Conclure — 0,1 Stage`
  - `Salle 0,n — Abriter — 1,1 Soutenance`
  - `Enseignant 0,n — Juger — 1,n Soutenance` (role_jury)
- **Paiements :** aucun
- **Endpoints :** `POST /api/stages`, `POST /api/soutenances`, `GET /api/soutenances`,
  `PATCH /api/soutenances/{id}/note`

## Scénario 4 — Livraison urbaine à Dakar
**Énoncé :** « Une plateforme où des commerçants de Dakar vendent leurs produits, les clients
commandent, paient par Wave ou Orange Money et un livreur assure la livraison. »

- **Entités :** Client, Commercant, Produit, Commande, Paiement, Livraison, Livreur
- **Associations :**
  - `Commercant 0,n — Vendre — 1,1 Produit`
  - `Client 0,n — Passer — 1,1 Commande`
  - `Commande 1,n — Contenir — 0,n Produit` (quantite, prix_unitaire)
  - `Commande 0,n — Regler — 1,1 Paiement`
  - `Livraison 1,1 — Acheminer — 0,1 Commande`
  - `Livreur 0,n — Effectuer — 1,1 Livraison`
- **Paiements :** Wave, Orange Money
- **Endpoints :** `POST /api/commandes`, `POST /api/paiements`,
  `PATCH /api/livraisons/{id}/statut`, `GET /api/commandes/{id}`

## Grille de validation (pour chaque scénario)
- [ ] 5 à 8 entités sur scénario simple (15 à 35+ sur plateforme Entreprise), chacune avec `id` et au moins 3 attributs métier
- [ ] Cardinalités normalisées (`0,1`, `1,1`, `0,n`, `1,n`) et lisibles dans les deux sens
- [ ] Aucune clé étrangère saisie comme attribut
- [ ] SQL validé par la sandbox sans erreur (`PRAGMA foreign_keys = ON`)
- [ ] MCD SVG, diagrammes UML et Architecture & Stack (Agent 05) affichés
- [ ] 3 sprints (simple) à 5+ sprints (Entreprise) avec priorités P0, P1, P2, sous-tâches et chiffrage FCFA

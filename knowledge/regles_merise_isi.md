# Règles Merise — Normes Académiques ISI (Dakar)

## 1. Modèle Conceptuel de Données (MCD)
- **Entité :** représente un objet métier concret (ex. `Client`, `Produit`, `Vente`, `Pharmacie`). Nom au singulier.
- **Identifiant (Clé primaire) :** chaque entité possède un identifiant unique explicite en tête d'entité (`id_client`, `id_produit`), souligné graphiquement sur le MCD.
- **Association :** représente un lien verbal entre entités (ex. `Effectuer`, `Contenir`, `Payer`, `Livrer`). Elle peut porter des attributs (ex. `quantite` sur `Contenir`).
- **Cardinalités autorisées uniquement :**
  - `0,1` : au plus un (optionnel)
  - `1,1` : exactement un (obligatoire)
  - `0,n` : zéro ou plusieurs
  - `1,n` : au moins un ou plusieurs

## 2. Règles de passage MCD → MLD / MPD (SQLite)
- **Relation 1-N (`0,n` ou `1,n` d'un côté, `0,1` ou `1,1` de l'autre) :** la clé primaire de l'entité côté `n` migre comme **clé étrangère (`FOREIGN KEY`)** dans la table côté `1`.
- **Relation N-N (`0,n`/`1,n` des deux côtés) :** création obligatoire d'une **table d'association** portant les deux clés étrangères en clé primaire composite + les éventuels attributs porteurs (`quantite`, `date_affectation`).
- **Intégrité référentielle :** toujours activer `PRAGMA foreign_keys = ON` et créer les tables parentes avant les tables enfants.

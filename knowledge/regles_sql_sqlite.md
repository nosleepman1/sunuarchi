# Règles SQL SQLite (SunuArchi)

## 1. Du MLD au MPD

### Association 1-N
Client 0,n — Passer — 1,1 Commande : la clé étrangère va du côté 1,1.
Si le côté est 0,1, la clé étrangère peut être NULL (pas de NOT NULL).

```sql
CREATE TABLE client (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  nom TEXT NOT NULL
);
CREATE TABLE commande (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  client_id INTEGER NOT NULL REFERENCES client(id) ON DELETE RESTRICT,
  statut TEXT NOT NULL CHECK (statut IN ('en_attente','paye','annule')),
  date_creation TEXT DEFAULT CURRENT_TIMESTAMP
);
```

### Association N-N
Commande 1,n — Contenir — 0,n Produit (attribut quantite) : table associative.

```sql
CREATE TABLE produit (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  nom TEXT NOT NULL,
  prix_fcfa INTEGER NOT NULL CHECK (prix_fcfa > 0),
  disponible INTEGER NOT NULL DEFAULT 1 CHECK (disponible IN (0,1))
);
CREATE TABLE commande_produit (
  commande_id INTEGER NOT NULL REFERENCES commande(id) ON DELETE CASCADE,
  produit_id INTEGER NOT NULL REFERENCES produit(id) ON DELETE RESTRICT,
  quantite INTEGER NOT NULL CHECK (quantite > 0),
  PRIMARY KEY (commande_id, produit_id)
);
```

## 2. Pièges : MySQL / PostgreSQL vers SQLite

| Ailleurs | En SQLite |
|---|---|
| AUTO_INCREMENT, SERIAL | INTEGER PRIMARY KEY AUTOINCREMENT |
| BOOLEAN | INTEGER CHECK (col IN (0,1)) |
| ENUM('a','b') | TEXT CHECK (col IN ('a','b')) |
| VARCHAR(120) | TEXT (SQLite ignore la longueur) |
| DATETIME DEFAULT NOW() | TEXT DEFAULT CURRENT_TIMESTAMP |
| INDEX dans CREATE TABLE | CREATE INDEX séparé |
| Colonne après `FOREIGN KEY (...)` | Interdit en SQLite : toutes les colonnes d'abord, toutes les contraintes de table à la fin |

Les clés étrangères exigent `PRAGMA foreign_keys = ON` (activé par la sandbox SunuArchi). En cas de référence circulaire entre deux tables, rendre la clé étrangère de retour nullable.

## 3. Données de test (seed.sql)

- Données 100 % fictives, aucune personne réelle.
- Villes : Dakar, Thiès, Keur Massar. Montants réalistes en FCFA.
- Téléphones fictifs : +221 77 000 00 01. E-mails : demo@exemple.sn.
- Insérer les tables parentes avant les tables enfants.

```sql
INSERT INTO client (id, nom) VALUES (1, 'Client Démo');
INSERT INTO produit (id, nom, prix_fcfa) VALUES (1, 'Sac de riz 25 kg', 12500);
INSERT INTO commande (id, client_id, statut) VALUES (1, 1, 'paye');
INSERT INTO commande_produit (commande_id, produit_id, quantite) VALUES (1, 1, 2);
```

## 4. Index
Créer un index sur les colonnes souvent filtrées ou jointes.

```sql
CREATE INDEX idx_commande_client_id ON commande(client_id);
CREATE INDEX idx_commande_statut ON commande(statut);
CREATE INDEX idx_commande_date_creation ON commande(date_creation);
```

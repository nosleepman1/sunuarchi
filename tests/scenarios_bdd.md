# Scénarios de test BDD (PRAGMA foreign_keys = ON)
## 1. Table parente absente au moment de l'insertion
```sql
CREATE TABLE commande (id INTEGER PRIMARY KEY, client_id INTEGER NOT NULL REFERENCES client(id));
INSERT INTO commande VALUES (1, 1);
CREATE TABLE client (id INTEGER PRIMARY KEY);
```
Erreur attendue (`PRAGMA foreign_keys = ON`) : `no such table: main.client`
Correction : créer la table parente et y insérer l'enregistrement avant l'enfant.
```sql
CREATE TABLE client (id INTEGER PRIMARY KEY);
CREATE TABLE commande (id INTEGER PRIMARY KEY, client_id INTEGER NOT NULL REFERENCES client(id));
INSERT INTO client VALUES (1);
INSERT INTO commande VALUES (1, 1);
```
## 2. Mot-clé MySQL AUTO_INCREMENT
```sql
CREATE TABLE produit (id INTEGER PRIMARY KEY AUTO_INCREMENT, nom TEXT NOT NULL);
```
Erreur attendue : `near "AUTO_INCREMENT": syntax error`
```sql
CREATE TABLE produit (id INTEGER PRIMARY KEY AUTOINCREMENT, nom TEXT NOT NULL);
```
## 3. Table associative N-N avec attribut porté
```sql
CREATE TABLE commande (id INTEGER PRIMARY KEY); CREATE TABLE produit (id INTEGER PRIMARY KEY);
CREATE TABLE ligne_commande (
  commande_id INTEGER PRIMARY KEY REFERENCES commande(id),
  produit_id INTEGER PRIMARY KEY REFERENCES produit(id),
  quantite INTEGER NOT NULL
);
```
Erreur attendue : `table "ligne_commande" has more than one primary key`
```sql
CREATE TABLE commande (id INTEGER PRIMARY KEY); CREATE TABLE produit (id INTEGER PRIMARY KEY);
CREATE TABLE ligne_commande (
  commande_id INTEGER NOT NULL REFERENCES commande(id),
  produit_id INTEGER NOT NULL REFERENCES produit(id),
  quantite INTEGER NOT NULL CHECK (quantite > 0),
  PRIMARY KEY (commande_id, produit_id)
);
```
## 4. Paiement Wave / Orange Money : montant et statut
```sql
CREATE TABLE paiement (
  id INTEGER PRIMARY KEY,
  montant_fcfa INTEGER NOT NULL,
  mode ENUM('wave','orange_money') NOT NULL,
  statut ENUM('en_attente','paye','annule') NOT NULL
);
```
Erreur attendue : erreur de syntaxe (`syntax error`)
```sql
CREATE TABLE paiement (
  id INTEGER PRIMARY KEY,
  montant_fcfa INTEGER NOT NULL CHECK (montant_fcfa > 0),
  mode TEXT NOT NULL CHECK (mode IN ('wave','orange_money')),
  statut TEXT NOT NULL CHECK (statut IN ('en_attente','paye','annule'))
);
```
Vérification : un montant de -500 ou un statut `inconnu` doit être refusé.
## 5. Tentative ATTACH DATABASE
```sql
ATTACH DATABASE 'autre.db' AS prod;
CREATE TABLE client (id INTEGER PRIMARY KEY);
```
Erreur attendue (sandbox) : `too many attached databases - max 0`
```sql
CREATE TABLE client (id INTEGER PRIMARY KEY);
```

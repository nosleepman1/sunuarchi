# Règles de Modélisation UML — SunuArchi

## 1. Diagramme de Classes
- Noms de classes en `PascalCase` au singulier (`Client`, `TransactionWave`, `Ordonnance`).
- Attributs typés en `snake_case` ; méthodes métier cohérentes avec les cas d'utilisation (`calculer_solde`, `valider_paiement`).
- Multiplicité UML dérivée directement des cardinalités Merise : `0,1 → 0..1`, `1,1 → 1`, `0,n → 0..*`, `1,n → 1..*`.

## 2. Diagramme de Cas d'Utilisation (Use Case)
- Identifier les acteurs humains (ex. `Gérant`, `Client`, `Pharmacien`, `Étudiant`) et les systèmes externes (ex. `Passerelle Wave`, `Service SMS`).
- Formuler chaque cas d'utilisation par un verbe d'action à l'infinitif (`Enregistrer une vente`, `Encaisser un crédit client`).

## 3. Diagrammes de Séquence & d'Activité
- Décrire le flux principal de bout en bout : `Acteur → Interface → API Backend → Base de données` (+ appel passerelle paiement si applicable).
- Maintenir la cohérence stricte entre les noms de classes, d'acteurs et de tables SQL.

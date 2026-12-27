# Playbook Domaine — EdTech, Écoles & Formation

## Entités métier incontournables (3FN)
- `Utilisateur`, `Etablissement`, `Filiere`, `Classe` / `Promotion`, `Cours` / `Module`, `Enseignant`, `Etudiant`, `Inscription`, `Seance`, `Presence`, `Evaluation`, `Note`, `Scolarite` / `EcheanceFrais`, `Paiement`, `RessourcePedagogique`.
## Règles métier clés
- Unicité des inscriptions par `(etudiant_id, annee_academique, classe_id)`.
- Calcul des moyennes et bulletins dérivé dynamiquement depuis `Note` et coefficients (ne pas stocker de moyenne redondante modifiable).
- Suivi des mensualités de scolarité avec reçus FCFA horodatés.

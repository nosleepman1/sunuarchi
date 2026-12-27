# Playbook Domaine — Immobilier & Gestion Locative

## Entités métier incontournables (3FN)
- `Utilisateur`, `Agence`, `Proprietaire`, `Bien`, `TypeBien`, `DetailLocation` / `DetailVente` (spécialisation propre sans colonnes nulles), `ImageBien`, `Publication`, `DemandeLocation`, `Bail`, `Echeance`, `Paiement`, `Imputation`, `Quittance`, `Incident`, `PhotoIncident`, `Conversation`, `Message`.
## Règles métier clés
- Un bien est destiné à la vente ou à la location via spécialisation dédiée.
- Les montants d'un `Bail` (loyer, charges, caution) sont figés à la signature.
- Un `Paiement` s'impute ligne par ligne sur les `Echeance`s dues (`Imputation`) sans jamais dépasser le reste dû.
- Quittance générée automatiquement à la confirmation Wave / Orange Money / PayDunya.

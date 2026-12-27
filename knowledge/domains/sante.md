# Playbook Domaine — Santé, Cliniques & Pharmacies

## Entités métier incontournables (3FN)
- `Utilisateur`, `Patient`, `Medecin`, `Specialite`, `Salle` / `Cabinet`, `RendezVous`, `Consultation`, `Ordonnance`, `Medicament`, `LigneOrdonnance`, `Facture`, `Paiement`, `Mutuelle` / `Assurance`.
## Règles métier clés
- Contrainte anti-chevauchement `UNIQUE(medecin_id, date_heure)` sur `RendezVous`.
- Traçabilité stricte et confidentialité des dossiers médicaux (RBAC par rôle, audit logs obligatoires, **jamais en cache Redis public**).
- Gestion prise en charge mutuelle (part mutuelle vs ticket modérateur patient en FCFA).

# Playbook Domaine — FinTech, Paiements & Microfinance

## Entités métier incontournables (3FN)
- `Utilisateur`, `Compte`, `Portefeuille`, `Transaction`, `EcritureComptable` (double-entrée débit/crédit), `WebhookLog`, `Beneficiaire`, `DocumentKYC`, `Plafond`, `AlerteFraude`, `AuditLog`.
## Règles métier clés
- Journalisation immuable de chaque transaction (aucune suppression physique : annulation par écriture compensatoire).
- Clé d'idempotence obligatoire (`idempotency_key UNIQUE`) et vérification de signature cryptographique des webhooks.
- Transactions ACID strictes avec verrou pessimiste (`SELECT ... FOR UPDATE`), **zéro cache sur soldes**.

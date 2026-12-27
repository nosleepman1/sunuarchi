# Playbook Domaine — Logistique, Transport & Livraison

## Entités métier incontournables (3FN)
- `Utilisateur`, `Client`, `Expediteur`, `Colis`, `Tournee`, `Livreur`, `Vehicule`, `PointRelais`, `ZoneTarifaire`, `EtapeSuivi` (statuts horodatés + GPS), `Paiement`, `PreuveLivraison` (OTP / photo / signature).
## Règles métier clés
- Historique complet des statuts de colis via `EtapeSuivi` (jamais écraser l'historique).
- Preuve de livraison sécurisée par code OTP ou scan QR.
- Cache Redis sur les grilles tarifaires par zone ; géolocalisation temps réel par WebSocket / Redis PubSub.

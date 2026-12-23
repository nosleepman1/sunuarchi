# Référentiel Projets Logiciels — Sénégal & Marché Dakar

## 1. Réalités métier locales à intégrer
- **Devise :** montants stockés en entiers **FCFA** (éviter les flottants pour la monnaie afin d'éviter les erreurs d'arrondi).
- **Paiements locaux :** **Wave**, **Orange Money**, **Free Money**, **PayDunya**, ainsi que le paiement **espèces** et le **crédit client** (très courant dans les boutiques et PME dakaroises).
- **Téléphone :** format sénégalais `+221 7X XXX XX XX` (stocké en `TEXT` / `VARCHAR(20)`).
- **Connectivité :** prévoir la tolérance aux coupures réseau (sauvegarde locale, reprise de session, mode hors-ligne).
- **Données personnelles (CDP Sénégal) :** ne jamais utiliser de vraies données clients sans consentement ; les jeux de test utilisent exclusivement des profils fictifs.

## 2. Repères de chiffrage (calculés de manière déterministe en Rust)
- **Taux horaire indicatif PME / freelance Dakar :** `10 000` à `15 000 FCFA / heure`.
- **Socle conception & BDD :** `8 h + 3 h` par entité métier.
- **API & logique métier :** `6 h + 4 h` par cas d'utilisation.
- **Interfaces & tableaux de bord :** `8 h + 4 h` par entité principale.
- **Intégration paiement mobile (Wave / OM / PayDunya) :** `+10 h` par passerelle (signature webhook, idempotence, tests sandbox).
- **Tests, sécurité & déploiement :** `+15 %` de la charge totale.

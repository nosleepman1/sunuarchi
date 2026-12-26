# SunuArchi — CI/CD Autonome sur VPS (Woodpecker CI v3 + Caddy HTTPS)

Cette infrastructure exécute **100 % des pipelines CI/CD SunuArchi** directement sur votre VPS Ubuntu/Debian (Rust Core/Server/MCP, Desktop UI, Extension VS Code, Portail Next.js et Releases Linux/VSIX) avec remontée automatique des statuts **vert / rouge** sur chaque commit et Pull Request GitHub — **sans dépendre de GitHub Actions**.

---

## Architecture sur le VPS

- **Caddy 2** : reverse proxy HTTPS automatique (certificat Let's Encrypt gratuit, ports `80`/`443` uniquement).
- **Woodpecker Server v3** : interface web + réception des webhooks GitHub + API Commit Status. **Fermé au public** (`WOODPECKER_OPEN=false`, restreint à `nosleepman1`), ports `8000`/`9000` isolés dans le réseau Docker privé.
- **Woodpecker Agent v3** : exécute `.woodpecker/ci.yml` et `.woodpecker/release.yml` dans des conteneurs Docker isolés (`rust:1-bookworm`, `node:22-bookworm-slim`).

---

## Installation en 5 minutes

### Étape 1 — Choisir votre URL HTTPS (`CI_DOMAIN`)
- **Avec un nom de domaine :** créez un enregistrement DNS `A` pointant `ci.votredomaine.com` vers l'IP publique de votre VPS.
- **Sans nom de domaine (gratuit et immédiat) :** utilisez `ci.<IP_DU_VPS>.sslip.io` (exemple : `ci.51.158.10.22.sslip.io`). Caddy obtiendra automatiquement un vrai certificat HTTPS Let's Encrypt dessus.

### Étape 2 — Créer la GitHub OAuth App (1 minute)
1. Allez sur **GitHub → Settings → Developer settings → OAuth Apps → New OAuth App**.
2. Remplissez :
   - **Application name :** `SunuArchi CI`
   - **Homepage URL :** `https://<CI_DOMAIN>`
   - **Authorization callback URL :** `https://<CI_DOMAIN>/authorize`
3. Copiez le **Client ID** et générez un **Client Secret**.

### Étape 3 — Copier `infra/vps-ci/` sur le VPS et lancer l'installation
Depuis votre PC Windows (PowerShell) :
```powershell
scp -r "infra/vps-ci" root@<IP_DU_VPS>:/opt/sunuarchi-ci
ssh root@<IP_DU_VPS>
```

Sur le VPS :
```bash
cd /opt/sunuarchi-ci
cp .env.example .env
nano .env   # Renseignez CI_DOMAIN, WOODPECKER_GITHUB_CLIENT, WOODPECKER_GITHUB_SECRET
sudo bash install-vps.sh
```

> `install-vps.sh` installe Docker + Compose, crée un swap de 4 Go (anti-OOM pour Rust), active UFW (`22/80/443`), génère un secret 256-bit `WOODPECKER_AGENT_SECRET` et démarre la stack en HTTPS.

### Étape 4 — Activer le dépôt dans Woodpecker
1. Ouvrez `https://<CI_DOMAIN>` et connectez-vous avec GitHub (`nosleepman1`).
2. Cliquez sur **Add repository** → activez **`nosleepman1/sunuarchi`**.
   Woodpecker crée automatiquement le **Webhook GitHub** sur le dépôt !
3. *(Optionnel pour `.woodpecker/release.yml`)* Dans les paramètres du dépôt Woodpecker → **Secrets**, ajoutez `github_release_token` (un PAT GitHub `contents: write`) pour publier automatiquement les binaires Linux & `.vsix` à chaque tag `v*`.

---

## Commandes d'exploitation utiles sur le VPS

```bash
cd /opt/sunuarchi-ci
docker compose ps                         # Vérifier l'état des 3 conteneurs
docker compose logs -f woodpecker-server  # Suivre les webhooks GitHub en direct
docker compose logs -f woodpecker-agent   # Suivre les builds Docker
docker system prune -af --filter "until=168h"  # Nettoyer les vieilles images CI (> 7 jours)
```

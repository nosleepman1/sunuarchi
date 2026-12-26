#!/usr/bin/env bash
set -euo pipefail

# =============================================================================
# Installation clé-en-main de Woodpecker CI v3 + Caddy HTTPS sur VPS Ubuntu/Debian
# Usage : sudo bash install-vps.sh
# =============================================================================

if [[ "${EUID}" -ne 0 ]]; then
  echo "[ERREUR] Lancez ce script avec sudo : sudo bash install-vps.sh" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${SCRIPT_DIR}"

echo "==> 1/6 Vérification du swap (anti-OOM lors des builds Rust)"
if ! swapon --show | grep -q '/'; then
  echo "    Création d'un fichier swap de 4 Go..."
  fallocate -l 4G /swapfile || dd if=/dev/zero of=/swapfile bs=1M count=4096 status=progress
  chmod 600 /swapfile
  mkswap /swapfile
  swapon /swapfile
  if ! grep -q '/swapfile' /etc/fstab; then
    echo '/swapfile none swap sw 0 0' >> /etc/fstab
  fi
else
  echo "    Swap déjà actif."
fi

echo "==> 2/6 Installation de Docker Engine & Docker Compose plugin"
if ! command -v docker >/dev/null 2>&1; then
  apt-get update -y
  apt-get install -y ca-certificates curl gnupg openssl ufw
  install -m 0755 -d /etc/apt/keyrings
  . /etc/os-release
  curl -fsSL "https://download.docker.com/linux/${ID}/gpg" -o /etc/apt/keyrings/docker.asc
  chmod a+r /etc/apt/keyrings/docker.asc
  echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/${ID} ${VERSION_CODENAME} stable" \
    > /etc/apt/sources.list.d/docker.list
  apt-get update -y
  apt-get install -y docker-ce docker-ce-cli containerd.io docker-compose-plugin
  systemctl enable --now docker
else
  echo "    Docker déjà installé ($(docker --version))."
fi

echo "==> 3/6 Configuration du pare-feu UFW (port SSH actif + HTTP 80 + HTTPS 443)"
if command -v ufw >/dev/null 2>&1; then
  # Détecte le port SSH courant (ex. 49152) pour ne JAMAIS couper l'accès SSH !
  ACTIVE_SSH_PORT="${SSH_PORT:-}"
  if [[ -z "${ACTIVE_SSH_PORT}" && -n "${SSH_CONNECTION:-}" ]]; then
    ACTIVE_SSH_PORT="$(echo "${SSH_CONNECTION}" | awk '{print $4}')"
  fi
  if [[ -z "${ACTIVE_SSH_PORT}" ]]; then
    ACTIVE_SSH_PORT="$(sshd -T 2>/dev/null | awk '/^port / {print $2; exit}')"
  fi
  ACTIVE_SSH_PORT="${ACTIVE_SSH_PORT:-22}"
  echo "    Autorisation du port SSH détecté : ${ACTIVE_SSH_PORT}/tcp"
  ufw allow "${ACTIVE_SSH_PORT}/tcp" >/dev/null || true
  ufw allow 80/tcp >/dev/null || true
  ufw allow 443/tcp >/dev/null || true
  ufw --force enable >/dev/null || true
fi

echo "==> 4/6 Préparation & validation de .env"
if [[ ! -f .env ]]; then
  cp .env.example .env
  chmod 600 .env
  echo "[ACTION REQUISE] Fichier .env créé depuis .env.example."
  echo "    Éditez ${SCRIPT_DIR}/.env (CI_DOMAIN, WOODPECKER_GITHUB_CLIENT, WOODPECKER_GITHUB_SECRET)"
  echo "    puis relancez : sudo bash install-vps.sh"
  exit 0
fi

chmod 600 .env
set -a
# shellcheck disable=SC1091
source .env
set +a

if [[ -z "${WOODPECKER_AGENT_SECRET:-}" ]]; then
  NEW_SECRET="$(openssl rand -hex 32)"
  if grep -q '^WOODPECKER_AGENT_SECRET=' .env; then
    sed -i "s|^WOODPECKER_AGENT_SECRET=.*|WOODPECKER_AGENT_SECRET=${NEW_SECRET}|" .env
  else
    echo "WOODPECKER_AGENT_SECRET=${NEW_SECRET}" >> .env
  fi
  export WOODPECKER_AGENT_SECRET="${NEW_SECRET}"
  echo "    Secret 256-bit WOODPECKER_AGENT_SECRET généré automatiquement."
fi

for var_name in CI_DOMAIN WOODPECKER_ADMIN WOODPECKER_GITHUB_CLIENT WOODPECKER_GITHUB_SECRET; do
  val="${!var_name:-}"
  if [[ -z "${val}" || "${val}" == REMPLACER_* || "${val}" == "ci.votre-domaine.com" ]]; then
    echo "[ERREUR] Variable ${var_name} non configurée dans ${SCRIPT_DIR}/.env" >&2
    exit 1
  fi
done

echo "==> 5/6 Démarrage de la stack Woodpecker CI v3 + Caddy HTTPS"
docker compose pull
docker compose up -d

echo "==> 6/6 Vérification de l'état des conteneurs"
sleep 4
docker compose ps
echo ""
echo "====================================================================="
echo "  SunuArchi CI/CD est prêt sur : https://${CI_DOMAIN}"
echo "  1. Connectez-vous avec votre compte GitHub (${WOODPECKER_ADMIN})"
echo "  2. Activez le dépôt nosleepman1/sunuarchi"
echo "  3. Poussez un commit ou ouvrez une PR : les 4 pipelines tournent !"
echo "====================================================================="

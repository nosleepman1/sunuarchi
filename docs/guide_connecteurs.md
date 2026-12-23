# Guide des Connecteurs & Clés API — SunuArchi

Toutes les clés se configurent uniquement dans votre fichier local `.env` à la racine du projet (**jamais commité sur GitHub**, protégé par `.gitignore`).
Tant qu'une clé externe est laissée vide, le connecteur correspondant fonctionne automatiquement en **mode Dry-Run** (export local dans `exports/`).

---

## 1. Fournisseurs LLM (au moins 1 cloud, ou Ollama en local)

### DeepSeek (`DEEPSEEK_API_KEY`)
1. Créer un compte sur `https://platform.deepseek.com`.
2. Aller dans **API Keys** → **Create new API key** → copier la clé `sk-...` dans `DEEPSEEK_API_KEY`.

### Groq (`GROQ_API_KEY`, `GROQ_API_KEY_BACKUP` — rapide + Vocal Whisper)
1. Créer un compte gratuit sur `https://console.groq.com/keys`.
2. Générer une clé `gsk_...` → renseigner `GROQ_API_KEY` (et une 2e clé d'un autre membre dans `GROQ_API_KEY_BACKUP` pour contourner la limite gratuite ~8 000 TPM).
3. Cette clé active automatiquement la transcription vocale **Whisper**.

### Google Gemini (`GEMINI_API_KEY`)
1. Aller sur `https://aistudio.google.com/apikey` → **Create API Key** → copier dans `GEMINI_API_KEY`.

### Ollama Local — Secours 100 % Hors-Ligne (`OLLAMA_BASE_URL`, `OLLAMA_MODEL`)
1. Installer Ollama depuis `https://ollama.com`.
2. Lancer une fois dans un terminal : `ollama pull qwen2.5:3b`.
3. Aucune clé requise : SunuArchi bascule dessus automatiquement si internet coupe.

---

## 2. Les 5 Connecteurs Métiers (Trello · ClickUp · GitHub · Slack · Gmail)

### Trello (`TRELLO_API_KEY`, `TRELLO_TOKEN`)
1. Se connecter sur Trello (`https://trello.com`).
2. Ouvrir `https://trello.com/power-ups/admin` → **Nouveau** (créer un Power-Up interne) → onglet **Clé API** → copier dans `TRELLO_API_KEY`.
3. Sur la même page, cliquer sur le lien **Générer un jeton (Token)** → autoriser → copier dans `TRELLO_TOKEN`.

### ClickUp (`CLICKUP_API_TOKEN`, `CLICKUP_LIST_ID`)
1. Se connecter sur ClickUp (`https://app.clickup.com`).
2. Cliquer sur votre avatar → **Settings** → **Apps** → section **API Token** → cliquer sur **Generate** → copier `pk_...` dans `CLICKUP_API_TOKEN`.
3. Ouvrir la Liste ClickUp cible → cliquer sur `...` → **Copy link** : l'identifiant numérique final (ex. `901234567890`) correspond à `CLICKUP_LIST_ID`.

### GitHub Issues (`GITHUB_TOKEN`, `GITHUB_REPO`)
1. Aller sur GitHub → **Settings** → **Developer settings** → **Personal access tokens** → **Fine-grained tokens**.
2. Sélectionner le dépôt cible (`nosleepman1/sunuarchi` ou votre dépôt de démo) et accorder **Issues: Read and write**.
3. Copier le jeton `github_pat_...` dans `GITHUB_TOKEN` et `owner/repo` dans `GITHUB_REPO`.

### Slack (`SLACK_WEBHOOK_URL`)
1. Ouvrir `https://api.slack.com/apps` → **Create New App** → *From scratch* → choisir votre workspace.
2. Menu **Incoming Webhooks** → activer → **Add New Webhook to Workspace** → choisir le canal (ex. `#projets-gl`).
3. Copier l'URL `https://hooks.slack.com/services/...` dans `SLACK_WEBHOOK_URL`.

### Gmail (`GMAIL_USER`, `GMAIL_APP_PASSWORD`)
1. Activer la **Validation en deux étapes (2FA)** sur le compte Google de démo.
2. Aller dans `https://myaccount.google.com/apppasswords` → créer un mot de passe d'application nommé `SunuArchi`.
3. Copier l'adresse dans `GMAIL_USER` et le mot de passe de 16 caractères (sans espaces) dans `GMAIL_APP_PASSWORD`.

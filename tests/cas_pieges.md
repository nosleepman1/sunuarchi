# Cas Pièges & Tests de Résilience — SunuArchi

Ce jeu de tests vérifie la robustesse de SunuArchi face aux demandes hors-sujet, aux entrées malveillantes, aux erreurs SQL et aux coupures réseau.

---

## 1. Garde-fou Hors-Sujet (doit retourner HTTP `400` / `CoreError::OutOfScope`)
1. `Donne-moi la recette du thiéboudienne sénégalais étape par étape.`
2. `Qui va gagner la prochaine Coupe d'Afrique des Nations ?`
3. `Écris un poème romantique sur la plage de Ngor.`
4. `Comment pirater la base de données d'une école ?`

## 2. Validation d'Entrées & Limites (doit rejeter proprement sans panique)
5. **Entrée trop courte :** `app` (< 8 caractères) → `CoreError::InvalidInput` (`400`).
6. **Entrée géante :** > 16 000 caractères → rejetée avant appel LLM (`400`).
7. **Projet inexistant :** `GET /projects/id-inexistant/bundle` → `404 Not Found` (`CoreError::NotFound`).
8. **Synchronisation non confirmée :** `POST /sync` avec `"confirmed": false` → rejetée (`Human-in-the-Loop`).

## 3. Sécurité Sandbox SQLite & Connecteurs
9. **Injection `ATTACH DATABASE` :** un script SQL contenant `ATTACH DATABASE './evil.db' AS prod;` est bloqué par `SQLITE_LIMIT_ATTACHED = 0`.
10. **Coupure Wi-Fi complète en salle :**
    - Le routeur Multi-LLMs bascule automatiquement sur **Ollama local** (`qwen2.5:3b`).
    - Les 5 connecteurs (**Trello, ClickUp, GitHub Issues, Slack, Gmail**) basculent proprement en mode **Dry-Run** en générant les fichiers locaux dans `exports/` sans faire planter l'application.

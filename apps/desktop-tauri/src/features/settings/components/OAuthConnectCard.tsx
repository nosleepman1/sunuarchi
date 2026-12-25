import { useState } from "react";
import {
  CheckCircle2,
  ExternalLink,
  GitBranch,
  Loader2,
  RefreshCw,
} from "lucide-react";

import {
  listGitHubRepos,
  pollGitHubDeviceFlow,
  saveApiSettings,
  startGitHubDeviceFlow,
  startTrelloLocalOAuth,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  GitHubDeviceFlowStart,
  GitHubRepoChoice,
} from "../../../shared/schemas/sunuarchi";

interface OAuthConnectCardProps {
  githubConfigured: boolean;
  trelloConfigured: boolean;
  githubClientId: string;
  trelloApiKey: string;
  onUpdated: () => void;
}

export function OAuthConnectCard({
  githubConfigured,
  trelloConfigured,
  githubClientId,
  trelloApiKey,
  onUpdated,
}: OAuthConnectCardProps) {
  const [ghFlow, setGhFlow] = useState<GitHubDeviceFlowStart | null>(null);
  const [ghRepos, setGhRepos] = useState<GitHubRepoChoice[]>([]);
  const [busy, setBusy] = useState<"gh" | "poll" | "repos" | "trello" | null>(
    null
  );
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function handleStartGitHub(): Promise<void> {
    setBusy("gh");
    setError(null);
    setNotice(null);
    try {
      const flow = await startGitHubDeviceFlow(githubClientId);
      setGhFlow(flow);
      window.open(flow.verification_uri, "_blank", "noopener,noreferrer");
      setNotice(
        `Saisissez le code ${flow.user_code} sur GitHub puis cliquez « Vérifier la connexion ».`
      );
    } catch (err) {
      setError(extractErrorMessage(err, "Démarrage OAuth GitHub impossible."));
    } finally {
      setBusy(null);
    }
  }

  async function handlePollGitHub(): Promise<void> {
    if (!ghFlow) return;
    setBusy("poll");
    setError(null);
    try {
      const res = await pollGitHubDeviceFlow(
        ghFlow.device_code,
        githubClientId
      );
      setNotice(res.detail);
      if (res.status === "authorized") {
        setGhFlow(null);
        onUpdated();
        await handleLoadRepos();
      } else if (res.status === "expired" || res.status === "error") {
        setGhFlow(null);
      }
    } catch (err) {
      setError(extractErrorMessage(err, "Vérification GitHub impossible."));
    } finally {
      setBusy(null);
    }
  }

  async function handleLoadRepos(): Promise<void> {
    setBusy("repos");
    setError(null);
    try {
      const list = await listGitHubRepos();
      setGhRepos(list);
    } catch (err) {
      setError(extractErrorMessage(err, "Lecture des dépôts impossible."));
    } finally {
      setBusy(null);
    }
  }

  async function handleSelectRepo(fullName: string): Promise<void> {
    if (!fullName) return;
    try {
      await saveApiSettings({ GITHUB_REPO: fullName }, []);
      setNotice(`Dépôt cible enregistré : ${fullName}`);
      onUpdated();
    } catch (err) {
      setError(extractErrorMessage(err, "Enregistrement du dépôt impossible."));
    }
  }

  async function handleStartTrello(): Promise<void> {
    setBusy("trello");
    setError(null);
    setNotice(null);
    try {
      const session = await startTrelloLocalOAuth(trelloApiKey);
      window.open(session.authorize_url, "_blank", "noopener,noreferrer");
      setNotice(
        `Autorisez SunuArchi dans le navigateur (callback local port ${session.callback_port}), puis cliquez Actualiser.`
      );
    } catch (err) {
      setError(extractErrorMessage(err, "Démarrage OAuth Trello impossible."));
    } finally {
      setBusy(null);
    }
  }

  return (
    <section className="space-y-2.5">
      <h3 className="text-[10px] font-bold tracking-wider text-[var(--ink-faint)] uppercase">
        Connexion 1-clic (OAuth local sans serveur cloud)
      </h3>

      <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
        {/* GitHub Device Flow */}
        <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 p-3">
          <div className="flex items-center justify-between gap-2">
            <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-[var(--ink)]">
              <GitBranch className="h-3.5 w-3.5" /> GitHub (Device Flow)
            </span>
            <span
              className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                githubConfigured
                  ? "bg-[var(--ok-soft)] text-[var(--ok)]"
                  : "bg-[var(--bg-panel)] text-[var(--ink-faint)]"
              }`}
            >
              {githubConfigured ? "Connecté" : "Non connecté"}
            </span>
          </div>

          {ghFlow ? (
            <div className="mt-2.5 space-y-2">
              <div className="flex items-center justify-between rounded-lg border border-[var(--border-strong)] bg-[var(--bg-panel)] px-3 py-1.5">
                <code className="text-sm font-bold tracking-widest text-[var(--ink)]">
                  {ghFlow.user_code}
                </code>
                <a
                  href={ghFlow.verification_uri}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 text-[11px] text-[var(--accent)] hover:underline"
                >
                  Ouvrir <ExternalLink className="h-3 w-3" />
                </a>
              </div>
              <button
                type="button"
                disabled={busy === "poll"}
                onClick={() => void handlePollGitHub()}
                className="inline-flex w-full items-center justify-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] active:scale-[0.97]"
              >
                {busy === "poll" && (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                )}
                Vérifier la connexion
              </button>
            </div>
          ) : (
            <div className="mt-2.5 flex flex-wrap gap-1.5">
              <button
                type="button"
                disabled={busy === "gh"}
                onClick={() => void handleStartGitHub()}
                className="inline-flex items-center gap-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-panel)] px-2.5 py-1.5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)] active:scale-[0.97]"
              >
                {busy === "gh" && (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                )}
                {githubConfigured ? "Reconnecter GitHub" : "Connecter GitHub"}
              </button>
              {githubConfigured && (
                <button
                  type="button"
                  disabled={busy === "repos"}
                  onClick={() => void handleLoadRepos()}
                  className="inline-flex items-center gap-1 rounded-lg border border-[var(--border)] px-2 py-1.5 text-[11px] text-[var(--ink-muted)] hover:text-[var(--ink)]"
                >
                  <RefreshCw
                    className={`h-3 w-3 ${busy === "repos" ? "animate-spin" : ""}`}
                  />
                  Mes dépôts
                </button>
              )}
            </div>
          )}

          {ghRepos.length > 0 && (
            <select
              aria-label="Choisir le dépôt GitHub cible"
              defaultValue=""
              onChange={(e) => void handleSelectRepo(e.target.value)}
              className="mt-2 w-full rounded-lg border border-[var(--border-strong)] bg-[var(--bg-panel)] px-2 py-1 text-xs text-[var(--ink)]"
            >
              <option value="">Sélectionner un dépôt cible…</option>
              {ghRepos.map((r) => (
                <option key={r.full_name} value={r.full_name}>
                  {r.full_name} {r.private ? "(privé)" : "(public)"}
                </option>
              ))}
            </select>
          )}
        </div>

        {/* Trello Loopback OAuth */}
        <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 p-3">
          <div className="flex items-center justify-between gap-2">
            <span className="text-xs font-semibold text-[var(--ink)]">
              Trello (OAuth local)
            </span>
            <span
              className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                trelloConfigured
                  ? "bg-[var(--ok-soft)] text-[var(--ok)]"
                  : "bg-[var(--bg-panel)] text-[var(--ink-faint)]"
              }`}
            >
              {trelloConfigured ? "Connecté" : "Non connecté"}
            </span>
          </div>
          <p className="mt-1 text-[11px] text-[var(--ink-faint)]">
            Autorise SunuArchi dans le navigateur et capture le jeton
            automatiquement sur 127.0.0.1.
          </p>
          <div className="mt-2.5 flex gap-1.5">
            <button
              type="button"
              disabled={busy === "trello"}
              onClick={() => void handleStartTrello()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-panel)] px-2.5 py-1.5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)] active:scale-[0.97]"
            >
              {busy === "trello" && (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              )}
              {trelloConfigured ? "Reconnecter Trello" : "Connecter Trello"}
            </button>
            <button
              type="button"
              onClick={onUpdated}
              className="rounded-lg border border-[var(--border)] px-2 py-1.5 text-[11px] text-[var(--ink-muted)] hover:text-[var(--ink)]"
            >
              Actualiser
            </button>
          </div>
        </div>
      </div>

      {notice && (
        <div className="flex items-center gap-1.5 rounded-lg border border-[var(--ok-border)] bg-[var(--ok-soft)] px-3 py-1.5 text-[11px] text-[var(--ok)]">
          <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
          <span>{notice}</span>
        </div>
      )}

      {error && (
        <div className="rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-1.5 text-[11px] text-[var(--err)]">
          {error}
        </div>
      )}
    </section>
  );
}

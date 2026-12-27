import { useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  ExternalLink,
  FolderDown,
  Loader2,
  Mail,
  Send,
  ShieldCheck,
} from "lucide-react";

import {
  exportPackToDisk,
  syncExternalConnectors,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  AnalysisBundle,
  ConnectorStatus,
  ExportSummary,
  SyncOutcome,
  SyncTarget,
} from "../../../shared/schemas/sunuarchi";

const TARGET_OPTIONS: readonly {
  id: SyncTarget;
  label: string;
  desc: string;
}[] = [
  {
    id: "trello",
    label: "Trello",
    desc: "Crée le Board, les colonnes par Sprint, labels Epics, Checklists et membres",
  },
  {
    id: "click_up",
    label: "ClickUp",
    desc: "Crée les tâches ClickUp avec Checklists, Story Points et assignation par email",
  },
  {
    id: "git_hub_issues",
    label: "GitHub Issues",
    desc: "Crée les Milestones (Sprints) et les tickets avec labels",
  },
  {
    id: "slack",
    label: "Slack",
    desc: "Publie un récapitulatif Block Kit avec budget et liens",
  },
  {
    id: "gmail",
    label: "Gmail",
    desc: "Envoie le dossier HTML + 4 pièces jointes (.sql, .svg, .puml, .mdj)",
  },
];

interface SyncPanelProps {
  bundle: AnalysisBundle | null;
  connectorsStatus: ConnectorStatus[];
  onOpenSettings?: () => void;
}

export function SyncPanel({
  bundle,
  connectorsStatus,
  onOpenSettings,
}: SyncPanelProps) {
  const [selected, setSelected] = useState<SyncTarget[]>([
    "trello",
    "click_up",
    "git_hub_issues",
    "slack",
    "gmail",
  ]);
  const [gmailRecipient, setGmailRecipient] = useState("");
  const [dispatchToAssignees, setDispatchToAssignees] = useState(true);
  const [isSyncing, setIsSyncing] = useState(false);
  const [outcomes, setOutcomes] = useState<SyncOutcome[]>([]);
  const [exportResult, setExportResult] = useState<ExportSummary | null>(null);
  const [error, setError] = useState<string | null>(null);

  function toggleTarget(target: SyncTarget): void {
    setSelected((prev) =>
      prev.includes(target)
        ? prev.filter((item) => item !== target)
        : [...prev, target]
    );
  }

  async function handleSync(): Promise<void> {
    if (!bundle || selected.length === 0) return;
    setIsSyncing(true);
    setError(null);
    try {
      const result = await syncExternalConnectors(
        bundle,
        selected,
        gmailRecipient || null,
        dispatchToAssignees
      );
      setOutcomes(result);
    } catch (err) {
      setError(extractErrorMessage(err, "Erreur de synchronisation"));
    } finally {
      setIsSyncing(false);
    }
  }

  async function handleExportDisk(): Promise<void> {
    if (!bundle) return;
    setError(null);
    try {
      const summary = await exportPackToDisk(bundle);
      setExportResult(summary);
    } catch (err) {
      setError(extractErrorMessage(err, "Erreur d'export local"));
    }
  }

  return (
    <div className="space-y-4">
      <section className="overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)]">
        <div className="flex flex-wrap items-start justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 p-4">
          <div>
            <div className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
              <ShieldCheck className="h-4 w-4 text-[var(--accent)]" />{" "}
              Validation Human-in-the-Loop
            </div>
            <p className="mt-1 text-xs text-[var(--ink-muted)]">
              Sélectionnez les outils externes à synchroniser. Sans clé API ou
              hors-ligne, chaque connecteur bascule automatiquement en export
              local (Dry-Run).
            </p>
          </div>

          <div className="flex items-center gap-1.5">
            {onOpenSettings && (
              <button
                type="button"
                onClick={onOpenSettings}
                className="inline-flex shrink-0 items-center gap-1.5 rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1.5 text-xs font-medium text-[var(--ink-muted)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
              >
                Configurer OAuth / Clés
              </button>
            )}
            <button
              type="button"
              disabled={!bundle}
              onClick={() => void handleExportDisk()}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-md border border-[var(--border-strong)] bg-[var(--bg-panel)] px-3 py-1.5 text-xs font-semibold text-[var(--ink)] transition-colors hover:border-[var(--accent-border)] hover:bg-[var(--accent-soft)] active:scale-[0.97] disabled:opacity-40"
            >
              <FolderDown className="h-3.5 w-3.5 text-[var(--accent)]" /> Exporter
              tout sur disque
            </button>
          </div>
        </div>

        <div className="p-4">
          <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
            {TARGET_OPTIONS.map((opt) => {
              const checked = selected.includes(opt.id);
              const status = connectorsStatus.find((c) => c.target === opt.id);
              const isLive = status?.configured ?? false;
              return (
                <label
                  key={opt.id}
                  className={`flex cursor-pointer items-start gap-2.5 rounded-lg border p-3 transition-colors ${
                    checked
                      ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
                      : "border-[var(--border)] bg-[var(--bg-subtle)]/40 hover:border-[var(--border-strong)]"
                  }`}
                >
                  <input
                    type="checkbox"
                    checked={checked}
                    onChange={() => toggleTarget(opt.id)}
                    className="mt-0.5 accent-[var(--accent)]"
                  />
                  <div className="flex-1">
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-xs font-semibold text-[var(--ink)]">
                        {opt.label}
                      </span>
                      <span
                        className={`rounded border px-1.5 py-0.5 font-mono text-[10px] uppercase ${
                          isLive
                            ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                            : "border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-faint)]"
                        }`}
                      >
                        {isLive ? "Live" : "Dry-Run"}
                      </span>
                    </div>
                    <div className="mt-0.5 text-[11px] text-[var(--ink-muted)]">
                      {opt.desc}
                    </div>
                  </div>
                </label>
              );
            })}
          </div>

          {selected.includes("gmail") && (
            <div className="mt-3 space-y-2">
              <div>
                <label className="mb-1 flex items-center gap-1.5 text-xs font-medium text-[var(--ink-muted)]">
                  <Mail className="h-3.5 w-3.5" /> Destinataire Gmail (optionnel —
                  par défaut GMAIL_USER)
                </label>
                <input
                  type="email"
                  value={gmailRecipient}
                  onChange={(e) => setGmailRecipient(e.target.value)}
                  placeholder="client@exemple.sn"
                  className="w-full max-w-md rounded-md border border-[var(--border-strong)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:border-[var(--accent)] focus:bg-[var(--bg-panel)] focus:outline-none"
                />
              </div>
              <label className="flex items-center gap-2 text-xs text-[var(--ink-muted)]">
                <input
                  type="checkbox"
                  checked={dispatchToAssignees}
                  onChange={(e) => setDispatchToAssignees(e.target.checked)}
                  className="accent-[var(--accent)]"
                />
                <span>
                  Envoyer aussi une feuille de route individuelle par email à
                  chaque membre assigné
                </span>
              </label>
            </div>
          )}

          <div className="mt-4 flex flex-wrap items-center justify-between gap-2">
            {!bundle ? (
              <span className="text-[11px] text-[var(--ink-faint)]">
                Lancez une analyse pour synchroniser les tickets vers vos outils.
              </span>
            ) : (
              <span />
            )}
            <button
              type="button"
              disabled={!bundle || isSyncing || selected.length === 0}
              onClick={() => void handleSync()}
              className="inline-flex items-center gap-2 rounded-lg bg-[var(--btn-solid-bg)] px-4 py-2 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
            >
              {isSyncing ? (
                <>
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />{" "}
                  Synchronisation en cours…
                </>
              ) : (
                <>
                  <Send className="h-3.5 w-3.5" /> Confirmer et synchroniser (
                  {selected.length})
                </>
              )}
            </button>
          </div>
        </div>
      </section>

      {error && (
        <div className="flex items-start gap-2 rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-2.5 text-xs text-[var(--err)]">
          <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {exportResult && (
        <div className="rounded-lg border border-[var(--ok-border)] bg-[var(--ok-soft)] p-3 text-xs text-[var(--ok)]">
          <div className="font-semibold">
            Pack complet exporté ({exportResult.files.length} fichiers)
          </div>
          <div className="mt-1 font-mono text-[11px] opacity-90">
            {exportResult.output_dir}
          </div>
        </div>
      )}

      {outcomes.length > 0 && (
        <div className="space-y-2">
          {outcomes.map((out) => (
            <div
              key={out.target}
              className="flex items-start justify-between gap-3 rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] p-3 text-xs"
            >
              <div className="flex items-start gap-2.5">
                <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-[var(--ok)]" />
                <div>
                  <div className="font-semibold text-[var(--ink)]">
                    {out.target}{" "}
                    <span className="ml-1.5 rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--ink-muted)] uppercase">
                      {out.mode}
                    </span>
                  </div>
                  <p className="mt-0.5 text-[var(--ink-muted)]">{out.detail}</p>
                  {out.exported_file && (
                    <p className="mt-1 font-mono text-[11px] text-[var(--ink-faint)]">
                      {out.exported_file}
                    </p>
                  )}
                </div>
              </div>
              {out.url && (
                <a
                  href={out.url}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex shrink-0 items-center gap-1 rounded-md border border-[var(--accent-border)] bg-[var(--accent-soft)] px-2.5 py-1 text-[11px] font-semibold text-[var(--accent)] hover:bg-[var(--accent)] hover:text-white"
                >
                  Ouvrir <ExternalLink className="h-3 w-3" />
                </a>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

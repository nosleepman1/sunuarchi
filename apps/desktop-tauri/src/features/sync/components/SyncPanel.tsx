import { useState } from "react";
import {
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
    desc: "Crée le Board, les colonnes par Sprint et les Cartes",
  },
  {
    id: "click_up",
    label: "ClickUp",
    desc: "Crée les tâches ClickUp avec priorités, tags de sprint et estimations",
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
  bundle: AnalysisBundle;
  connectorsStatus: ConnectorStatus[];
}

export function SyncPanel({ bundle, connectorsStatus }: SyncPanelProps) {
  const [selected, setSelected] = useState<SyncTarget[]>([
    "trello",
    "click_up",
    "git_hub_issues",
    "slack",
    "gmail",
  ]);
  const [gmailRecipient, setGmailRecipient] = useState("");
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
    if (selected.length === 0) return;
    setIsSyncing(true);
    setError(null);
    try {
      const result = await syncExternalConnectors(
        bundle,
        selected,
        gmailRecipient || null
      );
      setOutcomes(result);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Erreur de synchronisation");
    } finally {
      setIsSyncing(false);
    }
  }

  async function handleExportDisk(): Promise<void> {
    setError(null);
    try {
      const summary = await exportPackToDisk(bundle);
      setExportResult(summary);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Erreur d'export local");
    }
  }

  return (
    <div className="space-y-4">
      <div className="rounded-lg border border-[#E4E0D6] bg-white p-4">
        <div className="flex items-start justify-between gap-3 border-b border-[#F0EDE6] pb-3">
          <div>
            <div className="flex items-center gap-1.5 text-xs font-semibold text-[#111827]">
              <ShieldCheck className="h-4 w-4 text-[#A46F14]" /> Validation
              Human-in-the-Loop
            </div>
            <p className="mt-0.5 text-xs text-[#4B5563]">
              Sélectionnez les outils externes à synchroniser. Sans clé API ou
              hors-ligne, chaque connecteur bascule automatiquement en export
              local (Dry-Run).
            </p>
          </div>
          <button
            type="button"
            onClick={() => void handleExportDisk()}
            className="inline-flex shrink-0 items-center gap-1.5 rounded-md border border-[#111827] bg-white px-3 py-1.5 text-xs font-semibold text-[#111827] transition-transform hover:bg-[#F7F5F0] active:scale-[0.97]"
          >
            <FolderDown className="h-3.5 w-3.5" /> Exporter tout sur disque
          </button>
        </div>

        <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
          {TARGET_OPTIONS.map((opt) => {
            const checked = selected.includes(opt.id);
            const status = connectorsStatus.find((c) => c.target === opt.id);
            const isLive = status?.configured ?? false;
            return (
              <label
                key={opt.id}
                className={`flex cursor-pointer items-start gap-2.5 rounded-md border p-3 transition-colors ${
                  checked
                    ? "border-[#111827] bg-[#FAF9F6]"
                    : "border-[#E4E0D6] bg-white hover:border-[#BDB7AA]"
                }`}
              >
                <input
                  type="checkbox"
                  checked={checked}
                  onChange={() => toggleTarget(opt.id)}
                  className="mt-0.5 accent-[#111827]"
                />
                <div className="flex-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-semibold text-[#111827]">
                      {opt.label}
                    </span>
                    <span
                      className={`rounded px-1.5 py-0.5 font-mono text-[10px] uppercase ${
                        isLive
                          ? "border border-[#BBF7D0] bg-[#ECFDF3] text-[#166534]"
                          : "border border-[#E4E0D6] bg-[#F7F5F0] text-[#6B7280]"
                      }`}
                    >
                      {isLive ? "Live" : "Dry-Run"}
                    </span>
                  </div>
                  <div className="mt-0.5 text-[11px] text-[#4B5563]">
                    {opt.desc}
                  </div>
                </div>
              </label>
            );
          })}
        </div>

        {selected.includes("gmail") && (
          <div className="mt-3">
            <label className="mb-1 flex items-center gap-1.5 text-xs font-medium text-[#374151]">
              <Mail className="h-3.5 w-3.5" /> Destinataire Gmail (optionnel —
              par défaut GMAIL_USER)
            </label>
            <input
              type="email"
              value={gmailRecipient}
              onChange={(e) => setGmailRecipient(e.target.value)}
              placeholder="client@exemple.sn"
              className="w-full max-w-md rounded-md border border-[#D8D3C8] bg-[#FAF9F6] px-3 py-1.5 text-xs text-[#111827] focus:border-[#111827] focus:bg-white focus:outline-none"
            />
          </div>
        )}

        <div className="mt-4 flex justify-end">
          <button
            type="button"
            disabled={isSyncing || selected.length === 0}
            onClick={() => void handleSync()}
            className="inline-flex items-center gap-2 rounded-md bg-[#A46F14] px-4 py-2 text-xs font-semibold text-white transition-transform hover:bg-[#8A5B0E] active:scale-[0.97] disabled:opacity-50"
          >
            {isSyncing ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" /> Synchronisation
                en cours...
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

      {error && (
        <div className="rounded-md border border-[#FECACA] bg-[#FEF2F2] px-3 py-2 text-xs text-[#991B1B]">
          {error}
        </div>
      )}

      {exportResult && (
        <div className="rounded-md border border-[#BBF7D0] bg-[#ECFDF3] p-3 text-xs text-[#166534]">
          <div className="font-semibold">
            Pack complet exporté ({exportResult.files.length} fichiers)
          </div>
          <div className="mt-1 font-mono text-[11px]">
            {exportResult.output_dir}
          </div>
        </div>
      )}

      {outcomes.length > 0 && (
        <div className="space-y-2">
          {outcomes.map((out) => (
            <div
              key={out.target}
              className="flex items-start justify-between gap-3 rounded-md border border-[#E4E0D6] bg-white p-3 text-xs"
            >
              <div className="flex items-start gap-2">
                <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-[#166534]" />
                <div>
                  <div className="font-semibold text-[#111827]">
                    {out.target}{" "}
                    <span className="ml-1.5 rounded border border-[#E4E0D6] bg-[#F7F5F0] px-1.5 py-0.5 font-mono text-[10px] uppercase">
                      {out.mode}
                    </span>
                  </div>
                  <p className="mt-0.5 text-[#4B5563]">{out.detail}</p>
                  {out.exported_file && (
                    <p className="mt-1 font-mono text-[11px] text-[#374151]">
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
                  className="inline-flex shrink-0 items-center gap-1 rounded border border-[#111827] px-2 py-1 text-[11px] font-semibold text-[#111827] hover:bg-[#F7F5F0]"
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

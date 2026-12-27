import { useEffect, useState } from "react";
import {
  AlertCircle,
  Check,
  CheckCircle2,
  Code2,
  Copy,
  Download,
  FileCode2,
  FolderDown,
  FolderOpen,
  FolderSync,
  Loader2,
  Terminal,
} from "lucide-react";

import {
  exportReadyToCodePack,
  fetchReadyToCodePack,
  materializeProjectWorkspace,
  openPathInExplorer,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  AnalysisBundle,
  ExportSummary,
  MaterializeWorkspaceResult,
  ReadyToCodePack,
} from "../../../shared/schemas/sunuarchi";

interface ReadyToCodeViewProps {
  bundle: AnalysisBundle;
  workspaceDir?: string | null;
  onRequestSelectWorkspace?: () => void;
}

export function ReadyToCodeView({
  bundle,
  workspaceDir = null,
  onRequestSelectWorkspace,
}: ReadyToCodeViewProps) {
  const [pack, setPack] = useState<ReadyToCodePack | null>(null);
  const [selectedPath, setSelectedPath] = useState<string>("AGENTS.md");
  const [isLoading, setIsLoading] = useState(true);
  const [isExporting, setIsExporting] = useState(false);
  const [isMaterializing, setIsMaterializing] = useState(false);
  const [exportSummary, setExportSummary] = useState<ExportSummary | null>(
    null
  );
  const [materializeResult, setMaterializeResult] =
    useState<MaterializeWorkspaceResult | null>(null);
  const [copied, setCopied] = useState(false);
  const [copiedPrompt, setCopiedPrompt] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setIsLoading(true);
    setError(null);
    setExportSummary(null);
    void fetchReadyToCodePack(bundle)
      .then((res) => {
        if (!active) return;
        setPack(res);
        if (res.files.length > 0) {
          setSelectedPath(res.files[0].path);
        }
      })
      .catch((err) => {
        if (!active) return;
        setError(
          extractErrorMessage(
            err,
            "Impossible de générer le pack Ready-to-Code."
          )
        );
      })
      .finally(() => {
        if (active) setIsLoading(false);
      });
    return () => {
      active = false;
    };
  }, [bundle]);

  const currentFile =
    pack?.files.find((f) => f.path === selectedPath) ?? pack?.files[0] ?? null;

  const kickoffPrompt = `Lis AGENTS.md, prisma/schema.prisma, openapi.yaml et BACKLOG.md dans ce dossier, puis implémente le Sprint 1 ticket par ticket en TDD (tests unitaires + validation stricte).`;

  async function handleExportDisk(): Promise<void> {
    setIsExporting(true);
    setError(null);
    try {
      const summary = await exportReadyToCodePack(bundle);
      setExportSummary(summary);
    } catch (err) {
      setError(
        extractErrorMessage(
          err,
          "Impossible d'exporter le dossier Ready-to-Code sur disque."
        )
      );
    } finally {
      setIsExporting(false);
    }
  }

  async function handleMaterializeWorkspace(): Promise<void> {
    if (!workspaceDir) {
      onRequestSelectWorkspace?.();
      return;
    }
    setIsMaterializing(true);
    setError(null);
    try {
      const res = await materializeProjectWorkspace(
        bundle.project_id,
        workspaceDir
      );
      setMaterializeResult(res);
    } catch (err) {
      setError(
        extractErrorMessage(
          err,
          "Impossible d'initialiser le dossier de travail du projet."
        )
      );
    } finally {
      setIsMaterializing(false);
    }
  }

  async function handleCopyCurrent(): Promise<void> {
    if (!currentFile) return;
    await navigator.clipboard.writeText(currentFile.content);
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  }

  async function handleCopyKickoffPrompt(): Promise<void> {
    await navigator.clipboard.writeText(kickoffPrompt);
    setCopiedPrompt(true);
    setTimeout(() => setCopiedPrompt(false), 1600);
  }

  function handleDownloadCurrent(): void {
    if (!currentFile) return;
    const blob = new Blob([currentFile.content], {
      type: "text/plain;charset=utf-8",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = currentFile.path.replace(/\//g, "_");
    a.click();
    URL.revokeObjectURL(url);
  }

  if (isLoading) {
    return (
      <div className="flex items-center justify-center gap-2 rounded-xl border border-[var(--border)] bg-[var(--bg-panel)] py-16 text-xs text-[var(--ink-muted)]">
        <Loader2 className="h-4 w-4 animate-spin text-[var(--accent)]" />
        <span>Génération déterministe du pack Ready-to-Code…</span>
      </div>
    );
  }

  return (
    <div className="space-y-4">
      {/* Header Banner */}
      <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-3.5">
          <div>
            <div className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
              <Code2 className="h-4 w-4 text-[var(--accent)]" />
              Ready-to-Code Pack · Pont vers Antigravity, Claude Code &amp; Codex
            </div>
            <p className="mt-0.5 text-xs text-[var(--ink-muted)]">
              7 fichiers générés de façon 100 % déterministe (0 token LLM) depuis
              votre architecture validée : `AGENTS.md`, `CLAUDE.md`, Prisma,
              OpenAPI 3.1, Backlog et SQL.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              disabled={isMaterializing}
              onClick={() => void handleMaterializeWorkspace()}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-3.5 py-2 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
            >
              {isMaterializing ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <FolderSync className="h-3.5 w-3.5" />
              )}
              <span>
                {workspaceDir
                  ? "Initialiser dossier projet (.agent + CLAUDE.md)"
                  : "Lier un dossier PC & initialiser"}
              </span>
            </button>
            <button
              type="button"
              disabled={isExporting}
              onClick={() => void handleExportDisk()}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-panel)] px-3 py-2 text-xs font-medium text-[var(--ink)] transition-colors hover:bg-[var(--bg-hover)] disabled:opacity-40"
            >
              {isExporting ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <FolderDown className="h-3.5 w-3.5" />
              )}
              <span>Exports locaux</span>
            </button>
          </div>
        </div>
        {materializeResult && (
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border)] bg-[var(--ok-soft)] px-4 py-2 text-xs text-[var(--ok)]">
            <span className="inline-flex min-w-0 items-center gap-1.5 font-mono text-[11px]">
              <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
              <span className="truncate">
                {materializeResult.files_written.length} fichiers créés dans{" "}
                {materializeResult.workspace_dir}
              </span>
            </span>
            <button
              type="button"
              onClick={() =>
                void openPathInExplorer(materializeResult.workspace_dir)
              }
              className="inline-flex items-center gap-1 rounded-md border border-[var(--ok)]/40 bg-[var(--bg-panel)] px-2.5 py-1 text-[11px] font-semibold text-[var(--ink)]"
            >
              <FolderOpen className="h-3 w-3" />
              Ouvrir dossier
            </button>
          </div>
        )}

        {/* Kickoff Prompt Strip */}
        <div className="flex flex-wrap items-center justify-between gap-2 px-4 py-2.5 text-xs">
          <div className="flex min-w-0 items-center gap-2 text-[var(--ink-muted)]">
            <Terminal className="h-3.5 w-3.5 shrink-0 text-[var(--accent)]" />
            <span className="truncate font-mono text-[11px]">
              {kickoffPrompt}
            </span>
          </div>
          <button
            type="button"
            onClick={() => void handleCopyKickoffPrompt()}
            className="inline-flex shrink-0 items-center gap-1 rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1 text-[11px] font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)]"
          >
            {copiedPrompt ? (
              <>
                <Check className="h-3 w-3 text-[var(--ok)]" /> Prompt copié
              </>
            ) : (
              <>
                <Copy className="h-3 w-3" /> Copier le prompt d&apos;amorçage
              </>
            )}
          </button>
        </div>
      </section>

      {error && (
        <div className="flex items-start gap-2 rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-2.5 text-xs text-[var(--err)]">
          <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {exportSummary && (
        <div className="flex items-start gap-2.5 rounded-xl border border-[var(--ok-border)] bg-[var(--ok-soft)] px-4 py-3 text-xs text-[var(--ok)]">
          <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0" />
          <div className="min-w-0">
            <div className="font-semibold">
              Pack Ready-to-Code écrit sur disque ({exportSummary.files.length}{" "}
              fichiers)
            </div>
            <div className="mt-0.5 break-all font-mono text-[11px] opacity-90">
              {exportSummary.output_dir}
            </div>
          </div>
        </div>
      )}

      {/* Split Explorer + Code Preview */}
      {pack && currentFile && (
        <section className="grid grid-cols-1 overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)] lg:grid-cols-12">
          {/* File Tree */}
          <aside className="border-b border-[var(--border)] bg-[var(--bg-subtle)]/40 p-2 lg:col-span-4 lg:border-r lg:border-b-0 xl:col-span-3">
            <div className="px-2 py-1.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--ink-faint)]">
              {pack.project_slug}/ready-to-code/
            </div>
            <div className="space-y-0.5">
              {pack.files.map((file) => {
                const active = file.path === currentFile.path;
                return (
                  <button
                    key={file.path}
                    type="button"
                    onClick={() => setSelectedPath(file.path)}
                    className={`flex w-full items-start gap-2 rounded-lg px-2.5 py-2 text-left transition-colors ${
                      active
                        ? "bg-[var(--accent-soft)] text-[var(--ink)]"
                        : "text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
                    }`}
                  >
                    <FileCode2
                      className={`mt-0.5 h-3.5 w-3.5 shrink-0 ${
                        active ? "text-[var(--accent)]" : "text-[var(--ink-faint)]"
                      }`}
                    />
                    <div className="min-w-0">
                      <div className="truncate font-mono text-[11.5px] font-semibold">
                        {file.path}
                      </div>
                      <div className="mt-0.5 line-clamp-1 text-[10px] text-[var(--ink-faint)]">
                        {file.description}
                      </div>
                    </div>
                  </button>
                );
              })}
            </div>
          </aside>

          {/* File Content Viewer */}
          <div className="flex min-w-0 flex-col lg:col-span-8 xl:col-span-9">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border)] bg-[var(--bg-subtle)]/30 px-3.5 py-2">
              <div className="min-w-0">
                <code className="font-mono text-xs font-semibold text-[var(--ink)]">
                  {currentFile.path}
                </code>
                <p className="truncate text-[11px] text-[var(--ink-faint)]">
                  {currentFile.description}
                </p>
              </div>
              <div className="flex items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => void handleCopyCurrent()}
                  className="inline-flex h-7 items-center gap-1 rounded-md border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 text-[11px] font-medium text-[var(--ink-muted)] hover:text-[var(--ink)]"
                >
                  {copied ? (
                    <>
                      <Check className="h-3 w-3 text-[var(--ok)]" /> Copié
                    </>
                  ) : (
                    <>
                      <Copy className="h-3 w-3" /> Copier
                    </>
                  )}
                </button>
                <button
                  type="button"
                  onClick={handleDownloadCurrent}
                  className="inline-flex h-7 items-center gap-1 rounded-md border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 text-[11px] font-medium text-[var(--ink-muted)] hover:text-[var(--ink)]"
                >
                  <Download className="h-3 w-3" /> Télécharger
                </button>
              </div>
            </div>

            <pre className="max-h-[540px] overflow-auto p-4 font-mono text-[11.5px] leading-relaxed text-[var(--ink)]">
              {currentFile.content}
            </pre>
          </div>
        </section>
      )}
    </div>
  );
}

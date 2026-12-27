import { useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Download,
  FileText,
  FolderOpen,
  Loader2,
  SlidersHorizontal,
} from "lucide-react";

import {
  generateNativePdf,
  openPathInExplorer,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  AnalysisBundle,
  NativePdfResult,
} from "../../../shared/schemas/sunuarchi";
import { buildPrintableDossierHtml } from "../../diagrams/domain/dossierHtml";
import {
  buildCommercialQuoteHtml,
  createDefaultQuoteConfig,
} from "../domain/quotePdfHtml";
import { QuoteBuilderModal } from "./QuoteBuilderModal";

export type PdfDocKind = "quote" | "dossier";

interface PdfPreviewPaneProps {
  bundle: AnalysisBundle | null;
  workspaceDir: string | null;
  customPreviewHtml?: string | null;
  customPreviewTitle?: string | null;
  onClearCustomPreview?: () => void;
}

export function PdfPreviewPane({
  bundle,
  workspaceDir,
  customPreviewHtml,
  customPreviewTitle,
  onClearCustomPreview,
}: PdfPreviewPaneProps) {
  const [docKind, setDocKind] = useState<PdfDocKind>("quote");
  const [quoteModalOpen, setQuoteModalOpen] = useState(false);
  const [isExporting, setIsExporting] = useState(false);
  const [pdfResult, setPdfResult] = useState<NativePdfResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  if (!bundle) {
    return (
      <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-[var(--border)] px-6 py-16 text-center">
        <FileText className="mb-3 h-7 w-7 text-[var(--ink-faint)]" />
        <div className="text-xs font-semibold text-[var(--ink)]">
          Aperçu PDF &amp; Devis en direct
        </div>
        <p className="mt-1 max-w-xs text-[11.5px] leading-relaxed text-[var(--ink-muted)]">
          Lancez une analyse ou sélectionnez un projet pour prévisualiser et
          générer votre devis commercial ou dossier technique au format PDF
          natif.
        </p>
      </div>
    );
  }

  const activeHtml =
    customPreviewHtml ??
    (docKind === "quote"
      ? buildCommercialQuoteHtml(bundle, createDefaultQuoteConfig(bundle))
      : buildPrintableDossierHtml(bundle));

  const activeFilename =
    customPreviewTitle ??
    (docKind === "quote"
      ? `${bundle.model.name}_Devis_Commercial`
      : `${bundle.model.name}_Dossier_Architecture`);

  async function handleExportRealPdf(): Promise<void> {
    setIsExporting(true);
    setError(null);
    setPdfResult(null);
    try {
      const res = await generateNativePdf(
        activeHtml,
        activeFilename,
        workspaceDir,
        true
      );
      setPdfResult(res);
    } catch (err) {
      setError(
        extractErrorMessage(
          err,
          "Impossible de compiler le PDF natif sur cette machine."
        )
      );
    } finally {
      setIsExporting(false);
    }
  }

  return (
    <div className="flex h-full flex-col gap-3">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/60 px-3 py-2">
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => {
              onClearCustomPreview?.();
              setDocKind("quote");
              setPdfResult(null);
            }}
            className={`rounded-full px-3 py-1 text-xs font-medium transition-colors ${
              !customPreviewHtml && docKind === "quote"
                ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                : "text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
            }`}
          >
            Devis Commercial
          </button>
          <button
            type="button"
            onClick={() => {
              onClearCustomPreview?.();
              setDocKind("dossier");
              setPdfResult(null);
            }}
            className={`rounded-full px-3 py-1 text-xs font-medium transition-colors ${
              !customPreviewHtml && docKind === "dossier"
                ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                : "text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
            }`}
          >
            Dossier Technique
          </button>
          {customPreviewHtml && (
            <span className="rounded-full bg-[var(--accent-soft)] px-2.5 py-0.5 font-mono text-[10.5px] font-semibold text-[var(--accent)]">
              Devis personnalisé
            </span>
          )}
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => setQuoteModalOpen(true)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-panel)] px-2.5 py-1.5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)]"
          >
            <SlidersHorizontal className="h-3.5 w-3.5" />
            <span>Personnaliser</span>
          </button>
          <button
            type="button"
            disabled={isExporting}
            onClick={() => void handleExportRealPdf()}
            className="inline-flex items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-3 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
          >
            {isExporting ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <Download className="h-3.5 w-3.5" />
            )}
            <span>Générer vrai PDF (.pdf)</span>
          </button>
        </div>
      </div>

      {error && (
        <div className="flex items-start gap-2 rounded-xl border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-2 text-xs text-[var(--err)]">
          <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {pdfResult && (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-[var(--ok)]/30 bg-[var(--ok-soft)] px-3 py-2 text-xs text-[var(--ok)]">
          <span className="inline-flex min-w-0 items-center gap-2">
            <CheckCircle2 className="h-4 w-4 shrink-0" />
            <span className="truncate font-mono text-[11px]">
              PDF généré ({Math.round(pdfResult.size_bytes / 1024)} Ko ·{" "}
              {pdfResult.engine}) — {pdfResult.pdf_path}
            </span>
          </span>
          <button
            type="button"
            onClick={() => void openPathInExplorer(pdfResult.pdf_path)}
            className="inline-flex shrink-0 items-center gap-1 rounded-md border border-[var(--ok)]/40 bg-[var(--bg-panel)] px-2.5 py-1 text-[11px] font-semibold text-[var(--ink)] hover:bg-[var(--bg-hover)]"
          >
            <FolderOpen className="h-3 w-3" />
            Ouvrir
          </button>
        </div>
      )}

      {/* Live Sandboxed PDF Document Preview */}
      <div className="min-h-[560px] flex-1 overflow-hidden rounded-xl border border-[var(--border-strong)] bg-white shadow-sm">
        <iframe
          title={activeFilename}
          srcDoc={activeHtml}
          sandbox="allow-same-origin"
          className="h-full min-h-[560px] w-full border-0 bg-white"
        />
      </div>

      <QuoteBuilderModal
        open={quoteModalOpen}
        bundle={bundle}
        workspaceDir={workspaceDir}
        onClose={() => setQuoteModalOpen(false)}
      />
    </div>
  );
}

import { useEffect, useState } from "react";
import {
  Check,
  CheckCircle2,
  Copy,
  Download,
  FileText,
  RotateCcw,
  ZoomIn,
  ZoomOut,
} from "lucide-react";

import { generateNativePdf } from "../../../shared/api/bridge";
import type { AnalysisBundle } from "../../../shared/schemas/sunuarchi";
import { buildPrintableDossierHtml } from "../domain/dossierHtml";
import { MermaidCanvas } from "./MermaidCanvas";

export type DiagramTab =
  | "mcd_svg"
  | "uml_class"
  | "mld_er"
  | "uml_sequence"
  | "uml_activity"
  | "sql"
  | "plantuml"
  | "staruml";

const DIAGRAM_TABS: readonly {
  id: DiagramTab;
  label: string;
  ext: string;
  mime: string;
  visual: boolean;
}[] = [
  {
    id: "mcd_svg",
    label: "MCD Merise",
    ext: "svg",
    mime: "image/svg+xml",
    visual: true,
  },
  {
    id: "uml_class",
    label: "UML Classes",
    ext: "mmd",
    mime: "text/plain",
    visual: true,
  },
  {
    id: "mld_er",
    label: "MLD (ER)",
    ext: "mmd",
    mime: "text/plain",
    visual: true,
  },
  {
    id: "uml_sequence",
    label: "Séquence",
    ext: "mmd",
    mime: "text/plain",
    visual: true,
  },
  {
    id: "uml_activity",
    label: "Activité",
    ext: "mmd",
    mime: "text/plain",
    visual: true,
  },
  {
    id: "sql",
    label: "SQL",
    ext: "sql",
    mime: "text/plain",
    visual: false,
  },
  {
    id: "plantuml",
    label: "PlantUML",
    ext: "puml",
    mime: "text/plain",
    visual: false,
  },
  {
    id: "staruml",
    label: "StarUML",
    ext: "mdj",
    mime: "application/json",
    visual: false,
  },
];

interface DiagramsViewProps {
  bundle: AnalysisBundle;
  requestedTab?: DiagramTab;
  workspaceDir?: string | null;
  onPreviewPdf?: (html: string, title: string) => void;
}

export function DiagramsView({
  bundle,
  requestedTab,
  workspaceDir = null,
  onPreviewPdf,
}: DiagramsViewProps) {
  const [active, setActive] = useState<DiagramTab>(requestedTab ?? "mcd_svg");
  const [copied, setCopied] = useState(false);
  const [zoom, setZoom] = useState(100);

  useEffect(() => {
    if (requestedTab) {
      setActive(requestedTab);
      setZoom(100);
    }
  }, [requestedTab]);

  const currentContent = getTabContent(bundle, active);
  const currentMeta =
    DIAGRAM_TABS.find((t) => t.id === active) ?? DIAGRAM_TABS[0];

  async function handleCopy(): Promise<void> {
    await navigator.clipboard.writeText(currentContent);
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  }

  function handleDownload(): void {
    const blob = new Blob([currentContent], { type: currentMeta.mime });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${bundle.model.name.toLowerCase().replace(/\s+/g, "_")}_${active}.${currentMeta.ext}`;
    a.click();
    URL.revokeObjectURL(url);
  }

  return (
    <div className="space-y-3">
      {/* Quiet Monochrome Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border)] pb-2.5">
        <div className="flex flex-wrap gap-0.5">
          {DIAGRAM_TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => {
                setActive(tab.id);
                setZoom(100);
              }}
              className={`rounded-full px-3 py-1 text-xs font-medium transition-colors ${
                active === tab.id
                  ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                  : "text-[var(--ink-muted)] hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1">
          {currentMeta.visual && (
            <div className="flex items-center rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] p-0.5">
              <button
                type="button"
                aria-label="Dézoomer"
                onClick={() => setZoom((z) => Math.max(50, z - 15))}
                className="rounded p-1 text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
              >
                <ZoomOut className="h-3.5 w-3.5" />
              </button>
              <span className="min-w-[40px] text-center font-mono text-[10px] text-[var(--ink-muted)] tabular-nums">
                {zoom}%
              </span>
              <button
                type="button"
                aria-label="Zoomer"
                onClick={() => setZoom((z) => Math.min(200, z + 15))}
                className="rounded p-1 text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
              >
                <ZoomIn className="h-3.5 w-3.5" />
              </button>
              {zoom !== 100 && (
                <button
                  type="button"
                  aria-label="Réinitialiser le zoom"
                  onClick={() => setZoom(100)}
                  className="rounded p-1 text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
                >
                  <RotateCcw className="h-3 w-3" />
                </button>
              )}
            </div>
          )}

          <button
            type="button"
            onClick={() => void handleCopy()}
            className="inline-flex h-7 items-center gap-1 rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 text-xs font-medium text-[var(--ink-muted)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
          >
            {copied ? (
              <>
                <Check className="h-3.5 w-3.5 text-[var(--ok)]" /> Copié
              </>
            ) : (
              <>
                <Copy className="h-3.5 w-3.5" /> Copier
              </>
            )}
          </button>

          <button
            type="button"
            onClick={handleDownload}
            className="inline-flex h-7 items-center gap-1 rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 font-mono text-[11px] text-[var(--ink-muted)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
          >
            <Download className="h-3.5 w-3.5" /> .{currentMeta.ext}
          </button>

          <button
            type="button"
            onClick={() => {
              const html = buildPrintableDossierHtml(bundle);
              const title = `${bundle.model.name}_Dossier_Architecture`;
              if (onPreviewPdf) {
                onPreviewPdf(html, title);
              } else {
                void generateNativePdf(html, title, workspaceDir, true);
              }
            }}
            title="Prévisualiser et compiler le dossier d'architecture en vrai PDF"
            className="inline-flex h-7 items-center gap-1.5 rounded-full bg-[var(--btn-solid-bg)] px-3 text-xs font-medium text-[var(--btn-solid-fg)] transition-[transform,background-color] duration-150 hover:bg-[var(--btn-solid-hover)] active:scale-[0.97]"
          >
            <FileText className="h-3.5 w-3.5" /> Dossier PDF
          </button>
        </div>
      </div>

      {/* High-contrast Diagram Canvas */}
      {active === "mcd_svg" && (
        <div className="min-h-[440px] overflow-auto rounded-xl border border-[var(--border)] bg-white p-5">
          <div
            className="inline-block min-w-full origin-top-left transition-transform duration-150"
            style={{ transform: `scale(${zoom / 100})` }}
            dangerouslySetInnerHTML={{
              __html: bundle.artifacts.merise_mcd_svg,
            }}
          />
        </div>
      )}

      {(active === "uml_class" ||
        active === "mld_er" ||
        active === "uml_sequence" ||
        active === "uml_activity") && (
        <MermaidCanvas definition={currentContent} zoomPercent={zoom} />
      )}

      {/* Code Viewer */}
      {(active === "sql" || active === "plantuml" || active === "staruml") && (
        <div className="space-y-2.5">
          {active === "sql" && (
            <div
              className={`flex flex-wrap items-center justify-between gap-2 rounded-lg border px-3 py-2 text-xs ${
                bundle.sql_report.valid
                  ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                  : "border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
              }`}
            >
              <span className="inline-flex items-center gap-1.5 font-medium">
                <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
                {bundle.sql_report.valid
                  ? `Validé en sandbox SQLite (${bundle.sql_report.tables_created.length} tables · ${bundle.sql_report.rows_inserted} lignes · essai ${bundle.sql_report.attempts})`
                  : `Erreurs SQLite : ${bundle.sql_report.errors.join(" ; ")}`}
              </span>
              <code className="text-[11px] opacity-85">
                PRAGMA foreign_keys = ON
              </code>
            </div>
          )}
          <div className="overflow-hidden rounded-2xl border border-[var(--border)] bg-[var(--bg-code)]">
            <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-2 font-mono text-[10.5px] text-[var(--ink-faint)]">
              <span>
                {bundle.model.name.toLowerCase().replace(/\s+/g, "_")}.
                {currentMeta.ext}
              </span>
              <span className="tabular-nums">
                {currentContent.split("\n").length} lignes
              </span>
            </div>
            <pre className="max-h-[480px] overflow-auto p-4 text-xs leading-relaxed text-[var(--ink)]">
              {currentContent}
            </pre>
          </div>
        </div>
      )}
    </div>
  );
}

function getTabContent(bundle: AnalysisBundle, tab: DiagramTab): string {
  switch (tab) {
    case "mcd_svg":
      return bundle.artifacts.merise_mcd_svg;
    case "uml_class":
      return bundle.artifacts.mermaid_class;
    case "mld_er":
      return bundle.artifacts.mermaid_er;
    case "uml_sequence":
      return bundle.artifacts.mermaid_sequence;
    case "uml_activity":
      return bundle.artifacts.mermaid_activity;
    case "sql":
      return `${bundle.artifacts.sql_ddl}\n${bundle.artifacts.sql_seed}`;
    case "plantuml":
      return bundle.artifacts.plantuml;
    case "staruml":
      return bundle.artifacts.staruml_mdj;
  }
}

import { useState } from "react";
import { Check, Copy, Download } from "lucide-react";

import type { AnalysisBundle } from "../../../shared/schemas/sunuarchi";
import { MermaidCanvas } from "./MermaidCanvas";

type DiagramTab =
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
}[] = [
  { id: "mcd_svg", label: "MCD Merise (SVG)", ext: "svg", mime: "image/svg+xml" },
  { id: "uml_class", label: "UML Classes", ext: "mmd", mime: "text/plain" },
  { id: "mld_er", label: "MLD (ER)", ext: "mmd", mime: "text/plain" },
  { id: "uml_sequence", label: "Séquence", ext: "mmd", mime: "text/plain" },
  { id: "uml_activity", label: "Activité", ext: "mmd", mime: "text/plain" },
  { id: "sql", label: "SQL Validé", ext: "sql", mime: "text/plain" },
  { id: "plantuml", label: "PlantUML (.puml)", ext: "puml", mime: "text/plain" },
  { id: "staruml", label: "StarUML (.mdj)", ext: "mdj", mime: "application/json" },
];

interface DiagramsViewProps {
  bundle: AnalysisBundle;
}

export function DiagramsView({ bundle }: DiagramsViewProps) {
  const [active, setActive] = useState<DiagramTab>("mcd_svg");
  const [copied, setCopied] = useState(false);

  const currentContent = getTabContent(bundle, active);
  const currentMeta = DIAGRAM_TABS.find((t) => t.id === active) ?? DIAGRAM_TABS[0];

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
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap gap-1">
          {DIAGRAM_TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => setActive(tab.id)}
              className={`rounded-md border px-2.5 py-1 text-xs font-medium transition-colors ${
                active === tab.id
                  ? "border-[#111827] bg-[#111827] text-white"
                  : "border-[#E4E0D6] bg-white text-[#374151] hover:border-[#111827]"
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => void handleCopy()}
            className="inline-flex items-center gap-1 rounded border border-[#D8D3C8] bg-white px-2.5 py-1 text-xs font-medium text-[#111827] hover:border-[#111827]"
          >
            {copied ? (
              <>
                <Check className="h-3.5 w-3.5 text-[#166534]" /> Copié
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
            className="inline-flex items-center gap-1 rounded border border-[#D8D3C8] bg-white px-2.5 py-1 text-xs font-medium text-[#111827] hover:border-[#111827]"
          >
            <Download className="h-3.5 w-3.5" /> .{currentMeta.ext}
          </button>
        </div>
      </div>

      {active === "mcd_svg" && (
        <div
          className="flex min-h-80 items-center justify-center overflow-auto rounded border border-[#E4E0D6] bg-white p-3"
          dangerouslySetInnerHTML={{ __html: bundle.artifacts.merise_mcd_svg }}
        />
      )}

      {(active === "uml_class" ||
        active === "mld_er" ||
        active === "uml_sequence" ||
        active === "uml_activity") && (
        <MermaidCanvas definition={currentContent} />
      )}

      {(active === "sql" || active === "plantuml" || active === "staruml") && (
        <div className="space-y-2">
          {active === "sql" && (
            <div
              className={`flex items-center justify-between rounded border px-3 py-2 text-xs ${
                bundle.sql_report.valid
                  ? "border-[#BBF7D0] bg-[#ECFDF3] text-[#166534]"
                  : "border-[#FECACA] bg-[#FEF2F2] text-[#991B1B]"
              }`}
            >
              <span className="font-semibold">
                {bundle.sql_report.valid
                  ? `Validé en sandbox SQLite (${bundle.sql_report.tables_created.length} tables, ${bundle.sql_report.rows_inserted} lignes fictives testées, essai ${bundle.sql_report.attempts})`
                  : `Erreurs SQLite : ${bundle.sql_report.errors.join(" ; ")}`}
              </span>
              <span className="font-mono text-[11px]">
                PRAGMA foreign_keys = ON
              </span>
            </div>
          )}
          <pre className="max-h-112 overflow-auto rounded border border-[#E4E0D6] bg-[#FAF9F6] p-3 text-xs leading-relaxed text-[#111827]">
            {currentContent}
          </pre>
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

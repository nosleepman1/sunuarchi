import { useEffect, useId, useState } from "react";
import mermaid from "mermaid";

import { extractErrorMessage } from "../../../shared/utils/errors";

mermaid.initialize({
  startOnLoad: false,
  theme: "neutral",
  securityLevel: "strict",
  fontFamily: "Inter, Segoe UI, sans-serif",
});

interface MermaidCanvasProps {
  definition: string;
  zoomPercent?: number;
}

export function MermaidCanvas({
  definition,
  zoomPercent = 100,
}: MermaidCanvasProps) {
  const uniqueId = useId().replace(/:/g, "_");
  const [svg, setSvg] = useState<string>("");
  const [renderError, setRenderError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    async function renderGraph(): Promise<void> {
      try {
        const result = await mermaid.render(`mmd_${uniqueId}`, definition);
        if (!cancelled) {
          setSvg(result.svg);
          setRenderError(null);
        }
      } catch (err) {
        if (!cancelled) {
          setRenderError(
            extractErrorMessage(err, "Rendu Mermaid impossible")
          );
        }
      }
    }
    void renderGraph();
    return () => {
      cancelled = true;
    };
  }, [definition, uniqueId]);

  if (renderError) {
    return (
      <div className="rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] p-3.5 text-xs text-[var(--err)]">
        <div className="font-semibold">
          Aperçu graphique indisponible : {renderError}
        </div>
        <pre className="mt-2 overflow-x-auto rounded border border-[var(--border)] bg-[var(--bg-subtle)] p-2.5 text-[11px] text-[var(--ink)]">
          {definition}
        </pre>
      </div>
    );
  }

  return (
    <div className="min-h-[420px] overflow-auto rounded-lg border border-[var(--border)] bg-white p-5">
      <div
        className="inline-block min-w-full origin-top-left transition-transform duration-150"
        style={{ transform: `scale(${zoomPercent / 100})` }}
        dangerouslySetInnerHTML={{ __html: svg }}
      />
    </div>
  );
}

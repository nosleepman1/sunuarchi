import { useEffect, useId, useState } from "react";
import mermaid from "mermaid";

mermaid.initialize({
  startOnLoad: false,
  theme: "neutral",
  securityLevel: "strict",
  fontFamily: "IBM Plex Sans, Segoe UI, sans-serif",
});

interface MermaidCanvasProps {
  definition: string;
}

export function MermaidCanvas({ definition }: MermaidCanvasProps) {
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
            err instanceof Error ? err.message : "Rendu Mermaid impossible"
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
      <div className="rounded border border-[#FECACA] bg-[#FEF2F2] p-3 text-xs text-[#991B1B]">
        <div className="font-semibold">Aperçu graphique indisponible</div>
        <pre className="mt-2 overflow-x-auto text-[11px] text-[#111827]">
          {definition}
        </pre>
      </div>
    );
  }

  return (
    <div
      className="flex min-h-80 items-center justify-center overflow-auto rounded border border-[#E4E0D6] bg-white p-4"
      dangerouslySetInnerHTML={{ __html: svg }}
    />
  );
}

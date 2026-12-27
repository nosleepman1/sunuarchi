import { useState } from "react";
import {
  AlertTriangle,
  Check,
  ChevronDown,
  ChevronRight,
  RefreshCw,
} from "lucide-react";

import type { AgentStepLog } from "../../../shared/schemas/sunuarchi";

interface AgentTracePanelProps {
  logs: AgentStepLog[];
  liveCurrentStage?: string | null;
  providerUsed: string | null;
  clarifications: string[];
  isLoading: boolean;
}

export function AgentTracePanel({
  logs,
  liveCurrentStage,
  providerUsed,
  clarifications,
  isLoading,
}: AgentTracePanelProps) {
  // Collapsed by default both during & after execution (Gemini / Claude subtle thinking UX)
  const [expanded, setExpanded] = useState(false);

  if (!isLoading && logs.length === 0 && clarifications.length === 0) {
    return null;
  }

  const totalMs = logs.reduce((acc, s) => acc + s.duration_ms, 0);

  return (
    <div className="space-y-2.5">
      {/* Quiet Tone-on-Tone Collapsible Thinking Block */}
      <div className="rounded-xl border border-[var(--border)]/60 bg-[var(--bg-subtle)]/28 px-2.5 py-2 transition-colors hover:border-[var(--border)]">
        <button
          type="button"
          onClick={() => setExpanded((e) => !e)}
          aria-expanded={expanded}
          className="flex w-full items-center justify-between gap-2 rounded-lg px-1 py-0.5 text-left text-[11.5px] font-medium text-[var(--ink-faint)] transition-colors hover:text-[var(--ink-muted)]"
        >
          <span className="inline-flex min-w-0 items-center gap-2">
            {isLoading ? (
              <span
                aria-hidden="true"
                className="h-2 w-2 shrink-0 animate-pulse rounded-full bg-[var(--ink-faint)]"
              />
            ) : expanded ? (
              <ChevronDown className="h-3.5 w-3.5 shrink-0 text-[var(--ink-faint)]" />
            ) : (
              <ChevronRight className="h-3.5 w-3.5 shrink-0 text-[var(--ink-faint)]" />
            )}

            <span
              className={`truncate ${
                isLoading ? "animate-pulse text-[var(--ink-muted)]" : ""
              }`}
            >
              {isLoading
                ? liveCurrentStage ?? "Réflexion & conception en cours…"
                : `Architecture vérifiée · ${logs.length} étape${logs.length > 1 ? "s" : ""}`}
            </span>

            {providerUsed && !isLoading && (
              <span className="hidden truncate font-mono text-[10px] opacity-75 sm:inline">
                · {providerUsed}
              </span>
            )}
          </span>

          <span className="inline-flex shrink-0 items-center gap-1.5 font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
            {totalMs > 0 && !isLoading && (
              <span>{(totalMs / 1000).toFixed(1)} s</span>
            )}
            <span>{expanded ? "Masquer" : "Détails"}</span>
          </span>
        </button>

        {expanded && (
          <div className="mt-2 ml-2 border-l border-[var(--border)] pl-3">
            {logs.length === 0 && isLoading ? (
              <div className="py-1 text-[11px] text-[var(--ink-faint)]">
                {liveCurrentStage ?? "Préparation du contexte…"}
              </div>
            ) : (
              <ul className="space-y-1.5 py-0.5">
                {logs.map((step, idx) => (
                  <li
                    key={`${step.agent}-${step.tool}-${idx}`}
                    className="animate-fade-in flex items-start justify-between gap-2 text-[11px]"
                  >
                    <div className="flex min-w-0 items-start gap-1.5">
                      {step.status === "ok" ? (
                        <Check className="mt-0.5 h-3 w-3 shrink-0 text-[var(--ink-faint)]" />
                      ) : step.status === "retry" ? (
                        <RefreshCw className="mt-0.5 h-3 w-3 shrink-0 text-[var(--warn)]" />
                      ) : (
                        <AlertTriangle className="mt-0.5 h-3 w-3 shrink-0 text-[var(--err)]" />
                      )}
                      <div className="min-w-0">
                        <span className="font-medium text-[var(--ink-muted)]">
                          {step.agent}
                        </span>{" "}
                        <code className="text-[10px] text-[var(--ink-faint)]">
                          {step.tool}
                        </code>
                        {step.detail && (
                          <div className="text-[10.5px] leading-snug text-[var(--ink-faint)]">
                            {step.detail}
                          </div>
                        )}
                      </div>
                    </div>
                    <span className="shrink-0 font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
                      {step.duration_ms}ms
                    </span>
                  </li>
                ))}
                {isLoading && liveCurrentStage && (
                  <li className="animate-pulse flex items-center gap-1.5 text-[11px] text-[var(--ink-muted)]">
                    <span className="h-1.5 w-1.5 rounded-full bg-[var(--ink-muted)]" />
                    <span>{liveCurrentStage}</span>
                  </li>
                )}
              </ul>
            )}
          </div>
        )}
      </div>

      {/* Subtle Clarifications Notice */}
      {clarifications.length > 0 && (
        <div className="rounded-xl border border-[var(--border)]/70 bg-[var(--bg-subtle)]/35 px-3 py-2">
          <div className="text-[10.5px] font-medium text-[var(--ink-faint)]">
            Points d&apos;attention détectés
          </div>
          <ul className="mt-1 list-disc space-y-0.5 pl-4 text-[11.5px] text-[var(--ink-muted)]">
            {clarifications.map((q) => (
              <li key={q}>{q}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

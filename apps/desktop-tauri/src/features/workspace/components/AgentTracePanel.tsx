import { useState } from "react";
import {
  AlertTriangle,
  Check,
  ChevronDown,
  ChevronRight,
  Loader2,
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

const RUNNING_STAGES = [
  "Orchestrateur · garde-fou & cadrage GL",
  "Architecte GL · modèle 3FN Merise & UML",
  "Ingénieur BDD · validation sandbox SQLite",
  "Gestion & Ops · sprints, sous-tâches & FCFA",
  "Architecte Technique · stack, cache Redis & ADR",
] as const;

export function AgentTracePanel({
  logs,
  liveCurrentStage,
  providerUsed,
  clarifications,
  isLoading,
}: AgentTracePanelProps) {
  const [expanded, setExpanded] = useState(false);

  if (!isLoading && logs.length === 0 && clarifications.length === 0) {
    return null;
  }

  const totalMs = logs.reduce((acc, s) => acc + s.duration_ms, 0);

  return (
    <div className="space-y-3">
      {/* Refined Collapsible Agent Pipeline Trace */}
      <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/45 p-2.5">
        <button
          type="button"
          onClick={() => setExpanded((e) => !e)}
          className="flex w-full items-center justify-between gap-2 rounded-lg px-1.5 py-0.5 text-left text-xs font-medium text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
        >
          <span className="inline-flex min-w-0 items-center gap-2">
            {isLoading ? (
              <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-[var(--accent)]" />
            ) : expanded ? (
              <ChevronDown className="h-3.5 w-3.5 shrink-0 text-[var(--ink-faint)]" />
            ) : (
              <ChevronRight className="h-3.5 w-3.5 shrink-0 text-[var(--ink-faint)]" />
            )}
            <span className="truncate text-[var(--ink)]">
              {isLoading
                ? liveCurrentStage ?? "Exécution des 5 agents…"
                : `${logs.length} étapes vérifiées`}
            </span>
            {providerUsed && !isLoading && (
              <span className="truncate font-mono text-[10.5px] text-[var(--ink-faint)]">
                · {providerUsed}
              </span>
            )}
          </span>
          {totalMs > 0 && !isLoading && (
            <span className="shrink-0 font-mono text-[10.5px] text-[var(--ink-faint)] tabular-nums">
              {(totalMs / 1000).toFixed(1)} s
            </span>
          )}
        </button>

        {(expanded || isLoading) && (
          <div className="mt-2.5 ml-2 border-l border-[var(--border-strong)] pl-3.5">
            {isLoading && logs.length === 0 && !liveCurrentStage ? (
              <ul className="space-y-2 py-0.5">
                {RUNNING_STAGES.map((stage) => (
                  <li
                    key={stage}
                    className="flex items-center gap-2 text-xs text-[var(--ink-muted)]"
                  >
                    <Loader2 className="h-3 w-3 shrink-0 animate-spin text-[var(--ink-faint)]" />
                    <span>{stage}</span>
                  </li>
                ))}
              </ul>
            ) : (
              <ul className="space-y-2 py-0.5">
                {logs.map((step, idx) => (
                  <li
                    key={`${step.agent}-${step.tool}-${idx}`}
                    className="animate-fade-in flex items-start justify-between gap-2 text-xs"
                  >
                    <div className="flex min-w-0 items-start gap-2">
                      {step.status === "ok" ? (
                        <Check className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[var(--ok)]" />
                      ) : step.status === "retry" ? (
                        <RefreshCw className="mt-0.5 h-3 w-3 shrink-0 text-[var(--warn)]" />
                      ) : (
                        <AlertTriangle className="mt-0.5 h-3 w-3 shrink-0 text-[var(--err)]" />
                      )}
                      <div className="min-w-0">
                        <span className="font-medium text-[var(--ink)]">
                          {step.agent}
                        </span>{" "}
                        <code className="text-[11px] text-[var(--ink-faint)]">
                          {step.tool}
                        </code>
                        <div className="text-[11px] text-[var(--ink-muted)]">
                          {step.detail}
                        </div>
                      </div>
                    </div>
                    <span className="shrink-0 font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
                      {step.duration_ms}ms
                    </span>
                  </li>
                ))}
                {isLoading && liveCurrentStage && (
                  <li className="animate-fade-in flex items-center gap-2 text-xs font-medium text-[var(--accent)]">
                    <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin" />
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
        <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/60 px-3.5 py-2.5">
          <div className="text-[11px] font-medium text-[var(--ink-muted)]">
            Points à clarifier
          </div>
          <ul className="mt-1 list-disc space-y-0.5 pl-4 text-xs text-[var(--ink)]">
            {clarifications.map((q) => (
              <li key={q}>{q}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

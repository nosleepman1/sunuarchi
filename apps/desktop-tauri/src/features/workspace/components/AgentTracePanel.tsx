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
  providerUsed: string | null;
  clarifications: string[];
  isLoading: boolean;
}

const RUNNING_STAGES = [
  "Orchestrateur · garde-fou & cadrage GL",
  "Architecte GL · modèle JSON Merise & UML",
  "Ingénieur BDD · validation sandbox SQLite",
  "Gestion & Ops · sprints & chiffrage FCFA",
] as const;

export function AgentTracePanel({
  logs,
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
      {/* Antigravity-style Quiet Collapsible Thought/Tool Progress Row */}
      <div>
        <button
          type="button"
          onClick={() => setExpanded((e) => !e)}
          className="inline-flex items-center gap-1.5 rounded-lg px-2 py-1 text-xs font-medium text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
        >
          {isLoading ? (
            <Loader2 className="h-3.5 w-3.5 animate-spin text-[var(--ink-muted)]" />
          ) : expanded ? (
            <ChevronDown className="h-3.5 w-3.5 text-[var(--ink-faint)]" />
          ) : (
            <ChevronRight className="h-3.5 w-3.5 text-[var(--ink-faint)]" />
          )}
          <span>
            {isLoading
              ? "Exécution des 4 agents…"
              : `${logs.length} étapes d'agents terminées`}
          </span>
          {providerUsed && !isLoading && (
            <span className="text-[var(--ink-faint)]">· {providerUsed}</span>
          )}
          {totalMs > 0 && !isLoading && (
            <span className="font-mono text-[11px] text-[var(--ink-faint)] tabular-nums">
              · {(totalMs / 1000).toFixed(1)}s
            </span>
          )}
        </button>

        {(expanded || isLoading) && (
          <div className="mt-2 ml-2.5 border-l border-[var(--border)] pl-3.5">
            {isLoading ? (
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

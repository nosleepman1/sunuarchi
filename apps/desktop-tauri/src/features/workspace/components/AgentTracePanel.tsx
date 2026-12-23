import { useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Clock,
  HelpCircle,
  Loader2,
  RefreshCw,
  Terminal,
} from "lucide-react";

import type { AgentStepLog } from "../../../shared/schemas/sunuarchi";

interface AgentTracePanelProps {
  logs: AgentStepLog[];
  providerUsed: string | null;
  clarifications: string[];
  isLoading: boolean;
}

const RUNNING_PIPELINE_STAGES = [
  {
    agent: "Orchestrateur",
    tool: "scope_guard",
    detail: "Filtrage du périmètre GL et détection des ambiguïtés métier",
  },
  {
    agent: "Architecte GL",
    tool: "project_model_json",
    detail: "Modélisation JSON Merise & UML (entités, cardinalités, API)",
  },
  {
    agent: "Ingénieur BDD",
    tool: "sqlite_sandbox",
    detail: "Exécution DDL + Seed en sandbox SQLite et auto-correction",
  },
  {
    agent: "Gestion & Ops",
    tool: "agile_fcfa_ops",
    detail: "Découpage sprints P0/P1/P2 et chiffrage déterministe Dakar",
  },
] as const;

export function AgentTracePanel({
  logs,
  providerUsed,
  clarifications,
  isLoading,
}: AgentTracePanelProps) {
  const [collapsed, setCollapsed] = useState(false);

  const totalMs = logs.reduce((acc, s) => acc + s.duration_ms, 0);

  return (
    <div className="space-y-3">
      {/* Antigravity Collapsible Execution Timeline Card */}
      <div className="overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)]">
        <button
          type="button"
          onClick={() => setCollapsed((c) => !c)}
          className="flex w-full items-center justify-between gap-2 px-3.5 py-2.5 text-left transition-colors hover:bg-[var(--bg-subtle)]"
        >
          <div className="flex items-center gap-2">
            {collapsed ? (
              <ChevronRight className="h-3.5 w-3.5 text-[var(--ink-faint)]" />
            ) : (
              <ChevronDown className="h-3.5 w-3.5 text-[var(--ink-faint)]" />
            )}
            <Terminal className="h-3.5 w-3.5 text-[var(--accent)]" />
            <span className="text-xs font-semibold text-[var(--ink)]">
              {isLoading
                ? "Pipeline 4 Agents en cours…"
                : `Exécution — ${logs.length} étapes vérifiées`}
            </span>
          </div>

          <div className="flex items-center gap-2">
            {providerUsed && !isLoading && (
              <span className="rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--ink-muted)]">
                {providerUsed}
              </span>
            )}
            {totalMs > 0 && !isLoading && (
              <span className="inline-flex items-center gap-0.5 font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
                <Clock className="h-3 w-3" />
                {(totalMs / 1000).toFixed(1)}s
              </span>
            )}
          </div>
        </button>

        {!collapsed && (
          <div className="border-t border-[var(--border)] px-3.5 py-3">
            {isLoading ? (
              <ol className="relative space-y-3 pl-5 before:absolute before:top-2 before:bottom-2 before:left-[7px] before:w-px before:bg-[var(--border)]">
                {RUNNING_PIPELINE_STAGES.map((stage) => (
                  <li key={stage.tool} className="relative">
                    <span className="absolute top-0.5 -left-5 flex h-4 w-4 items-center justify-center rounded-full bg-[var(--bg-panel)] text-[var(--accent)]">
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    </span>
                    <div className="flex items-center gap-1.5 text-xs font-semibold text-[var(--ink)]">
                      <span>{stage.agent}</span>
                      <code className="rounded bg-[var(--bg-subtle)] px-1.5 py-0.5 text-[10px] font-normal text-[var(--ink-muted)]">
                        {stage.tool}
                      </code>
                    </div>
                    <p className="mt-0.5 text-[11px] text-[var(--ink-muted)]">
                      {stage.detail}
                    </p>
                  </li>
                ))}
              </ol>
            ) : logs.length === 0 ? (
              <p className="text-xs text-[var(--ink-muted)]">
                Les appels d&apos;outils des 4 agents s&apos;afficheront ici
                avec leur latence et statut.
              </p>
            ) : (
              <ol className="relative space-y-2.5 pl-5 before:absolute before:top-2 before:bottom-2 before:left-[7px] before:w-px before:bg-[var(--border)]">
                {logs.map((step, idx) => (
                  <li
                    key={`${step.agent}-${step.tool}-${idx}`}
                    className="animate-step-enter relative"
                  >
                    <span className="absolute top-0.5 -left-5 flex h-4 w-4 items-center justify-center rounded-full bg-[var(--bg-panel)]">
                      {step.status === "ok" ? (
                        <CheckCircle2 className="h-3.5 w-3.5 text-[var(--ok)]" />
                      ) : step.status === "retry" ? (
                        <RefreshCw className="h-3.5 w-3.5 text-[var(--warn)]" />
                      ) : (
                        <AlertTriangle className="h-3.5 w-3.5 text-[var(--err)]" />
                      )}
                    </span>

                    <div className="flex items-start justify-between gap-2">
                      <div className="min-w-0">
                        <div className="flex flex-wrap items-center gap-1.5 text-xs font-semibold text-[var(--ink)]">
                          <span>{step.agent}</span>
                          <code className="rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 text-[10px] font-normal text-[var(--ink-muted)]">
                            {step.tool}
                          </code>
                        </div>
                        <p className="mt-0.5 text-[11px] leading-relaxed text-[var(--ink-muted)]">
                          {step.detail}
                        </p>
                      </div>
                      <span className="shrink-0 font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
                        {step.duration_ms} ms
                      </span>
                    </div>
                  </li>
                ))}
              </ol>
            )}
          </div>
        )}
      </div>

      {/* Clarifications Callout */}
      {clarifications.length > 0 && (
        <div className="rounded-lg border border-[var(--warn-border)] bg-[var(--warn-soft)] p-3">
          <div className="flex items-center gap-1.5 text-[11px] font-semibold tracking-wider text-[var(--warn)] uppercase">
            <HelpCircle className="h-3.5 w-3.5" />
            Points à clarifier avec le client
          </div>
          <ul className="mt-1.5 list-disc space-y-1 pl-4 text-xs text-[var(--ink)]">
            {clarifications.map((q) => (
              <li key={q}>{q}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

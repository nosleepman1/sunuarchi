import { Banknote, CalendarRange, CheckSquare, Globe } from "lucide-react";

import type { AnalysisBundle } from "../../../shared/schemas/sunuarchi";

interface SprintsEstimateViewProps {
  bundle: AnalysisBundle;
}

export function SprintsEstimateView({ bundle }: SprintsEstimateViewProps) {
  const { estimate, model } = bundle;

  return (
    <div className="space-y-5">
      {/* Deterministic FCFA Budget Strip */}
      <section className="overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)]/40">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-panel)] px-4 py-3.5">
          <div>
            <span className="flex items-center gap-1.5 text-[10px] font-semibold tracking-wider text-[var(--accent)] uppercase">
              <Banknote className="h-3.5 w-3.5" /> Estimation déterministe
              marché Dakar
            </span>
            <div className="mt-1 text-xl font-bold tracking-tight text-[var(--ink)] tabular-nums">
              {estimate.min_fcfa.toLocaleString("fr-FR")} –{" "}
              {estimate.max_fcfa.toLocaleString("fr-FR")} FCFA
            </div>
          </div>

          <div className="flex gap-5 text-right tabular-nums">
            <div>
              <div className="text-[10px] tracking-wider text-[var(--ink-faint)] uppercase">
                Charge totale
              </div>
              <div className="mt-0.5 font-mono text-sm font-bold text-[var(--ink)]">
                {estimate.total_hours} h
              </div>
            </div>
            <div>
              <div className="text-[10px] tracking-wider text-[var(--ink-faint)] uppercase">
                Durée estimée
              </div>
              <div className="mt-0.5 font-mono text-sm font-bold text-[var(--ink)]">
                ~{estimate.total_days} j
              </div>
            </div>
          </div>
        </div>

        <div className="divide-y divide-[var(--border)] px-4 text-xs">
          {estimate.breakdown.map((line) => (
            <div
              key={line.label}
              className="flex items-center justify-between py-2"
            >
              <span className="text-[var(--ink-muted)]">{line.label}</span>
              <span className="font-mono font-medium text-[var(--ink)] tabular-nums">
                {line.hours} h · {line.amount_fcfa.toLocaleString("fr-FR")} FCFA
              </span>
            </div>
          ))}
        </div>
      </section>

      {/* Agile Sprints Columns */}
      <section className="grid grid-cols-1 gap-3 xl:grid-cols-3">
        {model.sprints.map((sprint) => (
          <div
            key={sprint.number}
            className="flex flex-col overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)]"
          >
            <div className="border-b border-[var(--border)] bg-[var(--bg-subtle)]/60 px-3.5 py-2.5">
              <div className="flex items-center justify-between">
                <span className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
                  <CalendarRange className="h-3.5 w-3.5 text-[var(--accent)]" />
                  Sprint {sprint.number}
                </span>
                <span className="font-mono text-[11px] text-[var(--ink-faint)] tabular-nums">
                  {sprint.tasks.reduce((sum, t) => sum + t.hours, 0)} h
                </span>
              </div>
              <p className="mt-0.5 text-[11px] text-[var(--ink-muted)]">
                {sprint.goal}
              </p>
            </div>

            <div className="divide-y divide-[var(--border)]">
              {sprint.tasks.map((task) => (
                <article
                  key={`${sprint.number}-${task.title}`}
                  className="p-3 transition-colors hover:bg-[var(--bg-subtle)]/50"
                >
                  <div className="flex items-start justify-between gap-2">
                    <h4 className="text-xs font-semibold text-[var(--ink)]">
                      {task.title}
                    </h4>
                    <span
                      className={`shrink-0 rounded px-1.5 py-0.5 font-mono text-[10px] font-semibold ${
                        task.priority === "P0"
                          ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                          : "border border-[var(--border)] bg-[var(--bg-subtle)] text-[var(--ink-muted)]"
                      }`}
                    >
                      {task.priority}
                    </span>
                  </div>
                  <p className="mt-1 text-[11px] leading-relaxed text-[var(--ink-muted)]">
                    {task.user_story}
                  </p>
                  <div className="mt-2 flex items-center justify-between font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
                    <span>{task.role}</span>
                    <span>{task.hours} h</span>
                  </div>
                  {task.acceptance_criteria.length > 0 && (
                    <ul className="mt-2 space-y-1 border-t border-[var(--border)] pt-2 text-[10px] text-[var(--ink-muted)]">
                      {task.acceptance_criteria.map((c) => (
                        <li key={c} className="flex items-start gap-1.5">
                          <CheckSquare className="mt-0.5 h-3 w-3 shrink-0 text-[var(--ok)]" />
                          <span>{c}</span>
                        </li>
                      ))}
                    </ul>
                  )}
                </article>
              ))}
            </div>
          </div>
        ))}
      </section>

      {/* REST API Endpoints Table */}
      {model.api_endpoints.length > 0 && (
        <section className="overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-panel)]">
          <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg-subtle)]/60 px-3.5 py-2">
            <span className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
              <Globe className="h-3.5 w-3.5 text-[var(--accent)]" /> Endpoints
              REST suggérés
            </span>
            <span className="font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
              {model.api_endpoints.length} routes
            </span>
          </div>
          <div className="divide-y divide-[var(--border)] text-xs">
            {model.api_endpoints.map((ep) => (
              <div
                key={`${ep.method}-${ep.path}`}
                className="flex flex-wrap items-center gap-2.5 px-3.5 py-2"
              >
                <code className="w-14 shrink-0 rounded border border-[var(--accent-border)] bg-[var(--accent-soft)] py-0.5 text-center text-[10px] font-bold text-[var(--accent)]">
                  {ep.method}
                </code>
                <code className="font-mono text-[11px] font-medium text-[var(--ink)]">
                  {ep.path}
                </code>
                <span className="text-[11px] text-[var(--ink-muted)]">
                  {ep.summary}
                </span>
              </div>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}

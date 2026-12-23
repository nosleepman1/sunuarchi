import { AlertTriangle, CheckCircle2, Clock, RefreshCw, Terminal } from "lucide-react";

import type { AgentStepLog } from "../../../shared/schemas/sunuarchi";

interface AgentTracePanelProps {
  logs: AgentStepLog[];
  providerUsed: string | null;
  clarifications: string[];
  isLoading: boolean;
}

export function AgentTracePanel({
  logs,
  providerUsed,
  clarifications,
  isLoading,
}: AgentTracePanelProps) {
  return (
    <section className="flex flex-1 flex-col rounded-lg border border-[#E4E0D6] bg-white p-4">
      <div className="mb-3 flex items-center justify-between border-b border-[#F0EDE6] pb-2">
        <h2 className="flex items-center gap-1.5 text-sm font-bold text-[#111827]">
          <Terminal className="h-4 w-4 text-[#A46F14]" /> Journal d&apos;exécution
          des Agents
        </h2>
        {providerUsed && (
          <span className="rounded border border-[#E4E0D6] bg-[#F7F5F0] px-2 py-0.5 text-[11px] font-medium text-[#111827]">
            {providerUsed}
          </span>
        )}
      </div>

      {isLoading ? (
        <div className="space-y-2.5">
          {[
            "1. Orchestrateur — vérification du périmètre GL",
            "2. Architecte GL — modélisation JSON Merise & UML",
            "3. Ingénieur BDD — exécution & validation SQLite",
            "4. Gestion & Ops — sprints Agile & chiffrage FCFA",
          ].map((label) => (
            <div
              key={label}
              className="flex items-center justify-between rounded border border-[#E4E0D6] bg-[#FAF9F6] px-3 py-2 text-xs text-[#4B5563]"
            >
              <span>{label}</span>
              <span className="h-2 w-12 animate-pulse rounded bg-[#D8D3C8]" />
            </div>
          ))}
        </div>
      ) : logs.length === 0 ? (
        <p className="text-xs text-[#6B7280]">
          Chaque outil exécuté par les 4 agents (garde-fou, modèle JSON,
          générateurs diagrammes, sandbox SQLite, estimateur FCFA) apparaîtra
          ici en temps réel avec sa latence.
        </p>
      ) : (
        <div className="space-y-2 overflow-y-auto">
          {logs.map((step, idx) => (
            <div
              key={`${step.agent}-${step.tool}-${idx}`}
              className="flex items-start justify-between gap-2 rounded border border-[#ECE8DF] bg-[#FAF9F6] px-3 py-2"
            >
              <div className="flex items-start gap-2">
                {step.status === "ok" ? (
                  <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#166534]" />
                ) : step.status === "retry" ? (
                  <RefreshCw className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#A46F14]" />
                ) : (
                  <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#991B1B]" />
                )}
                <div>
                  <div className="text-xs font-semibold text-[#111827]">
                    {step.agent}{" "}
                    <code className="ml-1 rounded bg-white px-1 py-0.5 text-[10px] font-normal text-[#4B5563]">
                      {step.tool}
                    </code>
                  </div>
                  <p className="mt-0.5 text-[11px] text-[#4B5563]">
                    {step.detail}
                  </p>
                </div>
              </div>
              <span className="inline-flex shrink-0 items-center gap-0.5 text-[10px] text-[#6B7280] tabular-nums">
                <Clock className="h-3 w-3" /> {step.duration_ms} ms
              </span>
            </div>
          ))}
        </div>
      )}

      {clarifications.length > 0 && (
        <div className="mt-3 rounded-md border border-[#E4E0D6] border-l-2 border-l-[#A46F14] bg-[#F7F5F0] p-3">
          <div className="text-[11px] font-semibold tracking-wider text-[#111827] uppercase">
            Points à clarifier avec le client
          </div>
          <ul className="mt-1 list-disc space-y-0.5 pl-4 text-xs text-[#374151]">
            {clarifications.map((q) => (
              <li key={q}>{q}</li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}

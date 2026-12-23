import { Banknote, CalendarRange, CheckSquare } from "lucide-react";

import type { AnalysisBundle } from "../../../shared/schemas/sunuarchi";

interface SprintsEstimateViewProps {
  bundle: AnalysisBundle;
}

export function SprintsEstimateView({ bundle }: SprintsEstimateViewProps) {
  const { estimate, model } = bundle;

  return (
    <div className="space-y-4">
      <div className="rounded-lg border border-[#E4E0D6] bg-white p-4">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#F0EDE6] pb-3">
          <div>
            <span className="flex items-center gap-1.5 text-[11px] font-semibold tracking-wider text-[#A46F14] uppercase">
              <Banknote className="h-3.5 w-3.5" /> Estimation déterministe marché
              Dakar
            </span>
            <div className="mt-1 text-xl font-bold text-[#111827] tabular-nums">
              {estimate.min_fcfa.toLocaleString("fr-FR")} –{" "}
              {estimate.max_fcfa.toLocaleString("fr-FR")} FCFA
            </div>
          </div>
          <div className="flex gap-4 text-right tabular-nums">
            <div>
              <div className="text-[11px] text-[#6B7280]">Charge totale</div>
              <div className="text-sm font-bold text-[#111827]">
                {estimate.total_hours} h
              </div>
            </div>
            <div>
              <div className="text-[11px] text-[#6B7280]">Durée estimée</div>
              <div className="text-sm font-bold text-[#111827]">
                ~{estimate.total_days} jours
              </div>
            </div>
          </div>
        </div>

        <div className="mt-3 divide-y divide-[#F0EDE6] text-xs">
          {estimate.breakdown.map((line) => (
            <div
              key={line.label}
              className="flex items-center justify-between py-1.5"
            >
              <span className="text-[#374151]">{line.label}</span>
              <span className="font-medium text-[#111827] tabular-nums">
                {line.hours} h · {line.amount_fcfa.toLocaleString("fr-FR")} FCFA
              </span>
            </div>
          ))}
        </div>
      </div>

      <div className="grid grid-cols-1 gap-3 lg:grid-cols-3">
        {model.sprints.map((sprint) => (
          <div
            key={sprint.number}
            className="flex flex-col rounded-lg border border-[#E4E0D6] bg-white p-3"
          >
            <div className="mb-2 border-b border-[#F0EDE6] pb-2">
              <div className="flex items-center justify-between">
                <span className="flex items-center gap-1 text-xs font-bold text-[#111827]">
                  <CalendarRange className="h-3.5 w-3.5 text-[#A46F14]" />
                  Sprint {sprint.number}
                </span>
                <span className="text-[11px] text-[#6B7280] tabular-nums">
                  {sprint.tasks.reduce((sum, t) => sum + t.hours, 0)} h
                </span>
              </div>
              <p className="mt-0.5 text-[11px] text-[#4B5563]">{sprint.goal}</p>
            </div>

            <div className="space-y-2">
              {sprint.tasks.map((task) => (
                <article
                  key={`${sprint.number}-${task.title}`}
                  className="rounded border border-[#ECE8DF] bg-[#FAF9F6] p-2.5"
                >
                  <div className="flex items-start justify-between gap-2">
                    <h4 className="text-xs font-semibold text-[#111827]">
                      {task.title}
                    </h4>
                    <span
                      className={`shrink-0 rounded px-1.5 py-0.5 text-[10px] font-bold ${
                        task.priority === "P0"
                          ? "bg-[#111827] text-white"
                          : "border border-[#D8D3C8] bg-white text-[#374151]"
                      }`}
                    >
                      {task.priority}
                    </span>
                  </div>
                  <p className="mt-1 text-[11px] text-[#4B5563]">
                    {task.user_story}
                  </p>
                  <div className="mt-1.5 flex items-center justify-between text-[10px] font-medium text-[#6B7280] tabular-nums">
                    <span>{task.role}</span>
                    <span>{task.hours} h</span>
                  </div>
                  {task.acceptance_criteria.length > 0 && (
                    <ul className="mt-1.5 space-y-0.5 border-t border-[#ECE8DF] pt-1.5 text-[10px] text-[#4B5563]">
                      {task.acceptance_criteria.map((c) => (
                        <li key={c} className="flex items-start gap-1">
                          <CheckSquare className="mt-0.5 h-3 w-3 shrink-0 text-[#A46F14]" />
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
      </div>
    </div>
  );
}

"use client";

import { useRef, useState } from "react";
import {
  CheckCircle2,
  Database,
  GitBranch,
  Layers,
  ListTodo,
} from "lucide-react";

import {
  type ShowcaseDossier,
  type ShowcaseTabId,
} from "@/features/showcase/schemas/showcase.schema";
import { CopyButton } from "@/shared/components/CopyButton";
import { SunuArchiMark } from "@/shared/components/SunuArchiMark";
import { cn } from "@/shared/lib/cn";

interface ArchitectureShowcaseProps {
  readonly dossier: ShowcaseDossier;
}

const TABS: ReadonlyArray<{
  id: ShowcaseTabId;
  label: string;
  icon: typeof Layers;
}> = [
  { id: "mcd", label: "MCD Merise", icon: Layers },
  { id: "sql", label: "SQLite vérifié", icon: Database },
  { id: "uml", label: "UML Classes", icon: GitBranch },
  { id: "sprints", label: "Sprints & FCFA", icon: ListTodo },
];

const AGENT_TRACE = [
  { name: "Orchestrateur", detail: "Brief structuré · 5 entités", ms: "410 ms" },
  { name: "Architecte Merise", detail: "MCD SVG + UML générés", ms: "980 ms" },
  { name: "Ingénieur BDD", detail: "5/5 tables · FK vérifiées", ms: "1 420 ms" },
  { name: "Chef de Projet Ops", detail: "3 sprints · 28 j·h chiffrés", ms: "1 030 ms" },
] as const;

export function ArchitectureShowcase({ dossier }: ArchitectureShowcaseProps) {
  const [activeTab, setActiveTab] = useState<ShowcaseTabId>("mcd");
  const tabRefs = useRef<Array<HTMLButtonElement | null>>([]);

  function handleTabKeyDown(
    event: React.KeyboardEvent<HTMLButtonElement>,
    index: number
  ): void {
    let nextIndex: number | null = null;
    if (event.key === "ArrowRight") nextIndex = (index + 1) % TABS.length;
    else if (event.key === "ArrowLeft")
      nextIndex = (index - 1 + TABS.length) % TABS.length;
    else if (event.key === "Home") nextIndex = 0;
    else if (event.key === "End") nextIndex = TABS.length - 1;
    if (nextIndex === null) return;
    event.preventDefault();
    const targetTab = TABS[nextIndex];
    if (targetTab) {
      setActiveTab(targetTab.id);
      tabRefs.current[nextIndex]?.focus();
    }
  }

  return (
    /* Soft Concentric Outer Bezel — smooth tonal transition from #FFFFFF canvas */
    <div className="rounded-[26px] border border-[var(--border)] bg-[var(--bg-subtle)] p-2 sm:p-3">
      <div className="overflow-hidden rounded-[18px] border border-[var(--border-strong)] bg-white shadow-[0_12px_40px_-16px_rgba(17,18,20,0.08)]">
        {/* Clean Light Desktop Window Chrome */}
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border)] bg-[#fafbfc] px-4 py-3">
          <div className="flex items-center gap-3">
            <div className="flex items-center gap-1.5" aria-hidden="true">
              <span className="h-2.5 w-2.5 rounded-full bg-[#d8dce3]" />
              <span className="h-2.5 w-2.5 rounded-full bg-[#d8dce3]" />
              <span className="h-2.5 w-2.5 rounded-full bg-[#d8dce3]" />
            </div>
            <div className="flex items-center gap-2 text-xs text-[var(--ink-muted)]">
              <SunuArchiMark size={14} className="text-[var(--ink)]" />
              <span className="font-semibold text-[var(--ink)]">SunuArchi</span>
              <span>/</span>
              <span className="truncate font-medium text-[var(--ink-secondary)]">
                {dossier.projectName}
              </span>
            </div>
          </div>

          <span className="inline-flex items-center gap-1.5 rounded-full border border-emerald-200 bg-emerald-50 px-2.5 py-1 font-mono text-[11px] font-medium text-[#15803d]">
            <CheckCircle2 className="h-3.5 w-3.5" strokeWidth={1.75} />
            <span>SQLite Sandbox · 0 erreur</span>
          </span>
        </div>

        {/* Split Agent Thread + Artifact Inspector (Harmonious Light Tonal Scale) */}
        <div className="grid grid-cols-1 lg:grid-cols-12">
          {/* Left Pane: Subtle Tinted Agent Rail (#F8F9FB) */}
          <aside className="flex flex-col justify-between border-b border-[var(--border)] bg-[#f8f9fb] p-5 lg:col-span-4 lg:border-r lg:border-b-0">
            <div className="space-y-4">
              <div className="rounded-2xl border border-[var(--border)] bg-white p-3.5 text-[13px] leading-relaxed text-[var(--ink)] shadow-[0_1px_2px_rgba(17,18,20,0.03)]">
                &laquo; {dossier.brief} &raquo;
              </div>

              <div className="space-y-2">
                <p className="font-mono text-[10px] uppercase tracking-[0.1em] text-[var(--ink-muted)]">
                  Exécution · 4 agents vérifiés ({dossier.latencyMs} ms)
                </p>
                <ul className="space-y-1.5">
                  {AGENT_TRACE.map((step) => (
                    <li
                      key={step.name}
                      className="flex items-center justify-between gap-2 rounded-xl border border-[var(--border)] bg-white px-3 py-2 text-xs"
                    >
                      <div className="min-w-0">
                        <div className="flex items-center gap-1.5 font-medium text-[var(--ink)]">
                          <span
                            aria-hidden="true"
                            className="h-1.5 w-1.5 rounded-full bg-[var(--ok)]"
                          />
                          <span className="truncate">{step.name}</span>
                        </div>
                        <p className="truncate text-[11px] text-[var(--ink-muted)]">
                          {step.detail}
                        </p>
                      </div>
                      <span className="shrink-0 font-mono text-[10px] text-[var(--ink-muted)] tabular-nums">
                        {step.ms}
                      </span>
                    </li>
                  ))}
                </ul>
              </div>
            </div>

            <dl className="mt-5 grid grid-cols-2 gap-2 border-t border-[var(--border)] pt-4">
              <div className="rounded-xl border border-[var(--border)] bg-white px-3 py-2">
                <dt className="text-[10px] text-[var(--ink-muted)]">
                  Charge estimée
                </dt>
                <dd className="mt-0.5 font-mono text-xs font-semibold text-[var(--ink)] tabular-nums">
                  {dossier.totalDays} j·h · {dossier.sprints.length} sprints
                </dd>
              </div>
              <div className="rounded-xl border border-[var(--border)] bg-white px-3 py-2">
                <dt className="text-[10px] text-[var(--ink-muted)]">
                  Budget indicatif
                </dt>
                <dd className="mt-0.5 font-mono text-xs font-semibold text-[var(--ink)] tabular-nums">
                  {(dossier.estimateMinFcfa / 1_000_000)
                    .toFixed(2)
                    .replace(".", ",")}
                  M–
                  {(dossier.estimateMaxFcfa / 1_000_000)
                    .toFixed(1)
                    .replace(".", ",")}
                  M F
                </dd>
              </div>
            </dl>
          </aside>

          {/* Right Pane: Crisp White Artifact Inspector */}
          <div className="flex flex-col bg-white lg:col-span-8">
            <div
              role="tablist"
              aria-label="Artefacts du dossier d'architecture"
              className="flex flex-wrap items-center gap-1 border-b border-[var(--border)] bg-[#fafbfc] px-4 py-2.5"
            >
              {TABS.map((tab, idx) => {
                const Icon = tab.icon;
                const selected = activeTab === tab.id;
                return (
                  <button
                    key={tab.id}
                    ref={(el) => {
                      tabRefs.current[idx] = el;
                    }}
                    id={`showcase-tab-${tab.id}`}
                    type="button"
                    role="tab"
                    aria-selected={selected}
                    aria-controls={`showcase-panel-${tab.id}`}
                    tabIndex={selected ? 0 : -1}
                    onClick={() => setActiveTab(tab.id)}
                    onKeyDown={(e) => handleTabKeyDown(e, idx)}
                    className={cn(
                      "inline-flex min-h-[34px] items-center gap-1.5 rounded-full px-3.5 text-xs font-medium active:scale-[0.98]",
                      selected
                        ? "bg-[var(--btn-primary-bg)] text-white shadow-[0_1px_2px_rgba(17,18,20,0.12)]"
                        : "text-[var(--ink-secondary)] hover:bg-[var(--bg-pill)] hover:text-[var(--ink)]"
                    )}
                  >
                    <Icon className="h-3.5 w-3.5" strokeWidth={1.6} />
                    <span>{tab.label}</span>
                  </button>
                );
              })}
            </div>

            <div
              id={`showcase-panel-${activeTab}`}
              role="tabpanel"
              aria-labelledby={`showcase-tab-${activeTab}`}
              tabIndex={0}
              className="flex-1 p-4 sm:p-6"
            >
              {activeTab === "mcd" && <MeriseMcdBlueprint />}

              {activeTab === "sql" && (
                <div>
                  <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                    <span className="font-mono text-[11px] text-[var(--ink-muted)]">
                      schema.sql · Exécuté sur rusqlite :memory: (PRAGMA foreign_keys = ON)
                    </span>
                    <CopyButton value={dossier.sqlDdl} label="Copier SQL" />
                  </div>
                  <pre className="max-h-[360px] overflow-auto rounded-xl border border-[var(--border)] bg-[#f7f8fa] p-4 font-mono text-xs leading-relaxed text-[#1d222b]">
                    {dossier.sqlDdl}
                  </pre>
                </div>
              )}

              {activeTab === "uml" && (
                <div>
                  <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                    <span className="font-mono text-[11px] text-[var(--ink-muted)]">
                      class-diagram.mmd · Export Mermaid, PlantUML (.puml) &amp; StarUML (.mdj)
                    </span>
                    <CopyButton
                      value={dossier.umlMermaid}
                      label="Copier Mermaid"
                    />
                  </div>
                  <pre className="max-h-[360px] overflow-auto rounded-xl border border-[var(--border)] bg-[#f7f8fa] p-4 font-mono text-xs leading-relaxed text-[#1d222b]">
                    {dossier.umlMermaid}
                  </pre>
                </div>
              )}

              {activeTab === "sprints" && (
                <div className="space-y-3">
                  {dossier.sprints.map((sprint) => (
                    <div
                      key={sprint.number}
                      className="rounded-xl border border-[var(--border)] bg-[#f8f9fb] p-4"
                    >
                      <div className="flex flex-wrap items-baseline justify-between gap-2">
                        <h3 className="font-display text-xs font-semibold text-[var(--ink)]">
                          {sprint.title}
                        </h3>
                        <span className="font-mono text-[11px] text-[var(--ink-muted)] tabular-nums">
                          {sprint.durationDays} jours
                        </span>
                      </div>
                      <p className="mt-1 text-xs text-[var(--ink-secondary)]">
                        {sprint.goal}
                      </p>
                      <ul className="mt-2.5 space-y-1.5">
                        {sprint.tasks.map((task) => (
                          <li
                            key={task.code}
                            className="flex items-center justify-between gap-3 rounded-lg border border-[var(--border)] bg-white px-3 py-1.5 text-xs"
                          >
                            <div className="flex min-w-0 items-center gap-2">
                              <span className="font-mono text-[10px] font-semibold text-[var(--accent)]">
                                {task.priority}
                              </span>
                              <span className="font-mono text-[11px] text-[var(--ink-muted)]">
                                {task.code}
                              </span>
                              <span className="truncate text-[var(--ink)]">
                                {task.title}
                              </span>
                            </div>
                            <span className="shrink-0 font-mono text-[11px] text-[var(--ink-muted)] tabular-nums">
                              {task.hours} h
                            </span>
                          </li>
                        ))}
                      </ul>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

function MeriseMcdBlueprint() {
  return (
    <div className="overflow-x-auto rounded-xl border border-[var(--border)] bg-[#fbfcfd] p-4">
      <svg
        viewBox="0 0 820 300"
        className="mx-auto h-auto w-full min-w-[600px]"
        role="img"
        aria-label="Schéma MCD Merise pour la gestion de clinique MedLink"
      >
        <line x1="170" y1="88" x2="290" y2="145" stroke="#334155" strokeWidth="1.25" />
        <text x="195" y="96" fontSize="11" fontFamily="monospace" fill="#2563EB">0,n</text>
        <text x="258" y="138" fontSize="11" fontFamily="monospace" fill="#2563EB">1,1</text>

        <line x1="170" y1="222" x2="290" y2="165" stroke="#334155" strokeWidth="1.25" />
        <text x="195" y="218" fontSize="11" fontFamily="monospace" fill="#2563EB">0,n</text>
        <text x="258" y="182" fontSize="11" fontFamily="monospace" fill="#2563EB">1,1</text>

        <line x1="415" y1="155" x2="500" y2="155" stroke="#334155" strokeWidth="1.25" />
        <text x="424" y="147" fontSize="11" fontFamily="monospace" fill="#2563EB">0,1</text>
        <text x="472" y="147" fontSize="11" fontFamily="monospace" fill="#2563EB">1,1</text>

        <line x1="635" y1="155" x2="675" y2="155" stroke="#334155" strokeWidth="1.25" />
        <text x="642" y="147" fontSize="11" fontFamily="monospace" fill="#2563EB">1,n</text>

        <g transform="translate(18, 22)">
          <rect width="152" height="106" rx="8" fill="#FFFFFF" stroke="#CBD5E1" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h136a8 8 0 0 1 8 8v19H0V8Z" fill="#F1F5F9" />
          <line x1="0" y1="27" x2="152" y2="27" stroke="#CBD5E1" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#0F172A">PATIENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#0F172A">id_patient</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="#475569">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="#475569">telephone</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="#475569">groupe_sanguin</text>
        </g>

        <g transform="translate(18, 174)">
          <rect width="152" height="106" rx="8" fill="#FFFFFF" stroke="#CBD5E1" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h136a8 8 0 0 1 8 8v19H0V8Z" fill="#F1F5F9" />
          <line x1="0" y1="27" x2="152" y2="27" stroke="#CBD5E1" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#0F172A">MEDECIN</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#0F172A">id_medecin</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="#475569">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="#475569">specialite</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="#475569">tarif_fcfa</text>
        </g>

        <g transform="translate(290, 102)">
          <rect width="125" height="104" rx="22" fill="#EFF4FF" stroke="#93B4FA" strokeWidth="1.35" />
          <text x="62" y="25" textAnchor="middle" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#1D4ED8">RENDEZ_VOUS</text>
          <line x1="12" y1="34" x2="113" y2="34" stroke="#BFDBFE" strokeWidth="1" />
          <text x="14" y="54" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#0F172A">id_rdv</text>
          <text x="14" y="72" fontSize="11" fontFamily="monospace" fill="#475569">date_heure</text>
          <text x="14" y="90" fontSize="11" fontFamily="monospace" fill="#475569">statut</text>
        </g>

        <g transform="translate(500, 102)">
          <rect width="135" height="104" rx="8" fill="#FFFFFF" stroke="#CBD5E1" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h119a8 8 0 0 1 8 8v19H0V8Z" fill="#F1F5F9" />
          <line x1="0" y1="27" x2="135" y2="27" stroke="#CBD5E1" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#0F172A">CONSULTATION</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#0F172A">id_consult</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="#475569">diagnostic</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="#475569">ordonnance</text>
        </g>

        <g transform="translate(675, 102)">
          <rect width="130" height="104" rx="8" fill="#FFFFFF" stroke="#CBD5E1" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h114a8 8 0 0 1 8 8v19H0V8Z" fill="#F1F5F9" />
          <line x1="0" y1="27" x2="130" y2="27" stroke="#CBD5E1" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#0F172A">PAIEMENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#0F172A">id_paiement</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="#475569">montant_fcfa</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="#475569">canal_mm</text>
        </g>
      </svg>
    </div>
  );
}

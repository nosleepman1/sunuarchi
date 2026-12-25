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
    <div className="overflow-hidden rounded-[22px] border border-[var(--border-strong)] bg-[#141518] text-[var(--ink-on-dark)] shadow-[0_28px_80px_-24px_rgba(17,18,20,0.22)]">
      {/* Authentic Desktop App Window Chrome */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border-dark)] bg-[#111214] px-4 py-3">
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-1.5" aria-hidden="true">
            <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
            <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
            <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
          </div>
          <div className="flex items-center gap-2 text-xs text-[var(--ink-on-dark-muted)]">
            <SunuArchiMark size={14} className="text-white" />
            <span className="font-medium text-white">SunuArchi</span>
            <span>/</span>
            <span className="truncate">{dossier.projectName}</span>
          </div>
        </div>

        <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/12 px-2.5 py-1 font-mono text-[11px] text-[var(--ok-on-dark)]">
          <CheckCircle2 className="h-3.5 w-3.5" strokeWidth={1.75} />
          <span>SQLite Sandbox · 0 erreur</span>
        </span>
      </div>

      {/* Split Agent Thread + Artifact Inspector */}
      <div className="grid grid-cols-1 lg:grid-cols-12">
        {/* Left Pane: Agent Conversation & Trace */}
        <aside className="flex flex-col justify-between border-b border-[var(--border-dark)] bg-[#141518] p-5 lg:col-span-4 lg:border-r lg:border-b-0">
          <div className="space-y-4">
            <div className="rounded-2xl border border-white/10 bg-white/[0.04] p-3.5 text-[13px] leading-relaxed text-[var(--ink-on-dark)]">
              &laquo; {dossier.brief} &raquo;
            </div>

            <div className="space-y-2">
              <p className="font-mono text-[10px] uppercase tracking-[0.12em] text-[var(--ink-on-dark-muted)]">
                Exécution · 4 agents vérifiés ({dossier.latencyMs} ms)
              </p>
              <ul className="space-y-1.5">
                {AGENT_TRACE.map((step) => (
                  <li
                    key={step.name}
                    className="flex items-center justify-between gap-2 rounded-xl border border-white/[0.07] bg-white/[0.02] px-3 py-2 text-xs"
                  >
                    <div className="min-w-0">
                      <div className="flex items-center gap-1.5 font-medium text-white">
                        <span
                          aria-hidden="true"
                          className="h-1.5 w-1.5 rounded-full bg-[var(--ok-on-dark)]"
                        />
                        <span className="truncate">{step.name}</span>
                      </div>
                      <p className="truncate text-[11px] text-[var(--ink-on-dark-muted)]">
                        {step.detail}
                      </p>
                    </div>
                    <span className="shrink-0 font-mono text-[10px] text-[var(--ink-on-dark-muted)] tabular-nums">
                      {step.ms}
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          </div>

          <dl className="mt-5 grid grid-cols-2 gap-2 border-t border-[var(--border-dark)] pt-4">
            <div className="rounded-xl bg-white/[0.03] px-3 py-2">
              <dt className="text-[10px] text-[var(--ink-on-dark-muted)]">
                Charge estimée
              </dt>
              <dd className="mt-0.5 font-mono text-sm font-medium text-white tabular-nums">
                {dossier.totalDays} j·h · {dossier.sprints.length} sprints
              </dd>
            </div>
            <div className="rounded-xl bg-white/[0.03] px-3 py-2">
              <dt className="text-[10px] text-[var(--ink-on-dark-muted)]">
                Budget indicatif
              </dt>
              <dd className="mt-0.5 font-mono text-sm font-medium text-white tabular-nums">
                {(dossier.estimateMinFcfa / 1_000_000).toFixed(2).replace(".", ",")}M–
                {(dossier.estimateMaxFcfa / 1_000_000).toFixed(1).replace(".", ",")}M F
              </dd>
            </div>
          </dl>
        </aside>

        {/* Right Pane: Interactive Artifact Inspector */}
        <div className="flex flex-col bg-[#181a1f] lg:col-span-8">
          <div
            role="tablist"
            aria-label="Artefacts du dossier d'architecture"
            className="flex flex-wrap items-center gap-1.5 border-b border-[var(--border-dark)] px-4 py-2.5"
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
                      ? "bg-white text-[#111214]"
                      : "text-[var(--ink-on-dark-muted)] hover:bg-white/10 hover:text-white"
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
            className="flex-1 p-4 sm:p-5"
          >
            {activeTab === "mcd" && <MeriseMcdBlueprint />}

            {activeTab === "sql" && (
              <div>
                <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                  <span className="font-mono text-[11px] text-[var(--ink-on-dark-muted)]">
                    schema.sql · Exécuté sur rusqlite :memory: (PRAGMA foreign_keys = ON)
                  </span>
                  <CopyButton value={dossier.sqlDdl} label="Copier SQL" inverted />
                </div>
                <pre className="max-h-[360px] overflow-auto rounded-xl border border-white/10 bg-[#101114] p-4 font-mono text-xs leading-relaxed text-[#e6e9ef]">
                  {dossier.sqlDdl}
                </pre>
              </div>
            )}

            {activeTab === "uml" && (
              <div>
                <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                  <span className="font-mono text-[11px] text-[var(--ink-on-dark-muted)]">
                    class-diagram.mmd · Export Mermaid, PlantUML (.puml) &amp; StarUML (.mdj)
                  </span>
                  <CopyButton
                    value={dossier.umlMermaid}
                    label="Copier Mermaid"
                    inverted
                  />
                </div>
                <pre className="max-h-[360px] overflow-auto rounded-xl border border-white/10 bg-[#101114] p-4 font-mono text-xs leading-relaxed text-[#e6e9ef]">
                  {dossier.umlMermaid}
                </pre>
              </div>
            )}

            {activeTab === "sprints" && (
              <div className="space-y-3">
                {dossier.sprints.map((sprint) => (
                  <div
                    key={sprint.number}
                    className="rounded-xl border border-white/10 bg-[#101114] p-3.5"
                  >
                    <div className="flex flex-wrap items-baseline justify-between gap-2">
                      <h3 className="text-xs font-semibold text-white">
                        {sprint.title}
                      </h3>
                      <span className="font-mono text-[11px] text-[var(--ink-on-dark-muted)] tabular-nums">
                        {sprint.durationDays} jours
                      </span>
                    </div>
                    <p className="mt-1 text-xs text-[var(--ink-on-dark-muted)]">
                      {sprint.goal}
                    </p>
                    <ul className="mt-2.5 space-y-1.5">
                      {sprint.tasks.map((task) => (
                        <li
                          key={task.code}
                          className="flex items-center justify-between gap-3 rounded-lg bg-white/[0.04] px-3 py-1.5 text-xs"
                        >
                          <div className="flex min-w-0 items-center gap-2">
                            <span className="font-mono text-[10px] font-semibold text-[#60a5fa]">
                              {task.priority}
                            </span>
                            <span className="font-mono text-[11px] text-[var(--ink-on-dark-muted)]">
                              {task.code}
                            </span>
                            <span className="truncate text-white">
                              {task.title}
                            </span>
                          </div>
                          <span className="shrink-0 font-mono text-[11px] text-[var(--ink-on-dark-muted)] tabular-nums">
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
  );
}

function MeriseMcdBlueprint() {
  return (
    <div className="overflow-x-auto rounded-xl border border-white/10 bg-white p-4">
      <svg
        viewBox="0 0 820 300"
        className="mx-auto h-auto w-full min-w-[600px]"
        role="img"
        aria-label="Schéma MCD Merise pour la gestion de clinique MedLink"
      >
        <line x1="170" y1="88" x2="290" y2="145" stroke="#111214" strokeWidth="1.25" />
        <text x="195" y="96" fontSize="11" fontFamily="monospace" fill="#2563EB">0,n</text>
        <text x="258" y="138" fontSize="11" fontFamily="monospace" fill="#2563EB">1,1</text>

        <line x1="170" y1="222" x2="290" y2="165" stroke="#111214" strokeWidth="1.25" />
        <text x="195" y="218" fontSize="11" fontFamily="monospace" fill="#2563EB">0,n</text>
        <text x="258" y="182" fontSize="11" fontFamily="monospace" fill="#2563EB">1,1</text>

        <line x1="415" y1="155" x2="500" y2="155" stroke="#111214" strokeWidth="1.25" />
        <text x="424" y="147" fontSize="11" fontFamily="monospace" fill="#2563EB">0,1</text>
        <text x="472" y="147" fontSize="11" fontFamily="monospace" fill="#2563EB">1,1</text>

        <line x1="635" y1="155" x2="675" y2="155" stroke="#111214" strokeWidth="1.25" />
        <text x="642" y="147" fontSize="11" fontFamily="monospace" fill="#2563EB">1,n</text>

        <g transform="translate(18, 22)">
          <rect width="152" height="106" rx="8" fill="#F8FAFC" stroke="#111214" strokeWidth="1.4" />
          <path d="M0 8a8 8 0 0 1 8-8h136a8 8 0 0 1 8 8v18H0V8Z" fill="#111214" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#FFFFFF">PATIENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#111214">id_patient</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="#454952">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="#454952">telephone</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="#454952">groupe_sanguin</text>
        </g>

        <g transform="translate(18, 174)">
          <rect width="152" height="106" rx="8" fill="#F8FAFC" stroke="#111214" strokeWidth="1.4" />
          <path d="M0 8a8 8 0 0 1 8-8h136a8 8 0 0 1 8 8v18H0V8Z" fill="#111214" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#FFFFFF">MEDECIN</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#111214">id_medecin</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="#454952">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="#454952">specialite</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="#454952">tarif_fcfa</text>
        </g>

        <g transform="translate(290, 102)">
          <rect width="125" height="104" rx="22" fill="#EFF4FF" stroke="#2563EB" strokeWidth="1.5" />
          <text x="62" y="25" textAnchor="middle" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#1D4ED8">RENDEZ_VOUS</text>
          <line x1="12" y1="34" x2="113" y2="34" stroke="#2563EB" strokeWidth="1" />
          <text x="14" y="54" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#111214">id_rdv</text>
          <text x="14" y="72" fontSize="11" fontFamily="monospace" fill="#454952">date_heure</text>
          <text x="14" y="90" fontSize="11" fontFamily="monospace" fill="#454952">statut</text>
        </g>

        <g transform="translate(500, 102)">
          <rect width="135" height="104" rx="8" fill="#F8FAFC" stroke="#111214" strokeWidth="1.4" />
          <path d="M0 8a8 8 0 0 1 8-8h119a8 8 0 0 1 8 8v18H0V8Z" fill="#111214" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#FFFFFF">CONSULTATION</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#111214">id_consult</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="#454952">diagnostic</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="#454952">ordonnance</text>
        </g>

        <g transform="translate(675, 102)">
          <rect width="130" height="104" rx="8" fill="#F8FAFC" stroke="#111214" strokeWidth="1.4" />
          <path d="M0 8a8 8 0 0 1 8-8h114a8 8 0 0 1 8 8v18H0V8Z" fill="#111214" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#FFFFFF">PAIEMENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#111214">id_paiement</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="#454952">montant_fcfa</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="#454952">canal_mm</text>
        </g>
      </svg>
    </div>
  );
}

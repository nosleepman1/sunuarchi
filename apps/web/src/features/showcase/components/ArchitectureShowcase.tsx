"use client";

import { useRef, useState } from "react";
import {
  CheckCircle2,
  Code2,
  Cpu,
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
  { id: "arch", label: "Arch & Stack", icon: Cpu },
  { id: "sql", label: "SQLite vérifié", icon: Database },
  { id: "uml", label: "UML Classes", icon: GitBranch },
  { id: "sprints", label: "Sprints & FCFA", icon: ListTodo },
  { id: "ready_to_code", label: "Ready-to-Code", icon: Code2 },
];

const AGENT_TRACE = [
  { name: "Orchestrateur & Q&R", detail: "Cadrage validé · 5 entités", ms: "410 ms" },
  { name: "Architecte Merise", detail: "MCD SVG + UML générés", ms: "980 ms" },
  { name: "Ingénieur BDD", detail: "5/5 tables · FK vérifiées", ms: "1 420 ms" },
  { name: "Chef de Projet Ops", detail: "3 sprints · 28 j·h · Devis PDF", ms: "1 030 ms" },
  { name: "Architecte Technique", detail: "Next.js + NestJS + Redis · ADR", ms: "1 180 ms" },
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
    <div className="rounded-[26px] border border-[var(--border)] bg-[var(--bg-subtle)] p-2 sm:p-3">
      <div className="overflow-hidden rounded-[18px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] shadow-[0_14px_40px_-18px_rgba(0,0,0,0.16)]">
        {/* Desktop Window Chrome */}
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-chrome)] px-4 py-3">
          <div className="flex items-center gap-3">
            <div className="flex items-center gap-1.5" aria-hidden="true">
              <span className="h-2.5 w-2.5 rounded-full bg-[var(--window-dot)]" />
              <span className="h-2.5 w-2.5 rounded-full bg-[var(--window-dot)]" />
              <span className="h-2.5 w-2.5 rounded-full bg-[var(--window-dot)]" />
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

          <span className="inline-flex items-center gap-1.5 rounded-full border border-[var(--ok-border)] bg-[var(--ok-bg)] px-2.5 py-1 font-mono text-[11px] font-medium text-[var(--ok)]">
            <CheckCircle2 className="h-3.5 w-3.5" strokeWidth={1.75} />
            <span>SQLite Sandbox · 0 erreur</span>
          </span>
        </div>

        {/* Split Agent Thread + Artifact Inspector */}
        <div className="grid grid-cols-1 lg:grid-cols-12">
          {/* Left Pane: Agent Rail */}
          <aside className="flex flex-col justify-between border-b border-[var(--border)] bg-[var(--bg-rail)] p-5 lg:col-span-4 lg:border-r lg:border-b-0">
            <div className="space-y-4">
              <div className="rounded-2xl border border-[var(--border)] bg-[var(--bg-elevated)] p-3.5 text-[13px] leading-relaxed text-[var(--ink)]">
                &laquo; {dossier.brief} &raquo;
              </div>

              <div className="space-y-2">
                <p className="font-mono text-[10px] uppercase tracking-[0.1em] text-[var(--ink-muted)]">
                  Exécution · 5 agents vérifiés ({dossier.latencyMs} ms)
                </p>
                <ul className="space-y-1.5">
                  {AGENT_TRACE.map((step) => (
                    <li
                      key={step.name}
                      className="flex items-center justify-between gap-2 rounded-xl border border-[var(--border)] bg-[var(--bg-elevated)] px-3 py-2 text-xs"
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
              <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-elevated)] px-3 py-2">
                <dt className="text-[10px] text-[var(--ink-muted)]">
                  Charge estimée
                </dt>
                <dd className="mt-0.5 font-mono text-xs font-semibold text-[var(--ink)] tabular-nums">
                  {dossier.totalDays} j·h · {dossier.sprints.length} sprints
                </dd>
              </div>
              <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-elevated)] px-3 py-2">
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

          {/* Right Pane: Artifact Inspector */}
          <div className="flex flex-col bg-[var(--bg-elevated)] lg:col-span-8">
            <div
              role="tablist"
              aria-label="Artefacts du dossier d'architecture"
              className="no-scrollbar flex flex-nowrap items-center gap-1 overflow-x-auto border-b border-[var(--border)] bg-[var(--bg-chrome)] px-4 py-2.5"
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
                      "inline-flex min-h-[40px] shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full px-3.5 text-xs font-medium transition-[transform,background-color,color] duration-150 ease-out active:scale-[0.98] sm:min-h-[34px]",
                      selected
                        ? "bg-[var(--btn-primary-bg)] text-[var(--btn-primary-ink)]"
                        : "text-[var(--ink-secondary)] hover:bg-[var(--bg-pill)] hover:text-[var(--ink)]"
                    )}
                  >
                    <Icon className="h-3.5 w-3.5 shrink-0" strokeWidth={1.6} />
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

              {activeTab === "arch" && (
                <div className="space-y-4">
                  <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-rail)] p-4">
                    <p className="font-mono text-[10.5px] uppercase tracking-[0.08em] text-[var(--accent)]">
                      Agent 05 · Blueprint Technique &amp; Cache
                    </p>
                    <h3 className="mt-1 font-display text-sm font-semibold text-[var(--ink)]">
                      {dossier.architectureStyle}
                    </h3>
                    <p className="mt-2 text-xs leading-relaxed text-[var(--ink-secondary)]">
                      <strong className="font-semibold text-[var(--ink)]">
                        Stratégie Redis :
                      </strong>{" "}
                      {dossier.cachingStrategy}
                    </p>
                  </div>

                  <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                    {dossier.techLayers.map((item) => (
                      <div
                        key={item.layer}
                        className="rounded-xl border border-[var(--border)] bg-[var(--bg-rail)] p-3.5"
                      >
                        <div className="font-mono text-[10px] uppercase tracking-[0.08em] text-[var(--accent)]">
                          {item.layer}
                        </div>
                        <div className="mt-0.5 font-display text-xs font-semibold text-[var(--ink)]">
                          {item.technology}
                        </div>
                        <p className="mt-1.5 text-xs leading-relaxed text-[var(--ink-secondary)]">
                          {item.rationale}
                        </p>
                        <p className="mt-1.5 text-[11px] text-[var(--ink-muted)]">
                          Écarté : {item.rejectedAlternative}
                        </p>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {activeTab === "ready_to_code" && (
                <div>
                  <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                    <span className="font-mono text-[11px] text-[var(--ink-muted)]">
                      AGENTS.md · CLAUDE.md · ARCHITECTURE.md · prisma/schema.prisma · openapi.yaml
                    </span>
                    <CopyButton
                      value={dossier.readyToCodeSnippet}
                      label="Copier AGENTS.md"
                    />
                  </div>
                  <pre className="max-h-[360px] overflow-auto rounded-xl border border-[var(--border)] bg-[var(--bg-code)] p-4 font-mono text-xs leading-relaxed text-[var(--ink-code)]">
                    {dossier.readyToCodeSnippet}
                  </pre>
                </div>
              )}

              {activeTab === "sql" && (
                <div>
                  <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                    <span className="font-mono text-[11px] text-[var(--ink-muted)]">
                      schema.sql · Exécuté sur rusqlite :memory: (PRAGMA foreign_keys = ON)
                    </span>
                    <CopyButton value={dossier.sqlDdl} label="Copier SQL" />
                  </div>
                  <pre className="max-h-[360px] overflow-auto rounded-xl border border-[var(--border)] bg-[var(--bg-code)] p-4 font-mono text-xs leading-relaxed text-[var(--ink-code)]">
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
                  <pre className="max-h-[360px] overflow-auto rounded-xl border border-[var(--border)] bg-[var(--bg-code)] p-4 font-mono text-xs leading-relaxed text-[var(--ink-code)]">
                    {dossier.umlMermaid}
                  </pre>
                </div>
              )}

              {activeTab === "sprints" && (
                <div className="space-y-3">
                  {dossier.sprints.map((sprint) => (
                    <div
                      key={sprint.number}
                      className="rounded-xl border border-[var(--border)] bg-[var(--bg-rail)] p-4"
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
                            className="flex items-center justify-between gap-3 rounded-lg border border-[var(--border)] bg-[var(--bg-elevated)] px-3 py-1.5 text-xs"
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
    <div className="overflow-x-auto rounded-xl border border-[var(--border)] bg-[var(--svg-canvas)] p-4">
      <svg
        viewBox="0 0 820 300"
        className="mx-auto h-auto w-full min-w-[600px]"
        role="img"
        aria-label="Schéma MCD Merise pour la gestion de clinique MedLink"
      >
        <line x1="170" y1="88" x2="290" y2="145" stroke="var(--svg-line)" strokeWidth="1.25" />
        <text x="195" y="96" fontSize="11" fontFamily="monospace" fill="var(--accent)">0,n</text>
        <text x="258" y="138" fontSize="11" fontFamily="monospace" fill="var(--accent)">1,1</text>

        <line x1="170" y1="222" x2="290" y2="165" stroke="var(--svg-line)" strokeWidth="1.25" />
        <text x="195" y="218" fontSize="11" fontFamily="monospace" fill="var(--accent)">0,n</text>
        <text x="258" y="182" fontSize="11" fontFamily="monospace" fill="var(--accent)">1,1</text>

        <line x1="415" y1="155" x2="500" y2="155" stroke="var(--svg-line)" strokeWidth="1.25" />
        <text x="424" y="147" fontSize="11" fontFamily="monospace" fill="var(--accent)">0,1</text>
        <text x="472" y="147" fontSize="11" fontFamily="monospace" fill="var(--accent)">1,1</text>

        <line x1="635" y1="155" x2="675" y2="155" stroke="var(--svg-line)" strokeWidth="1.25" />
        <text x="642" y="147" fontSize="11" fontFamily="monospace" fill="var(--accent)">1,n</text>

        <g transform="translate(18, 22)">
          <rect width="152" height="106" rx="8" fill="var(--svg-card)" stroke="var(--svg-border)" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h136a8 8 0 0 1 8 8v19H0V8Z" fill="var(--svg-header)" />
          <line x1="0" y1="27" x2="152" y2="27" stroke="var(--svg-border)" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="var(--svg-ink)">PATIENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="var(--svg-ink)">id_patient</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">telephone</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">groupe_sanguin</text>
        </g>

        <g transform="translate(18, 174)">
          <rect width="152" height="106" rx="8" fill="var(--svg-card)" stroke="var(--svg-border)" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h136a8 8 0 0 1 8 8v19H0V8Z" fill="var(--svg-header)" />
          <line x1="0" y1="27" x2="152" y2="27" stroke="var(--svg-border)" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="var(--svg-ink)">MEDECIN</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="var(--svg-ink)">id_medecin</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">specialite</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">tarif_fcfa</text>
        </g>

        <g transform="translate(290, 102)">
          <rect width="125" height="104" rx="22" fill="var(--svg-assoc-bg)" stroke="var(--svg-assoc-border)" strokeWidth="1.35" />
          <text x="62" y="25" textAnchor="middle" fontSize="11" fontWeight="700" fontFamily="monospace" fill="var(--svg-assoc-ink)">RENDEZ_VOUS</text>
          <line x1="12" y1="34" x2="113" y2="34" stroke="var(--svg-assoc-divider)" strokeWidth="1" />
          <text x="14" y="54" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="var(--svg-ink)">id_rdv</text>
          <text x="14" y="72" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">date_heure</text>
          <text x="14" y="90" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">statut</text>
        </g>

        <g transform="translate(500, 102)">
          <rect width="135" height="104" rx="8" fill="var(--svg-card)" stroke="var(--svg-border)" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h119a8 8 0 0 1 8 8v19H0V8Z" fill="var(--svg-header)" />
          <line x1="0" y1="27" x2="135" y2="27" stroke="var(--svg-border)" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="var(--svg-ink)">CONSULTATION</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="var(--svg-ink)">id_consult</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">diagnostic</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">ordonnance</text>
        </g>

        <g transform="translate(675, 102)">
          <rect width="130" height="104" rx="8" fill="var(--svg-card)" stroke="var(--svg-border)" strokeWidth="1.25" />
          <path d="M0 8a8 8 0 0 1 8-8h114a8 8 0 0 1 8 8v19H0V8Z" fill="var(--svg-header)" />
          <line x1="0" y1="27" x2="130" y2="27" stroke="var(--svg-border)" strokeWidth="1" />
          <text x="10" y="18" fontSize="11" fontWeight="700" fontFamily="monospace" fill="var(--svg-ink)">PAIEMENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="var(--svg-ink)">id_paiement</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">montant_fcfa</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="var(--svg-muted)">canal_mm</text>
        </g>
      </svg>
    </div>
  );
}

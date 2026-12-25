"use client";

import { useRef, useState } from "react";
import { CheckCircle2, Database, GitBranch, Layers, ListTodo } from "lucide-react";

import { DossierMetricsStrip } from "@/features/showcase/components/DossierMetricsStrip";
import {
  type ShowcaseDossier,
  type ShowcaseTabId,
} from "@/features/showcase/schemas/showcase.schema";
import { CopyButton } from "@/shared/components/CopyButton";
import { cn } from "@/shared/lib/cn";

interface ArchitectureShowcaseProps {
  readonly dossier: ShowcaseDossier;
}

const TABS: ReadonlyArray<{
  id: ShowcaseTabId;
  label: string;
  code: string;
  icon: typeof Layers;
}> = [
  { id: "mcd", label: "MCD Merise", code: "SVG", icon: Layers },
  { id: "sql", label: "SQLite vérifié", code: "DDL", icon: Database },
  { id: "uml", label: "UML Classes", code: "MMD", icon: GitBranch },
  { id: "sprints", label: "Sprints & Chiffrage", code: "AGILE", icon: ListTodo },
];

export function ArchitectureShowcase({ dossier }: ArchitectureShowcaseProps) {
  const [activeTab, setActiveTab] = useState<ShowcaseTabId>("mcd");
  const tabRefs = useRef<Array<HTMLButtonElement | null>>([]);

  function handleTabKeyDown(
    event: React.KeyboardEvent<HTMLButtonElement>,
    index: number
  ): void {
    let nextIndex: number | null = null;
    if (event.key === "ArrowRight") {
      nextIndex = (index + 1) % TABS.length;
    } else if (event.key === "ArrowLeft") {
      nextIndex = (index - 1 + TABS.length) % TABS.length;
    } else if (event.key === "Home") {
      nextIndex = 0;
    } else if (event.key === "End") {
      nextIndex = TABS.length - 1;
    }
    if (nextIndex === null) return;
    event.preventDefault();
    const targetTab = TABS[nextIndex];
    if (targetTab) {
      setActiveTab(targetTab.id);
      tabRefs.current[nextIndex]?.focus();
    }
  }

  return (
    <div className="overflow-hidden rounded-[4px] border border-[var(--border-strong)] bg-[var(--bg-elevated)]">
      {/* Studio Top Bar */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-subtle)] px-4 py-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2 font-mono text-[11px] text-[var(--ink-muted)]">
            <span aria-hidden="true" className="h-2 w-2 rounded-full bg-[var(--ok)]" />
            <span>DOSSIER GÉNÉRÉ · {dossier.latencyMs} ms</span>
          </div>
          <p className="mt-0.5 truncate text-sm font-semibold text-[var(--ink)]">
            {dossier.projectName}
          </p>
        </div>

        <span className="inline-flex items-center gap-1.5 rounded-[2px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-2.5 py-1 font-mono text-[11px] text-[var(--ok)]">
          <CheckCircle2 className="h-3.5 w-3.5" strokeWidth={1.75} />
          <span>SQLite Sandbox OK</span>
        </span>
      </div>

      {/* Brief Strip */}
      <div className="border-b border-[var(--border)] px-4 py-3 text-xs leading-relaxed text-[var(--ink-secondary)]">
        <span className="mr-2 font-mono text-[10px] uppercase tracking-[0.12em] text-[var(--ink-muted)]">
          BRIEF
        </span>
        &laquo; {dossier.brief} &raquo;
      </div>

      <DossierMetricsStrip dossier={dossier} />

      {/* Tab Bar (0ms instant switch per Kowalski motion law) */}
      <div
        role="tablist"
        aria-label="Artefacts du dossier d'architecture"
        className="flex flex-wrap items-center gap-1 border-b border-[var(--border)] bg-[var(--bg)] px-3 py-2"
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
                "inline-flex min-h-[36px] items-center gap-2 rounded-[3px] px-3 text-xs font-medium active:scale-[0.98]",
                selected
                  ? "bg-[var(--bg-ink)] text-[var(--ink-on-dark)]"
                  : "text-[var(--ink-secondary)] hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
              )}
            >
              <Icon className="h-3.5 w-3.5" strokeWidth={1.5} />
              <span>{tab.label}</span>
              <span
                className={cn(
                  "font-mono text-[10px]",
                  selected
                    ? "text-[var(--ink-on-dark-muted)]"
                    : "text-[var(--ink-muted)]"
                )}
              >
                {tab.code}
              </span>
            </button>
          );
        })}
      </div>

      {/* Tab Panel */}
      <div
        id={`showcase-panel-${activeTab}`}
        role="tabpanel"
        aria-labelledby={`showcase-tab-${activeTab}`}
        tabIndex={0}
        className="p-4 sm:p-6"
      >
        {activeTab === "mcd" && <MeriseMcdBlueprint />}

        {activeTab === "sql" && (
          <div>
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
              <span className="font-mono text-[11px] text-[var(--ink-muted)]">
                schema.sql · Exécuté sur rusqlite en mémoire sans erreur
              </span>
              <CopyButton value={dossier.sqlDdl} label="Copier SQL" />
            </div>
            <pre className="max-h-[420px] overflow-auto rounded-[3px] border border-[var(--border-dark)] bg-[var(--bg-ink)] p-4 font-mono text-xs leading-relaxed text-[var(--ink-on-dark)]">
              {dossier.sqlDdl}
            </pre>
          </div>
        )}

        {activeTab === "uml" && (
          <div>
            <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
              <span className="font-mono text-[11px] text-[var(--ink-muted)]">
                class-diagram.mmd · Compatible Mermaid, PlantUML &amp; StarUML
              </span>
              <CopyButton value={dossier.umlMermaid} label="Copier Mermaid" />
            </div>
            <pre className="max-h-[420px] overflow-auto rounded-[3px] border border-[var(--border-dark)] bg-[var(--bg-ink)] p-4 font-mono text-xs leading-relaxed text-[var(--ink-on-dark)]">
              {dossier.umlMermaid}
            </pre>
          </div>
        )}

        {activeTab === "sprints" && (
          <div className="divide-y divide-[var(--border)] border-y border-[var(--border)]">
            {dossier.sprints.map((sprint) => (
              <div key={sprint.number} className="py-4">
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <h3 className="text-sm font-semibold text-[var(--ink)]">
                    {sprint.title}
                  </h3>
                  <span className="font-mono text-xs text-[var(--ink-muted)] tabular-nums">
                    {sprint.durationDays} jours
                  </span>
                </div>
                <p className="mt-1 text-xs text-[var(--ink-secondary)]">
                  {sprint.goal}
                </p>
                <ul className="mt-3 space-y-1.5">
                  {sprint.tasks.map((task) => (
                    <li
                      key={task.code}
                      className="flex items-center justify-between gap-3 rounded-[2px] border border-[var(--border)] bg-[var(--bg)] px-3 py-2 text-xs"
                    >
                      <div className="flex min-w-0 items-center gap-2.5">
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
  );
}

function MeriseMcdBlueprint() {
  return (
    <div className="overflow-x-auto rounded-[3px] border border-[var(--border)] bg-white p-4">
      <svg
        viewBox="0 0 820 300"
        className="mx-auto h-auto w-full min-w-[620px]"
        role="img"
        aria-label="Schéma MCD Merise pour la gestion de clinique MedLink"
      >
        {/* Connectors + Merise Cardinalities */}
        <line x1="170" y1="88" x2="290" y2="145" stroke="#131312" strokeWidth="1.25" />
        <text x="195" y="96" fontSize="11" fontFamily="monospace" fill="#1D4ED8">0,n</text>
        <text x="258" y="138" fontSize="11" fontFamily="monospace" fill="#1D4ED8">1,1</text>

        <line x1="170" y1="222" x2="290" y2="165" stroke="#131312" strokeWidth="1.25" />
        <text x="195" y="218" fontSize="11" fontFamily="monospace" fill="#1D4ED8">0,n</text>
        <text x="258" y="182" fontSize="11" fontFamily="monospace" fill="#1D4ED8">1,1</text>

        <line x1="415" y1="155" x2="500" y2="155" stroke="#131312" strokeWidth="1.25" />
        <text x="424" y="147" fontSize="11" fontFamily="monospace" fill="#1D4ED8">0,1</text>
        <text x="472" y="147" fontSize="11" fontFamily="monospace" fill="#1D4ED8">1,1</text>

        <line x1="635" y1="155" x2="675" y2="155" stroke="#131312" strokeWidth="1.25" />
        <text x="642" y="147" fontSize="11" fontFamily="monospace" fill="#1D4ED8">1,n</text>

        {/* Entity: PATIENT */}
        <g transform="translate(18, 22)">
          <rect width="152" height="106" rx="2" fill="#FBFAF6" stroke="#131312" strokeWidth="1.4" />
          <rect width="152" height="26" fill="#131312" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#F6F4EE">PATIENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#131312">id_patient</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="#3F3D37">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="#3F3D37">telephone</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="#3F3D37">groupe_sanguin</text>
        </g>

        {/* Entity: MEDECIN */}
        <g transform="translate(18, 174)">
          <rect width="152" height="106" rx="2" fill="#FBFAF6" stroke="#131312" strokeWidth="1.4" />
          <rect width="152" height="26" fill="#131312" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#F6F4EE">MEDECIN</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#131312">id_medecin</text>
          <text x="10" y="64" fontSize="11" fontFamily="monospace" fill="#3F3D37">nom_complet</text>
          <text x="10" y="81" fontSize="11" fontFamily="monospace" fill="#3F3D37">specialite</text>
          <text x="10" y="98" fontSize="11" fontFamily="monospace" fill="#3F3D37">tarif_fcfa</text>
        </g>

        {/* Association / Entity: RENDEZ_VOUS */}
        <g transform="translate(290, 102)">
          <rect width="125" height="104" rx="18" fill="#EEF3FE" stroke="#1D4ED8" strokeWidth="1.5" />
          <text x="62" y="25" textAnchor="middle" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#1D4ED8">RENDEZ_VOUS</text>
          <line x1="12" y1="34" x2="113" y2="34" stroke="#1D4ED8" strokeWidth="1" />
          <text x="14" y="54" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#131312">id_rdv</text>
          <text x="14" y="72" fontSize="11" fontFamily="monospace" fill="#3F3D37">date_heure</text>
          <text x="14" y="90" fontSize="11" fontFamily="monospace" fill="#3F3D37">statut</text>
        </g>

        {/* Entity: CONSULTATION */}
        <g transform="translate(500, 102)">
          <rect width="135" height="104" rx="2" fill="#FBFAF6" stroke="#131312" strokeWidth="1.4" />
          <rect width="135" height="26" fill="#131312" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#F6F4EE">CONSULTATION</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#131312">id_consult</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="#3F3D37">diagnostic</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="#3F3D37">ordonnance</text>
        </g>

        {/* Entity: PAIEMENT */}
        <g transform="translate(675, 102)">
          <rect width="130" height="104" rx="2" fill="#FBFAF6" stroke="#131312" strokeWidth="1.4" />
          <rect width="130" height="26" fill="#131312" />
          <text x="10" y="17" fontSize="11" fontWeight="700" fontFamily="monospace" fill="#F6F4EE">PAIEMENT</text>
          <text x="10" y="46" fontSize="11" fontFamily="monospace" textDecoration="underline" fill="#131312">id_paiement</text>
          <text x="10" y="65" fontSize="11" fontFamily="monospace" fill="#3F3D37">montant_fcfa</text>
          <text x="10" y="84" fontSize="11" fontFamily="monospace" fill="#3F3D37">canal_mm</text>
        </g>
      </svg>
    </div>
  );
}

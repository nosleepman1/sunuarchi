import { useState } from "react";
import {
  AlertCircle,
  BookOpenCheck,
  Cloud,
  Cpu,
  FolderTree,
  Gauge,
  Layers,
  Loader2,
  RefreshCw,
  Shield,
  ZoomIn,
  ZoomOut,
} from "lucide-react";

import { generateTechArchitecture } from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  AnalysisBundle,
  ProviderKind,
} from "../../../shared/schemas/sunuarchi";
import { MermaidCanvas } from "../../diagrams/components/MermaidCanvas";

const STACK_PRESETS: readonly string[] = [
  "Recommandation optimale libre",
  "Next.js + NestJS + PostgreSQL + Redis",
  "Laravel 11 + Vue 3 + PostgreSQL + Redis",
  "Django / FastAPI + React + PostgreSQL + Celery",
  "Spring Boot + Angular + PostgreSQL + Redis",
  "Flutter Mobile + Go / Rust API + PostgreSQL",
];

interface TechArchitectureViewProps {
  bundle: AnalysisBundle;
  selectedProvider: ProviderKind | null;
  onBundleUpdated?: (updated: AnalysisBundle) => void;
}

export function TechArchitectureView({
  bundle,
  selectedProvider,
  onBundleUpdated,
}: TechArchitectureViewProps) {
  const arch = bundle.model.tech_architecture ?? null;
  const [stackPreference, setStackPreference] = useState("");
  const [isGenerating, setIsGenerating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [zoom, setZoom] = useState(100);

  async function handleGenerate(overridePref?: string): Promise<void> {
    const pref = (overridePref ?? stackPreference).trim();
    const effective =
      pref === "Recommandation optimale libre" || pref.length === 0
        ? null
        : pref;
    setIsGenerating(true);
    setError(null);
    try {
      const updated = await generateTechArchitecture(
        bundle.project_id,
        effective,
        selectedProvider
      );
      onBundleUpdated?.(updated);
    } catch (err) {
      setError(
        extractErrorMessage(
          err,
          "Impossible de générer le blueprint d'architecture technique."
        )
      );
    } finally {
      setIsGenerating(false);
    }
  }

  return (
    <div className="space-y-5">
      {/* Top Control & Stack Adapter Strip */}
      <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
        <div className="flex flex-wrap items-start justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-3.5">
          <div className="min-w-0 flex-1">
            <span className="flex items-center gap-1.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--accent)]">
              <Cpu className="h-3.5 w-3.5" /> Agent 05 · Architecte Technique,
              Stack &amp; Cloud
            </span>
            <h3 className="mt-1 text-base font-bold tracking-tight text-[var(--ink)]">
              {arch
                ? arch.architecture_style
                : "Blueprint Technique & Stack non encore généré"}
            </h3>
            {arch?.architecture_rationale && (
              <p className="mt-1 text-xs leading-relaxed text-[var(--ink-muted)]">
                {arch.architecture_rationale}
              </p>
            )}
          </div>

          {arch?.code_organization && (
            <span className="shrink-0 rounded-full border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 py-1 font-mono text-[10.5px] font-medium text-[var(--ink-muted)]">
              {arch.code_organization}
            </span>
          )}
        </div>

        <div className="space-y-2.5 p-4 text-xs">
          <div className="flex flex-wrap gap-1.5">
            {STACK_PRESETS.map((preset) => (
              <button
                key={preset}
                type="button"
                disabled={isGenerating}
                onClick={() => {
                  setStackPreference(
                    preset === "Recommandation optimale libre" ? "" : preset
                  );
                }}
                className="rounded-full border border-[var(--border)] bg-[var(--bg-subtle)]/60 px-2.5 py-1 text-[11px] text-[var(--ink-muted)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink)] disabled:opacity-40"
              >
                {preset}
              </button>
            ))}
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <input
              type="text"
              value={stackPreference}
              disabled={isGenerating}
              onChange={(e) => setStackPreference(e.target.value)}
              placeholder="Optionnel : imposer une stack (ex. Next.js + NestJS + PostgreSQL + Redis, ou laisser vide pour le choix optimal)…"
              className="min-w-[240px] flex-1 rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:border-[var(--accent)] focus:bg-[var(--bg-panel)] focus:outline-none"
            />
            <button
              type="button"
              disabled={isGenerating}
              onClick={() => void handleGenerate()}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-3.5 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
            >
              {isGenerating ? (
                <>
                  <Loader2 className="h-3.5 w-3.5 animate-spin" /> Analyse
                  stack…
                </>
              ) : (
                <>
                  <RefreshCw className="h-3.5 w-3.5" />
                  <span>{arch ? "Adapter la stack" : "Générer le blueprint"}</span>
                </>
              )}
            </button>
          </div>
        </div>
      </section>

      {error && (
        <div className="flex items-start gap-2 rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-2.5 text-xs text-[var(--err)]">
          <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {!arch ? (
        <div className="rounded-xl border border-dashed border-[var(--border-strong)] bg-[var(--bg-panel)] p-8 text-center text-xs text-[var(--ink-muted)]">
          Cliquez sur <strong>Générer le blueprint</strong> pour obtenir le
          diagramme d&apos;architecture système, la matrice Front/Back/BDD/Cache
          Redis justifiée, les ADR et les coûts Cloud mensuels pour{" "}
          <strong className="text-[var(--ink)]">{bundle.model.name}</strong>.
        </div>
      ) : (
        <>
          {/* System Architecture Mermaid Diagram */}
          {arch.architecture_mermaid && (
            <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
              <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-2.5">
                <span className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
                  <Layers className="h-3.5 w-3.5 text-[var(--accent)]" />
                  Diagramme d&apos;Architecture Système &amp; Flux
                </span>
                <div className="flex items-center rounded-md border border-[var(--border)] bg-[var(--bg-panel)] p-0.5">
                  <button
                    type="button"
                    aria-label="Dézoomer"
                    onClick={() => setZoom((z) => Math.max(60, z - 15))}
                    className="rounded p-1 text-[var(--ink-muted)] hover:text-[var(--ink)]"
                  >
                    <ZoomOut className="h-3.5 w-3.5" />
                  </button>
                  <span className="min-w-[38px] text-center font-mono text-[10px] text-[var(--ink-muted)] tabular-nums">
                    {zoom}%
                  </span>
                  <button
                    type="button"
                    aria-label="Zoomer"
                    onClick={() => setZoom((z) => Math.min(180, z + 15))}
                    className="rounded p-1 text-[var(--ink-muted)] hover:text-[var(--ink)]"
                  >
                    <ZoomIn className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>
              <div className="p-3">
                <MermaidCanvas
                  definition={arch.architecture_mermaid}
                  zoomPercent={zoom}
                />
              </div>
            </section>
          )}

          {/* Stack Matrix Table */}
          {arch.layers.length > 0 && (
            <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
              <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-2.5">
                <span className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
                  <Cpu className="h-3.5 w-3.5 text-[var(--accent)]" /> Matrice
                  Stack &amp; Infrastructure Justifiée
                </span>
                <span className="font-mono text-[10px] text-[var(--ink-faint)]">
                  {arch.layers.length} couches
                </span>
              </div>
              <div className="divide-y divide-[var(--border)]">
                {arch.layers.map((item) => (
                  <div
                    key={`${item.layer}-${item.technology}`}
                    className="grid grid-cols-1 gap-2 p-3.5 text-xs md:grid-cols-12"
                  >
                    <div className="md:col-span-3">
                      <div className="font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--ink-faint)]">
                        {item.layer}
                      </div>
                      <div className="mt-0.5 flex flex-wrap items-center gap-1.5 font-semibold text-[var(--ink)]">
                        <span>{item.technology}</span>
                        {item.optional && (
                          <span className="rounded border border-[var(--border)] px-1.5 py-0.5 font-mono text-[9px] text-[var(--ink-faint)]">
                            Phase scale
                          </span>
                        )}
                      </div>
                    </div>
                    <div className="space-y-1 md:col-span-6">
                      {item.purpose && (
                        <div className="font-medium text-[var(--ink)]">
                          {item.purpose}
                        </div>
                      )}
                      {item.justification && (
                        <p className="text-[11.5px] leading-relaxed text-[var(--ink-muted)]">
                          {item.justification}
                        </p>
                      )}
                    </div>
                    <div className="md:col-span-3">
                      {item.rejected_alternative && (
                        <div className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)]/50 px-2.5 py-1.5 text-[11px]">
                          <span className="block font-mono text-[9.5px] uppercase text-[var(--ink-faint)]">
                            Alternative écartée
                          </span>
                          <span className="text-[var(--ink-muted)]">
                            {item.rejected_alternative}
                          </span>
                        </div>
                      )}
                    </div>
                  </div>
                ))}
              </div>
            </section>
          )}

          {/* Caching (Redis) + Security + Folder Tree */}
          <div className="grid grid-cols-1 gap-4 xl:grid-cols-2">
            <section className="space-y-3 rounded-xl border border-[var(--border)] bg-[var(--bg-panel)] p-4 text-xs">
              <div>
                <div className="flex items-center gap-1.5 font-bold text-[var(--ink)]">
                  <Gauge className="h-3.5 w-3.5 text-[var(--accent)]" />
                  Stratégie Cache (Redis &amp; Performances)
                </div>
                <p className="mt-1.5 leading-relaxed text-[var(--ink-muted)]">
                  {arch.caching_strategy ||
                    "Cache applicatif standard selon la charge."}
                </p>
              </div>

              {arch.security_controls.length > 0 && (
                <div className="border-t border-[var(--border)] pt-3">
                  <div className="flex items-center gap-1.5 font-bold text-[var(--ink)]">
                    <Shield className="h-3.5 w-3.5 text-[var(--ok)]" />
                    Contrôles de Sécurité
                  </div>
                  <ul className="mt-1.5 space-y-1 text-[11.5px] text-[var(--ink-muted)]">
                    {arch.security_controls.map((sec) => (
                      <li key={sec} className="flex items-start gap-1.5">
                        <span className="mt-1.5 h-1 w-1 shrink-0 rounded-full bg-[var(--ok)]" />
                        <span>{sec}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              )}

              {arch.scalability_notes.length > 0 && (
                <div className="border-t border-[var(--border)] pt-3">
                  <div className="font-bold text-[var(--ink)]">
                    Plan de Scalabilité
                  </div>
                  <ul className="mt-1.5 space-y-1 text-[11.5px] text-[var(--ink-muted)]">
                    {arch.scalability_notes.map((note) => (
                      <li key={note} className="flex items-start gap-1.5">
                        <span className="mt-1.5 h-1 w-1 shrink-0 rounded-full bg-[var(--accent)]" />
                        <span>{note}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </section>

            {arch.folder_tree && (
              <section className="flex flex-col overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
                <div className="flex items-center gap-1.5 border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-2.5 text-xs font-bold text-[var(--ink)]">
                  <FolderTree className="h-3.5 w-3.5 text-[var(--accent)]" />
                  Arborescence Cible du Dépôt
                </div>
                <pre className="flex-1 overflow-auto p-4 font-mono text-[11px] leading-relaxed text-[var(--ink)]">
                  {arch.folder_tree}
                </pre>
              </section>
            )}
          </div>

          {/* Architecture Decision Records (ADRs) */}
          {arch.adrs.length > 0 && (
            <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
              <div className="flex items-center gap-1.5 border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-2.5 text-xs font-bold text-[var(--ink)]">
                <BookOpenCheck className="h-3.5 w-3.5 text-[var(--accent)]" />
                Architecture Decision Records (ADR)
              </div>
              <div className="divide-y divide-[var(--border)]">
                {arch.adrs.map((adr) => (
                  <article key={adr.id} className="space-y-1 p-4 text-xs">
                    <div className="flex items-center gap-2">
                      <code className="rounded border border-[var(--accent-border)] bg-[var(--accent-soft)] px-1.5 py-0.5 font-mono text-[10px] font-bold text-[var(--accent)]">
                        {adr.id}
                      </code>
                      <h4 className="font-semibold text-[var(--ink)]">
                        {adr.title}
                      </h4>
                    </div>
                    <p className="text-[11.5px] text-[var(--ink)]">
                      <span className="font-medium">Décision :</span>{" "}
                      {adr.decision}
                    </p>
                    <p className="text-[11.5px] text-[var(--ink-muted)]">
                      <span className="font-medium text-[var(--ink)]">
                        Pourquoi :
                      </span>{" "}
                      {adr.rationale}
                    </p>
                    {adr.trade_off && (
                      <p className="text-[11px] text-[var(--ink-faint)]">
                        <span className="font-medium">Compromis :</span>{" "}
                        {adr.trade_off}
                      </p>
                    )}
                  </article>
                ))}
              </div>
            </section>
          )}

          {/* Monthly Hosting Estimates */}
          {arch.hosting_estimates.length > 0 && (
            <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
              <div className="flex items-center gap-1.5 border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 px-4 py-2.5 text-xs font-bold text-[var(--ink)]">
                <Cloud className="h-3.5 w-3.5 text-[var(--accent)]" />
                Estimation Infrastructure &amp; Hébergement Mensuel
              </div>
              <div className="grid grid-cols-1 divide-y divide-[var(--border)] md:grid-cols-2 md:divide-x md:divide-y-0">
                {arch.hosting_estimates.map((h) => (
                  <div key={h.environment} className="space-y-1.5 p-4 text-xs">
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-semibold text-[var(--ink)]">
                        {h.environment}
                      </span>
                      <span className="font-mono text-[11px] font-bold text-[var(--accent)] tabular-nums">
                        {h.monthly_fcfa || h.monthly_usd}
                      </span>
                    </div>
                    <div className="font-mono text-[11px] text-[var(--ink-muted)]">
                      {h.provider_stack}
                    </div>
                    {h.monthly_usd && h.monthly_fcfa && (
                      <div className="font-mono text-[10.5px] text-[var(--ink-faint)] tabular-nums">
                        Équivalent : {h.monthly_usd}
                      </div>
                    )}
                    {h.notes && (
                      <p className="text-[11px] text-[var(--ink-muted)]">
                        {h.notes}
                      </p>
                    )}
                  </div>
                ))}
              </div>
            </section>
          )}
        </>
      )}
    </div>
  );
}

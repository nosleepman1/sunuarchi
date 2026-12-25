import type { ShowcaseDossier } from "@/features/showcase/schemas/showcase.schema";

interface DossierMetricsStripProps {
  readonly dossier: ShowcaseDossier;
}

export function DossierMetricsStrip({ dossier }: DossierMetricsStripProps) {
  const metrics = [
    {
      label: "Entités MCD",
      value: `${dossier.entitiesCount}`,
      sub: "Normalisé 3FN",
    },
    {
      label: "Sandbox SQLite",
      value: `${dossier.tablesValidated}/${dossier.tablesValidated}`,
      sub: "FK vérifiées",
    },
    {
      label: "Durée estimée",
      value: `${dossier.totalDays} j·h`,
      sub: `${dossier.sprints.length} sprints`,
    },
    {
      label: "Fourchette budget",
      value: `${(dossier.estimateMinFcfa / 1_000_000).toFixed(2).replace(".", ",")}M`,
      sub: `à ${(dossier.estimateMaxFcfa / 1_000_000).toFixed(1).replace(".", ",")}M FCFA`,
    },
  ] as const;

  return (
    <dl className="grid grid-cols-2 divide-x divide-y divide-[var(--border)] border-b border-[var(--border)] bg-[var(--bg-subtle)]/50 sm:grid-cols-4 sm:divide-y-0">
      {metrics.map((item) => (
        <div key={item.label} className="px-4 py-3">
          <dt className="font-mono text-[10px] uppercase tracking-[0.12em] text-[var(--ink-muted)]">
            {item.label}
          </dt>
          <dd className="mt-1 font-mono text-base font-semibold text-[var(--ink)] tabular-nums">
            {item.value}
          </dd>
          <p className="font-mono text-[10px] text-[var(--ink-muted)]">
            {item.sub}
          </p>
        </div>
      ))}
    </dl>
  );
}

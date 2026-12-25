import { SectionIndex } from "@/shared/components/SectionIndex";

const PIPELINE_AGENTS = [
  {
    index: "01",
    role: "Orchestrateur",
    summary:
      "Normalise le brief texte ou dicté à la voix, lève les ambiguïtés métier, structure le modèle de projet et pilote les itérations multi-tours versionnées.",
    guarantee: "Contrat JSON strict · Historique versionné v1 → vN",
  },
  {
    index: "02",
    role: "Architecte Merise & UML",
    summary:
      "Génère les entités normalisées en 3FN, les associations et cardinalités Merise (0,n / 1,1), le rendu vectoriel MCD SVG ainsi que les vues UML Mermaid, PlantUML et StarUML.",
    guarantee: "8 vues d'architecture cohérentes à partir d'un seul modèle",
  },
  {
    index: "03",
    role: "Ingénieur Base de Données",
    summary:
      "Compile le MLD en DDL SQLite, l'exécute réellement dans un bac à sable en mémoire avec intégrité référentielle activée et répare automatiquement toute erreur SQL.",
    guarantee: "PRAGMA foreign_keys = ON · Boucle d'auto-correction réelle",
  },
  {
    index: "04",
    role: "Chef de Projet & Ops",
    summary:
      "Découpe le projet en sprints P0/P1/P2 chiffrés en jours-homme et FCFA, génère un dossier imprimable et prépare la synchronisation sur vos outils d'équipe.",
    guarantee: "Aperçu Dry-Run obligatoire · Validation humaine (HITL)",
  },
] as const;

export function AgentPipelineSection() {
  return (
    <section id="pipeline" className="border-b border-[var(--border)]">
      <div className="mx-auto max-w-6xl px-5 py-16 sm:px-8 sm:py-24">
        <SectionIndex index="02" label="Architecture multi-agents" />

        <div className="mt-6 grid grid-cols-1 gap-6 lg:grid-cols-12">
          <div className="lg:col-span-5">
            <h2 className="font-serif text-3xl leading-[1.08] tracking-tight text-[var(--ink)] sm:text-4xl">
              Quatre agents déterministes, pas un simple chat générique.
            </h2>
          </div>
          <div className="lg:col-span-7">
            <p className="text-[15px] leading-relaxed text-[var(--ink-secondary)]">
              Chaque étape dispose d&apos;un périmètre strict et d&apos;un contrôle
              d&apos;intégrité vérifiable. Lorsqu&apos;un modèle évolue au tour suivant
              (&laquo; ajoute la gestion des avoirs et des remboursements &raquo;),
              l&apos;ensemble des diagrammes, du SQL et des sprints se régénère de
              façon atomique.
            </p>
          </div>
        </div>

        <ol className="mt-12 divide-y divide-[var(--border)] border-y border-[var(--border)]">
          {PIPELINE_AGENTS.map((agent) => (
            <li
              key={agent.index}
              className="grid grid-cols-1 gap-4 py-7 md:grid-cols-12 md:items-baseline"
            >
              <div className="flex items-baseline gap-4 md:col-span-4">
                <span className="font-mono text-xs font-medium text-[var(--accent)] tabular-nums">
                  {agent.index}
                </span>
                <h3 className="text-base font-semibold tracking-tight text-[var(--ink)]">
                  {agent.role}
                </h3>
              </div>

              <p className="text-sm leading-relaxed text-[var(--ink-secondary)] md:col-span-5">
                {agent.summary}
              </p>

              <p className="font-mono text-[11px] leading-relaxed text-[var(--ink-muted)] md:col-span-3 md:text-right">
                {agent.guarantee}
              </p>
            </li>
          ))}
        </ol>
      </div>
    </section>
  );
}

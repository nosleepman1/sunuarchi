const PIPELINE_AGENTS = [
  {
    step: "01",
    role: "Orchestrateur & Cadrage Q&R",
    summary:
      "Comprend un brief écrit ou dicté à la voix, pose des questions ciblées avec options recommandées avant de bâtir et pilote les itérations multi-tours (v1 → vN).",
    meta: "Questions interactives · Itération v1 → vN",
  },
  {
    step: "02",
    role: "Architecte Merise & UML",
    summary:
      "Décompose les domaines métier complexes, produit jusqu'à 30+ entités normalisées 3FN, le MCD SVG vectoriel adaptatif ainsi que UML Mermaid, PlantUML et StarUML.",
    meta: "8 diagrammes synchronisés sur un modèle unique",
  },
  {
    step: "03",
    role: "Ingénieur Base de Données",
    summary:
      "Compile le MLD en DDL SQLite, l'exécute réellement en mémoire avec clés étrangères actives, insère des jeux de test cohérents et auto-répare toute erreur.",
    meta: "PRAGMA foreign_keys = ON · Auto-réparation réelle",
  },
  {
    step: "04",
    role: "Chef de Projet, Backlog & Devis",
    summary:
      "Découpe le projet en Epics, tickets granulaires avec sous-tâches, story points et assignation email, puis génère un Devis PDF A4 pro (FCFA/EUR/USD).",
    meta: "Devis PDF A4 · Dry-Run & validation HITL",
  },
  {
    step: "05",
    role: "Architecte Technique, Stack & Cloud",
    summary:
      "Recommande l'architecture logicielle, la stack Front/Back/BDD, la stratégie de cache Redis, 5 ADR justifiés, l'arborescence et le budget hébergement mensuel.",
    meta: "Stack · Cache Redis · ADR · Pack Ready-to-Code",
  },
] as const;

export function AgentPipelineSection() {
  return (
    <section id="architecture" className="bg-[var(--bg)] py-20 sm:py-28">
      <div className="mx-auto max-w-6xl px-5 sm:px-8">
        <div className="max-w-2xl">
          <p className="text-sm font-medium text-[var(--accent)]">
            Pipeline multi-agents
          </p>
          <h2 className="mt-2 font-display text-3xl leading-[1.1] font-semibold tracking-[-0.03em] text-[var(--ink)] sm:text-[42px]">
            Cinq agents spécialisés qui vérifient leur propre travail.
          </h2>
          <p className="mt-4 text-base leading-relaxed text-[var(--ink-secondary)]">
            Chaque étape applique un contrôle d&apos;intégrité concret. Quand vous
            affinez un besoin au tour suivant, l&apos;ensemble du modèle, du schéma
            SQLite et du backlog reste parfaitement aligné.
          </p>
        </div>

        <ol className="mt-14 divide-y divide-[var(--border)] border-y border-[var(--border)]">
          {PIPELINE_AGENTS.map((agent) => (
            <li
              key={agent.step}
              className="grid grid-cols-1 gap-4 py-8 md:grid-cols-12 md:items-baseline"
            >
              <div className="flex items-baseline gap-4 md:col-span-4">
                <span className="font-mono text-xs font-medium text-[var(--ink-muted)] tabular-nums">
                  {agent.step}
                </span>
                <h3 className="font-display text-lg font-semibold tracking-[-0.02em] text-[var(--ink)]">
                  {agent.role}
                </h3>
              </div>

              <p className="text-[14.5px] leading-relaxed text-[var(--ink-secondary)] md:col-span-5">
                {agent.summary}
              </p>

              <p className="font-mono text-[11.5px] text-[var(--ink-muted)] md:col-span-3 md:text-right">
                {agent.meta}
              </p>
            </li>
          ))}
        </ol>
      </div>
    </section>
  );
}

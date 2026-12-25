import Link from "next/link";
import { ArrowRight, Code2, Laptop, Terminal } from "lucide-react";

const SURFACES = [
  {
    title: "Application Desktop Native",
    runtime: "Tauri v2 · Rust · SQLite embarqué",
    icon: Laptop,
    description:
      "Poste de travail autonome avec dictée vocale, studio visuel d'artefacts, itérations multi-tours, export Dossier PDF et OAuth 1-clic.",
    points: [
      "Assistant de démarrage en 30 secondes",
      "Diagnostic live des fournisseurs LLM & Ollama",
      "Historique local persistant, renommage et suppression",
    ],
  },
  {
    title: "Serveur MCP Natif",
    runtime: "JSON-RPC 2.0 (stdio) · Claude Code · Cursor · Antigravity",
    icon: Terminal,
    description:
      "Connectez directement le moteur Rust SunuArchi à votre agent de code pour générer des MCD Merise ou valider un schéma SQLite à la volée.",
    points: [
      "Binaire sunuarchi-mcp autonome",
      "Lecture automatique de votre configuration locale",
      "Même moteur de validation que l'app Desktop",
    ],
  },
  {
    title: "Extension VS Code",
    runtime: "TypeScript strict · Zod · Palette de commandes",
    icon: Code2,
    description:
      "Lancez une analyse directement depuis VS Code et écrivez schema.sql, mcd.svg et vos sprints dans votre dépôt sans changer de fenêtre.",
    points: [
      "Validation Zod des réponses API locales",
      "Écriture directe dans le workspace ouvert",
      "Synchronisation GitHub Issues et Trello intégrée",
    ],
  },
] as const;

export function SurfacesBand() {
  return (
    <section id="surfaces" className="bg-white py-8 sm:py-12">
      <div className="mx-auto max-w-6xl px-4 sm:px-8">
        <div className="overflow-hidden rounded-[28px] bg-[#111214] px-6 py-16 text-[var(--ink-on-dark)] sm:px-12 sm:py-20">
          <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
            <div className="max-w-2xl">
              <p className="text-sm font-medium text-[#60a5fa]">
                Un noyau Rust · Trois surfaces
              </p>
              <h2 className="mt-2 font-display text-3xl leading-[1.1] font-semibold tracking-[-0.03em] text-white sm:text-[40px]">
                Conçu pour travailler là où vous codez déjà.
              </h2>
            </div>

            <Link
              href="/download/"
              className="inline-flex h-10 shrink-0 items-center gap-2 rounded-full bg-white px-5 text-xs font-medium text-[#111214] transition-[transform,background-color] duration-150 ease-out hover:bg-[#e5e8ec] active:scale-[0.97]"
            >
              <span>Voir les téléchargements</span>
              <ArrowRight className="h-3.5 w-3.5" strokeWidth={1.75} />
            </Link>
          </div>

          <div className="mt-12 grid grid-cols-1 gap-6 lg:grid-cols-3">
            {SURFACES.map((surface) => {
              const Icon = surface.icon;
              return (
                <article
                  key={surface.title}
                  className="flex flex-col justify-between rounded-2xl border border-white/10 bg-white/[0.03] p-6"
                >
                  <div>
                    <Icon
                      className="h-5 w-5 text-white"
                      strokeWidth={1.6}
                    />
                    <h3 className="mt-5 font-display text-lg font-semibold tracking-[-0.02em] text-white">
                      {surface.title}
                    </h3>
                    <p className="mt-1 font-mono text-[11px] text-[var(--ink-on-dark-muted)]">
                      {surface.runtime}
                    </p>
                    <p className="mt-4 text-sm leading-relaxed text-[var(--ink-on-dark-muted)]">
                      {surface.description}
                    </p>
                  </div>

                  <ul className="mt-6 space-y-2 border-t border-white/10 pt-5 text-xs text-[var(--ink-on-dark)]">
                    {surface.points.map((point) => (
                      <li key={point} className="flex items-start gap-2.5">
                        <span
                          aria-hidden="true"
                          className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-[#60a5fa]"
                        />
                        <span>{point}</span>
                      </li>
                    ))}
                  </ul>
                </article>
              );
            })}
          </div>
        </div>
      </div>
    </section>
  );
}

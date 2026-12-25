import Link from "next/link";
import { ArrowRight, Code2, Laptop, Terminal } from "lucide-react";

import { SectionIndex } from "@/shared/components/SectionIndex";

const SURFACES = [
  {
    code: "SURFACE A",
    title: "Application Desktop Native",
    runtime: "Tauri v2 · Rust · SQLite embarqué",
    icon: Laptop,
    description:
      "Un poste de travail autonome pour étudiants et architectes : dictée vocale, studio d'artefacts visuel, itération multi-tours, export Dossier PDF et connexion OAuth 1-clic.",
    points: [
      "Onboarding guidé dès le premier lancement",
      "Test en direct des clés LLM et d'Ollama local",
      "Historique SQLite persistant, renommage et suppression",
    ],
  },
  {
    code: "SURFACE B",
    title: "Serveur MCP Natif (stdio)",
    runtime: "JSON-RPC 2.0 · Claude Code · Cursor · Antigravity",
    icon: Terminal,
    description:
      "Branchez SunuArchi directement dans votre agent de code préféré. Vos assistants appellent le même moteur Rust pour valider un schéma SQLite ou produire un MCD Merise.",
    points: [
      "Binaire autonome sunuarchi-mcp sans serveur tiers",
      "Auto-détection de la configuration %LOCALAPPDATA%",
      "Zéro duplication de logique métier entre CLI et UI",
    ],
  },
  {
    code: "SURFACE C",
    title: "Extension VS Code",
    runtime: "TypeScript strict · Zod · Palette de commandes",
    icon: Code2,
    description:
      "Restez dans votre éditeur : lancez une analyse depuis la palette VS Code et écrivez directement les diagrammes, le DDL SQL et les tâches de sprint dans votre dépôt.",
    points: [
      "Validation runtime complète des payloads API",
      "Génération directe dans le workspace courant",
      "Synchronisation GitHub Issues et Trello sans quitter l'IDE",
    ],
  },
] as const;

export function SurfacesBand() {
  return (
    <section
      id="surfaces"
      className="bg-[var(--bg-ink)] text-[var(--ink-on-dark)]"
    >
      <div className="mx-auto max-w-6xl px-5 py-16 sm:px-8 sm:py-24">
        <SectionIndex index="03" label="Trois surfaces · Un seul noyau Rust" inverted />

        <div className="mt-6 flex flex-col justify-between gap-6 md:flex-row md:items-end">
          <h2 className="max-w-2xl font-serif text-3xl leading-[1.08] tracking-tight sm:text-4xl">
            Utilisez SunuArchi en bureau autonome, dans VS Code ou en outil MCP.
          </h2>
          <Link
            href="/download/"
            className="inline-flex items-center gap-2 font-mono text-xs text-[var(--ink-on-dark)] underline decoration-[var(--border-dark)] underline-offset-4 transition-colors hover:decoration-[var(--ink-on-dark)]"
          >
            <span>Voir tous les téléchargements</span>
            <ArrowRight className="h-3.5 w-3.5" strokeWidth={1.5} />
          </Link>
        </div>

        <div className="mt-12 grid grid-cols-1 divide-y divide-[var(--border-dark)] border-y border-[var(--border-dark)] lg:grid-cols-3 lg:divide-x lg:divide-y-0">
          {SURFACES.map((surface) => {
            const Icon = surface.icon;
            return (
              <article
                key={surface.code}
                className="flex flex-col justify-between py-8 lg:px-7 lg:first:pl-0 lg:last:pr-0"
              >
                <div>
                  <div className="flex items-center justify-between font-mono text-[10px] uppercase tracking-[0.14em] text-[var(--ink-on-dark-muted)]">
                    <span>{surface.code}</span>
                    <Icon className="h-4 w-4 text-[var(--ink-on-dark)]" strokeWidth={1.5} />
                  </div>
                  <h3 className="mt-4 text-lg font-semibold tracking-tight text-[var(--ink-on-dark)]">
                    {surface.title}
                  </h3>
                  <p className="mt-1 font-mono text-[11px] text-[var(--ink-on-dark-muted)]">
                    {surface.runtime}
                  </p>
                  <p className="mt-4 text-sm leading-relaxed text-[var(--ink-on-dark-muted)]">
                    {surface.description}
                  </p>
                </div>

                <ul className="mt-6 space-y-2 border-t border-[var(--border-dark)] pt-5 text-xs text-[var(--ink-on-dark)]">
                  {surface.points.map((point) => (
                    <li key={point} className="flex items-start gap-2.5">
                      <span
                        aria-hidden="true"
                        className="mt-1.5 h-1 w-1 shrink-0 bg-[var(--accent)]"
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
    </section>
  );
}

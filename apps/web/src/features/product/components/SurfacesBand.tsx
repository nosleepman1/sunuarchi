import Link from "next/link";
import { ArrowRight, Code2, Laptop, Smartphone, Terminal } from "lucide-react";

const SURFACES = [
  {
    title: "Application Desktop Native",
    runtime: "Tauri v2 · Rust · SQLite embarqué",
    icon: Laptop,
    description:
      "Poste de travail complet avec cadrage Q&R interactif, dictée vocale, 5 vues d'artefacts, Devis PDF A4 Swiss-Editorial et export Ready-to-Code.",
    points: [
      "Assistant de démarrage & diagnostic LLM en direct",
      "Architecture technique, cache Redis & ADR (Agent 05)",
      "Synchronisation Trello, ClickUp, GitHub, Slack & Gmail",
    ],
  },
  {
    title: "Pilotage Mobile Remote PWA",
    runtime: "QR Code · SSE temps réel · Tunnel HTTPS 4G",
    icon: Smartphone,
    description:
      "Pilotez les 5 agents qui tournent sur votre PC directement depuis votre téléphone : cadrage Q&R au pouce, suivi live et inspection zoomable du MCD.",
    points: [
      "Appairage sécurisé par QR Code & cookie HttpOnly",
      "Accès complet : MCD zoomable, Arch/Stack & Ready-to-Code",
      "Dictée vocale Whisper sur tunnel chiffré 4G/5G",
    ],
  },
  {
    title: "Serveur MCP Natif",
    runtime: "JSON-RPC 2.0 (stdio) · Claude Code · Cursor · Antigravity",
    icon: Terminal,
    description:
      "Connectez directement le moteur Rust SunuArchi à votre agent de code pour générer des MCD Merise, valider un SQLite ou exporter le pack Ready-to-Code.",
    points: [
      "Binaire sunuarchi-mcp autonome",
      "Génération AGENTS.md, CLAUDE.md, Prisma & OpenAPI",
      "Même moteur de validation que l'app Desktop",
    ],
  },
  {
    title: "Extension VS Code",
    runtime: "TypeScript strict · Zod · Palette de commandes",
    icon: Code2,
    description:
      "Lancez une analyse directement depuis VS Code et écrivez schema.sql, mcd.svg et votre pack Ready-to-Code dans votre dépôt sans changer de fenêtre.",
    points: [
      "Validation Zod des réponses API locales",
      "Écriture directe dans le workspace ouvert",
      "Synchronisation GitHub Issues et Trello intégrée",
    ],
  },
] as const;

export function SurfacesBand() {
  return (
    <section
      id="surfaces"
      className="border-y border-[var(--border)] bg-[var(--bg-subtle)] py-20 sm:py-28"
    >
      <div className="mx-auto max-w-6xl px-5 sm:px-8">
        <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
          <div className="max-w-2xl">
            <p className="text-sm font-medium text-[var(--accent)]">
              Un noyau Rust · Quatre surfaces
            </p>
            <h2 className="mt-2 font-display text-3xl leading-[1.1] font-semibold tracking-[-0.03em] text-[var(--ink)] sm:text-[40px]">
              Conçu pour travailler là où vous codez déjà.
            </h2>
          </div>

          <Link
            href="/download/"
            className="inline-flex h-10 shrink-0 items-center gap-2 rounded-full border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-5 text-xs font-medium text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-pill)] active:scale-[0.97]"
          >
            <span>Voir les téléchargements</span>
            <ArrowRight className="h-3.5 w-3.5" strokeWidth={1.75} />
          </Link>
        </div>

        <div className="mt-12 grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-4">
          {SURFACES.map((surface) => {
            const Icon = surface.icon;
            return (
              <article
                key={surface.title}
                className="flex flex-col justify-between rounded-2xl border border-[var(--border)] bg-[var(--bg-elevated)] p-6 shadow-[0_1px_3px_rgba(0,0,0,0.06)]"
              >
                <div>
                  <Icon
                    className="h-5 w-5 text-[var(--ink)]"
                    strokeWidth={1.6}
                  />
                  <h3 className="mt-5 font-display text-lg font-semibold tracking-[-0.02em] text-[var(--ink)]">
                    {surface.title}
                  </h3>
                  <p className="mt-1 font-mono text-[11px] text-[var(--ink-muted)]">
                    {surface.runtime}
                  </p>
                  <p className="mt-4 text-sm leading-relaxed text-[var(--ink-secondary)]">
                    {surface.description}
                  </p>
                </div>

                <ul className="mt-6 space-y-2 border-t border-[var(--border)] pt-5 text-xs text-[var(--ink-secondary)]">
                  {surface.points.map((point) => (
                    <li key={point} className="flex items-start gap-2.5">
                      <span
                        aria-hidden="true"
                        className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--accent)]"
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

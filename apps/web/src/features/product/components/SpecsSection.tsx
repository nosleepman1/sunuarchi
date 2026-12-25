import Link from "next/link";
import { ArrowDownToLine, ArrowRight } from "lucide-react";

const CAPABILITIES = [
  {
    title: "Routeur Multi-LLM résilient",
    detail:
      "Compatible Groq (gratuit & instantané), DeepSeek, Gemini, Claude, OpenAI et Ollama local avec bascule automatique en cas de quota.",
  },
  {
    title: "Connexions OAuth en 1 clic",
    detail:
      "GitHub Device Flow avec sélecteur de dépôts et Trello OAuth loopback local : connectez vos outils sans manipuler de jetons manuels.",
  },
  {
    title: "Connecteurs d'équipe maîtrisés",
    detail:
      "Export vers GitHub Issues, Trello, ClickUp, Slack et Gmail protégé par aperçu Dry-Run systématique et confirmation humaine.",
  },
  {
    title: "Exécution locale-first",
    detail:
      "Base SQLite embarquée sur votre poste, zéro télémétrie, clés API stockées uniquement en local et fonctionnement possible hors-ligne.",
  },
] as const;

export function SpecsSection() {
  return (
    <section className="bg-[var(--bg)] py-20 sm:py-28">
      <div className="mx-auto max-w-6xl px-5 sm:px-8">
        <div className="grid grid-cols-1 gap-12 lg:grid-cols-12">
          <div className="lg:col-span-5">
            <p className="text-sm font-medium text-[var(--accent)]">
              Fiabilité &amp; souveraineté
            </p>
            <h2 className="mt-2 font-display text-3xl leading-[1.1] font-semibold tracking-[-0.03em] text-[var(--ink)] sm:text-[40px]">
              Simple pour démarrer. Rigoureux pour livrer.
            </h2>
            <p className="mt-4 text-base leading-relaxed text-[var(--ink-secondary)]">
              Pensé autant pour l&apos;étudiant qui modélise son premier projet que
              pour les équipes qui exigent des schémas SQL exécutables et des
              exports traçables.
            </p>
          </div>

          <dl className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:col-span-7">
            {CAPABILITIES.map((item) => (
              <div
                key={item.title}
                className="rounded-2xl border border-[var(--border)] bg-[var(--bg-subtle)]/70 p-6"
              >
                <dt className="font-display text-base font-semibold tracking-[-0.015em] text-[var(--ink)]">
                  {item.title}
                </dt>
                <dd className="mt-2 text-sm leading-relaxed text-[var(--ink-secondary)]">
                  {item.detail}
                </dd>
              </div>
            ))}
          </dl>
        </div>

        {/* Calm Antigravity-style Final CTA */}
        <div className="mt-20 rounded-[24px] border border-[var(--border)] bg-[var(--bg-subtle)] px-6 py-14 text-center sm:px-12">
          <h2 className="mx-auto max-w-2xl font-display text-3xl font-semibold tracking-[-0.03em] text-[var(--ink)] sm:text-4xl">
            Prêt à passer du brief au schéma vérifié ?
          </h2>
          <p className="mx-auto mt-3 max-w-xl text-sm leading-relaxed text-[var(--ink-secondary)] sm:text-base">
            Installez SunuArchi Desktop en moins d&apos;une minute ou connectez-le
            à votre éditeur via VS Code et MCP.
          </p>
          <div className="mt-7 flex flex-wrap items-center justify-center gap-3">
            <Link
              href="/download/"
              className="inline-flex h-11 items-center gap-2 rounded-full bg-[var(--btn-primary-bg)] px-6 text-sm font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.97]"
            >
              <ArrowDownToLine className="h-4 w-4" strokeWidth={1.75} />
              <span>Télécharger SunuArchi</span>
            </Link>
            <Link
              href="/docs/"
              className="inline-flex h-11 items-center gap-2 rounded-full border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-5 text-sm font-medium text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-pill)] active:scale-[0.97]"
            >
              <span>Guide de démarrage</span>
              <ArrowRight className="h-4 w-4" strokeWidth={1.6} />
            </Link>
          </div>
        </div>
      </div>
    </section>
  );
}

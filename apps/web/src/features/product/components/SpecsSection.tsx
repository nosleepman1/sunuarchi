import Link from "next/link";
import { ArrowRight } from "lucide-react";

import { SectionIndex } from "@/shared/components/SectionIndex";

const SPEC_ROWS = [
  {
    category: "Routeur Multi-LLM",
    detail:
      "Groq (gratuit & ultra-rapide), DeepSeek, Gemini, Claude, OpenAI et Ollama en local. Bascule automatique vers un modèle de secours en cas de quota ou d'indisponibilité.",
  },
  {
    category: "Connexion OAuth 1-clic",
    detail:
      "GitHub Device Flow (code à 8 caractères + sélecteur de dépôt) et Trello OAuth loopback local : connectez vos outils sans manipuler de jetons manuels.",
  },
  {
    category: "Connecteurs d'équipe",
    detail:
      "Export vers GitHub Issues, cartes Trello, tâches ClickUp, résumés Slack et brouillons Gmail. Aperçu Dry-Run systématique et confirmation humaine avant tout envoi.",
  },
  {
    category: "Sécurité & souveraineté",
    detail:
      "Vos schémas et sessions restent stockés localement dans SQLite. Aucune clé API ne transite par un serveur intermédiaire ; CSP stricte et chiffrement TLS natif.",
  },
] as const;

export function SpecsSection() {
  return (
    <section className="border-b border-[var(--border)]">
      <div className="mx-auto max-w-6xl px-5 py-16 sm:px-8 sm:py-24">
        <SectionIndex index="04" label="Spécifications & garanties" />

        <div className="mt-6 grid grid-cols-1 gap-10 lg:grid-cols-12">
          <div className="lg:col-span-5">
            <h2 className="font-serif text-3xl leading-[1.08] tracking-tight text-[var(--ink)] sm:text-4xl">
              Conçu pour la rigueur académique comme pour la production.
            </h2>
            <p className="mt-4 text-sm leading-relaxed text-[var(--ink-secondary)]">
              Accessible dès la première année d&apos;études grâce à son assistant
              guidé et suffisamment strict pour les équipes produit qui exigent
              des schémas SQL exécutables et des exports audités.
            </p>
            <div className="mt-7">
              <Link
                href="/docs/"
                className="inline-flex items-center gap-2 rounded-[3px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-4 py-2.5 text-xs font-semibold text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-subtle)] active:scale-[0.97]"
              >
                <span>Lire le guide de démarrage (3 minutes)</span>
                <ArrowRight className="h-3.5 w-3.5" strokeWidth={1.5} />
              </Link>
            </div>
          </div>

          <dl className="divide-y divide-[var(--border)] border-y border-[var(--border)] lg:col-span-7">
            {SPEC_ROWS.map((row) => (
              <div
                key={row.category}
                className="grid grid-cols-1 gap-2 py-5 sm:grid-cols-12 sm:gap-6"
              >
                <dt className="font-mono text-xs font-medium text-[var(--ink)] sm:col-span-4">
                  {row.category}
                </dt>
                <dd className="text-sm leading-relaxed text-[var(--ink-secondary)] sm:col-span-8">
                  {row.detail}
                </dd>
              </div>
            ))}
          </dl>
        </div>
      </div>
    </section>
  );
}

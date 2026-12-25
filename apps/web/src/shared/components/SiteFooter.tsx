import Link from "next/link";

import { SunuArchiMark } from "@/shared/components/SunuArchiMark";

export function SiteFooter() {
  return (
    <footer className="border-t border-[var(--border)] bg-[var(--bg)]">
      <div className="mx-auto max-w-6xl px-5 py-12 sm:px-8">
        <div className="grid grid-cols-1 gap-10 md:grid-cols-12">
          <div className="md:col-span-5">
            <Link
              href="/"
              className="inline-flex items-center gap-2.5 text-[var(--ink)]"
            >
              <SunuArchiMark size={18} />
              <span className="text-sm font-semibold tracking-tight">
                SunuArchi
              </span>
            </Link>
            <p className="mt-3 max-w-sm text-[13px] leading-relaxed text-[var(--ink-muted)]">
              Atelier d&apos;ingénierie logicielle multi-agents en Rust. Modélisation
              Merise &amp; UML, schéma SQLite vérifié en sandbox et planification
              de sprints synchronisée.
            </p>
          </div>

          <div className="md:col-span-2">
            <h2 className="font-mono text-[11px] uppercase tracking-[0.14em] text-[var(--ink-muted)]">
              Produit
            </h2>
            <ul className="mt-3 space-y-2 text-[13px]">
              <li>
                <Link
                  href="/#atelier"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Atelier interactif
                </Link>
              </li>
              <li>
                <Link
                  href="/#pipeline"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Pipeline 4 agents
                </Link>
              </li>
              <li>
                <Link
                  href="/download/"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Téléchargements
                </Link>
              </li>
            </ul>
          </div>

          <div className="md:col-span-2">
            <h2 className="font-mono text-[11px] uppercase tracking-[0.14em] text-[var(--ink-muted)]">
              Ressources
            </h2>
            <ul className="mt-3 space-y-2 text-[13px]">
              <li>
                <Link
                  href="/docs/"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Démarrage rapide
                </Link>
              </li>
              <li>
                <Link
                  href="/docs/#mcp"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Serveur MCP
                </Link>
              </li>
              <li>
                <Link
                  href="/docs/#ollama"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Mode hors-ligne Ollama
                </Link>
              </li>
            </ul>
          </div>

          <div className="md:col-span-3">
            <h2 className="font-mono text-[11px] uppercase tracking-[0.14em] text-[var(--ink-muted)]">
              Code source
            </h2>
            <ul className="mt-3 space-y-2 text-[13px]">
              <li>
                <a
                  href="https://github.com/nosleepman1/sunuarchi"
                  target="_blank"
                  rel="noreferrer"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Dépôt GitHub
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/nosleepman1/sunuarchi/releases"
                  target="_blank"
                  rel="noreferrer"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Notes de version
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/nosleepman1/sunuarchi/issues"
                  target="_blank"
                  rel="noreferrer"
                  className="text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  Signaler un problème
                </a>
              </li>
            </ul>
          </div>
        </div>

        <div className="mt-10 flex flex-col items-start justify-between gap-3 border-t border-[var(--border)] pt-6 font-mono text-[11px] text-[var(--ink-muted)] sm:flex-row sm:items-center">
          <span>SunuArchi · Noyau Rust &amp; SQLite embarqué · Licence MIT</span>
          <span className="tabular-nums">Exécution locale-first · Zéro télémétrie</span>
        </div>
      </div>
    </footer>
  );
}

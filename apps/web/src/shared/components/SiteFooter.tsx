import Link from "next/link";

import { SunuArchiMark } from "@/shared/components/SunuArchiMark";

export function SiteFooter() {
  return (
    <footer className="border-t border-[var(--border)] bg-[var(--bg)]">
      <div className="mx-auto max-w-6xl px-5 py-14 sm:px-8">
        <div className="grid grid-cols-1 gap-10 md:grid-cols-12">
          <div className="md:col-span-5">
            <Link
              href="/"
              className="inline-flex items-center gap-2.5 text-[var(--ink)]"
            >
              <SunuArchiMark size={19} />
              <span className="font-display text-[15px] font-semibold tracking-[-0.02em]">
                SunuArchi
              </span>
            </Link>
            <p className="mt-3 max-w-sm text-[13.5px] leading-relaxed text-[var(--ink-muted)]">
              Atelier multi-agents en Rust pour concevoir vos modèles Merise &amp;
              UML, valider vos schémas SQLite en sandbox et synchroniser vos
              sprints.
            </p>
          </div>

          <div className="md:col-span-2">
            <h2 className="text-xs font-semibold text-[var(--ink)]">Produit</h2>
            <ul className="mt-3 space-y-2.5 text-[13.5px]">
              <li>
                <Link
                  href="/#atelier"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Atelier interactif
                </Link>
              </li>
              <li>
                <Link
                  href="/#architecture"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Pipeline 4 agents
                </Link>
              </li>
              <li>
                <Link
                  href="/download/"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Téléchargements
                </Link>
              </li>
            </ul>
          </div>

          <div className="md:col-span-2">
            <h2 className="text-xs font-semibold text-[var(--ink)]">
              Ressources
            </h2>
            <ul className="mt-3 space-y-2.5 text-[13.5px]">
              <li>
                <Link
                  href="/docs/"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Démarrage rapide
                </Link>
              </li>
              <li>
                <Link
                  href="/docs/#mcp"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Serveur MCP
                </Link>
              </li>
              <li>
                <Link
                  href="/docs/#ollama"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Mode Ollama local
                </Link>
              </li>
            </ul>
          </div>

          <div className="md:col-span-3">
            <h2 className="text-xs font-semibold text-[var(--ink)]">
              Open Source
            </h2>
            <ul className="mt-3 space-y-2.5 text-[13.5px]">
              <li>
                <a
                  href="https://github.com/nosleepman1/sunuarchi"
                  target="_blank"
                  rel="noreferrer"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Dépôt GitHub
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/nosleepman1/sunuarchi/releases"
                  target="_blank"
                  rel="noreferrer"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Releases &amp; Binaires
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/nosleepman1/sunuarchi/issues"
                  target="_blank"
                  rel="noreferrer"
                  className="text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)]"
                >
                  Issues
                </a>
              </li>
            </ul>
          </div>
        </div>

        <div className="mt-12 flex flex-col items-start justify-between gap-3 border-t border-[var(--border)] pt-6 text-xs text-[var(--ink-muted)] sm:flex-row sm:items-center">
          <span>SunuArchi · Noyau Rust &amp; SQLite embarqué · Licence MIT</span>
          <span className="font-mono text-[11px] tabular-nums">
            Local-first · Zéro télémétrie
          </span>
        </div>
      </div>
    </footer>
  );
}

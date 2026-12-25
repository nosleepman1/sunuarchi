import Link from "next/link";
import { ArrowDownToLine, ArrowUpRight } from "lucide-react";

import type { ReleaseSummary } from "@/features/releases";

interface HeroSectionProps {
  readonly release: ReleaseSummary;
}

const HIGHLIGHTS = [
  { label: "Moteur", value: "Rust natif · 0 dépendance" },
  { label: "Base de données", value: "SQLite vérifié en sandbox" },
  { label: "Connecteurs", value: "OAuth 1-clic GitHub & Trello" },
  { label: "Confidentialité", value: "Local-first · Compatible Ollama" },
] as const;

export function HeroSection({ release }: HeroSectionProps) {
  const installerUrl =
    release.windowsInstaller?.downloadUrl ?? release.releaseUrl;

  return (
    <section className="border-b border-[var(--border)]">
      <div className="mx-auto max-w-6xl px-5 pt-16 pb-14 sm:px-8 sm:pt-24 sm:pb-20">
        <p className="font-mono text-[11px] uppercase tracking-[0.16em] text-[var(--ink-muted)] tabular-nums">
          00 — ATELIER D&apos;INGÉNIERIE LOGICIELLE · VERSION {release.version}
        </p>

        <h1 className="mt-5 max-w-4xl font-serif text-[clamp(2.85rem,6.4vw,4.9rem)] leading-[1.02] tracking-[-0.02em] text-[var(--ink)]">
          Du besoin métier à l&apos;architecture{" "}
          <em className="italic text-[var(--accent)]">vérifiée</em>, en un seul
          atelier.
        </h1>

        <p className="mt-6 max-w-2xl text-base leading-relaxed text-[var(--ink-secondary)] sm:text-lg">
          SunuArchi orchestre quatre agents spécialisés en Rust pour produire
          vos MCD Merise vectoriels, diagrammes UML, schémas SQLite exécutés en
          sandbox, chiffrages et backlogs synchronisés — sur votre machine, sans
          boîte noire.
        </p>

        <div className="mt-9 flex flex-wrap items-center gap-3.5">
          <a
            href={installerUrl}
            className="inline-flex h-11 items-center gap-2.5 rounded-[3px] bg-[var(--accent)] px-5 text-sm font-semibold text-[var(--accent-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--accent-hover)] active:scale-[0.97]"
          >
            <ArrowDownToLine className="h-4 w-4" strokeWidth={1.75} />
            <span>
              Télécharger pour Windows ({release.windowsInstaller?.sizeLabel ?? "7,3 Mo"})
            </span>
          </a>

          <Link
            href="/#atelier"
            className="inline-flex h-11 items-center gap-2 rounded-[3px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-5 text-sm font-medium text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-subtle)] active:scale-[0.97]"
          >
            <span>Inspecter un dossier généré</span>
            <ArrowUpRight className="h-4 w-4" strokeWidth={1.5} />
          </Link>

          <Link
            href="/download/"
            className="px-2 py-2 font-mono text-xs text-[var(--ink-muted)] underline decoration-[var(--border-strong)] underline-offset-4 transition-colors hover:text-[var(--ink)]"
          >
            VS Code .vsix &amp; MCP
          </Link>
        </div>

        <dl className="mt-14 grid grid-cols-1 divide-y divide-[var(--border)] border-t border-[var(--border)] pt-6 sm:grid-cols-2 sm:divide-y-0 sm:gap-y-6 lg:grid-cols-4 lg:gap-x-8">
          {HIGHLIGHTS.map((item) => (
            <div key={item.label} className="pt-3 first:pt-0 sm:pt-0">
              <dt className="font-mono text-[10px] uppercase tracking-[0.14em] text-[var(--ink-muted)]">
                {item.label}
              </dt>
              <dd className="mt-1 text-[13px] font-medium text-[var(--ink)]">
                {item.value}
              </dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  );
}

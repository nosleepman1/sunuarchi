import Link from "next/link";
import { ArrowDownToLine } from "lucide-react";

import type { ReleaseSummary } from "@/features/releases";
import { SunuArchiMark } from "@/shared/components/SunuArchiMark";

interface HeroSectionProps {
  readonly release: ReleaseSummary;
}

export function HeroSection({ release }: HeroSectionProps) {
  const installerUrl =
    release.windowsInstaller?.downloadUrl ?? release.releaseUrl;

  return (
    <section className="relative overflow-hidden bg-[var(--bg)]">
      <div
        aria-hidden="true"
        className="hero-dot-field pointer-events-none absolute inset-x-0 top-0 h-[440px]"
      />

      <div className="relative mx-auto max-w-5xl px-5 pt-20 pb-14 text-center sm:px-8 sm:pt-28 sm:pb-16">
        <div className="inline-flex items-center gap-2 text-sm font-medium text-[var(--ink-secondary)]">
          <SunuArchiMark size={18} />
          <span className="font-display font-semibold tracking-[-0.01em] text-[var(--ink)]">
            SunuArchi
          </span>
          <span className="text-[var(--ink-muted)]">·</span>
          <span className="font-mono text-xs text-[var(--ink-muted)] tabular-nums">
            {release.version}
          </span>
        </div>

        <h1 className="mx-auto mt-6 max-w-4xl font-display text-[clamp(2.5rem,5.8vw,4.5rem)] leading-[1.04] font-semibold tracking-[-0.04em] text-[var(--ink)]">
          Concevez des architectures vérifiées à la vitesse de vos idées.
        </h1>

        <p className="mx-auto mt-6 max-w-2xl text-base leading-relaxed text-[var(--ink-secondary)] sm:text-[18px]">
          L&apos;atelier de 5 agents Rust qui transforme un brief métier en
          cadrage interactif, MCD Merise vectoriel, schéma SQLite vérifié en
          sandbox, architecture technique &amp; cache Redis, pack Ready-to-Code
          et devis PDF — localement sur votre PC et pilotable depuis mobile.
        </p>

        <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
          <a
            href={installerUrl}
            className="inline-flex h-12 items-center gap-2.5 rounded-full bg-[var(--btn-primary-bg)] px-6 text-[14px] font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.97]"
          >
            <ArrowDownToLine className="h-4 w-4" strokeWidth={1.75} />
            <span>
              Télécharger pour Windows ({release.windowsInstaller?.sizeLabel ?? "7,3 Mo"})
            </span>
          </a>

          <Link
            href="/#atelier"
            className="inline-flex h-12 items-center gap-2 rounded-full bg-[var(--bg-pill)] px-6 text-[14px] font-medium text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-pill-hover)] active:scale-[0.97]"
          >
            <span>Explorer un dossier live</span>
          </Link>
        </div>

        <p className="mt-5 text-xs text-[var(--ink-muted)]">
          Windows 10/11 (x64) · Aussi disponible en{" "}
          <Link
            href="/download/"
            className="font-medium text-[var(--ink)] underline decoration-[var(--border-strong)] underline-offset-4 hover:decoration-[var(--ink)]"
          >
            extension VS Code (.vsix)
          </Link>{" "}
          et{" "}
          <Link
            href="/docs/#mcp"
            className="font-medium text-[var(--ink)] underline decoration-[var(--border-strong)] underline-offset-4 hover:decoration-[var(--ink)]"
          >
            serveur MCP natif
          </Link>
        </p>
      </div>
    </section>
  );
}

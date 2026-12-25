import Link from "next/link";
import { ArrowDownToLine, Github } from "lucide-react";

import { SunuArchiMark } from "@/shared/components/SunuArchiMark";

const NAV_ITEMS = [
  { href: "/#atelier", label: "Atelier" },
  { href: "/#pipeline", label: "Architecture" },
  { href: "/#surfaces", label: "Surfaces" },
  { href: "/docs/", label: "Documentation" },
] as const;

export function SiteHeader() {
  return (
    <header className="sticky top-0 z-40 border-b border-[var(--border)] bg-[var(--bg)]/95 backdrop-blur-sm">
      <div className="mx-auto flex h-14 max-w-6xl items-center justify-between gap-4 px-5 sm:px-8">
        <Link
          href="/"
          className="inline-flex items-center gap-2.5 text-[var(--ink)] transition-opacity duration-150 hover:opacity-80"
        >
          <SunuArchiMark size={19} />
          <span className="text-sm font-semibold tracking-tight">
            SunuArchi
          </span>
        </Link>

        <nav
          aria-label="Navigation principale"
          className="hidden items-center gap-7 md:flex"
        >
          {NAV_ITEMS.map((item) => (
            <Link
              key={item.href}
              href={item.href}
              className="text-[13px] font-medium text-[var(--ink-secondary)] transition-colors duration-150 hover:text-[var(--ink)]"
            >
              {item.label}
            </Link>
          ))}
        </nav>

        <div className="flex items-center gap-2">
          <Link
            href="/docs/"
            className="inline-flex h-9 items-center rounded-[3px] px-2.5 text-xs font-medium text-[var(--ink-secondary)] transition-colors hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)] md:hidden"
          >
            Docs
          </Link>

          <a
            href="https://github.com/nosleepman1/sunuarchi"
            target="_blank"
            rel="noreferrer"
            aria-label="Code source sur GitHub"
            className="inline-flex h-9 w-9 items-center justify-center rounded-[3px] border border-transparent text-[var(--ink-secondary)] transition-[background-color,color,border-color] duration-150 hover:border-[var(--border)] hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
          >
            <Github className="h-4 w-4" strokeWidth={1.5} />
          </a>

          <Link
            href="/download/"
            className="inline-flex h-9 items-center gap-2 rounded-[3px] bg-[var(--accent)] px-3.5 text-xs font-semibold text-[var(--accent-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--accent-hover)] active:scale-[0.97]"
          >
            <ArrowDownToLine className="h-3.5 w-3.5" strokeWidth={1.75} />
            <span>Télécharger</span>
          </Link>
        </div>
      </div>
    </header>
  );
}

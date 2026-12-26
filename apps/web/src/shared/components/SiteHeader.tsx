import Link from "next/link";
import { ArrowDownToLine } from "lucide-react";

import { MobileNavMenu } from "@/shared/components/MobileNavMenu";
import { SunuArchiMark } from "@/shared/components/SunuArchiMark";
import { ThemeToggle } from "@/shared/components/ThemeToggle";

const NAV_ITEMS = [
  { href: "/#atelier", label: "Atelier" },
  { href: "/#architecture", label: "5 Agents" },
  { href: "/#surfaces", label: "Surfaces" },
  { href: "/docs/", label: "Documentation" },
] as const;

export function SiteHeader() {
  return (
    <header className="sticky top-0 z-40 border-b border-[var(--border)] bg-[var(--bg-header)] backdrop-blur-md">
      <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-3 px-4 sm:px-8">
        <div className="flex items-center gap-8">
          <Link
            href="/"
            className="inline-flex min-h-[44px] items-center gap-2.5 text-[var(--ink)] transition-opacity duration-150 hover:opacity-75"
          >
            <SunuArchiMark size={20} />
            <span className="font-display text-[15px] font-semibold tracking-[-0.02em]">
              SunuArchi
            </span>
          </Link>

          <nav
            aria-label="Navigation principale"
            className="hidden items-center gap-6 md:flex"
          >
            {NAV_ITEMS.map((item) => (
              <Link
                key={item.href}
                href={item.href}
                className="text-[13.5px] font-medium text-[var(--ink-secondary)] transition-colors duration-150 hover:text-[var(--ink)]"
              >
                {item.label}
              </Link>
            ))}
          </nav>
        </div>

        <div className="flex items-center gap-2">
          <a
            href="https://github.com/nosleepman1/sunuarchi"
            target="_blank"
            rel="noreferrer"
            className="hidden h-9 items-center rounded-full px-3.5 text-[13px] font-medium text-[var(--ink-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill)] hover:text-[var(--ink)] md:inline-flex"
          >
            GitHub
          </a>

          <ThemeToggle />

          <Link
            href="/download/"
            className="inline-flex h-11 items-center gap-2 rounded-full bg-[var(--btn-primary-bg)] px-4 text-[13px] font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.97] md:h-9"
          >
            <span>Télécharger</span>
            <ArrowDownToLine className="h-3.5 w-3.5" strokeWidth={1.75} />
          </Link>

          <MobileNavMenu items={NAV_ITEMS} />
        </div>
      </div>
    </header>
  );
}

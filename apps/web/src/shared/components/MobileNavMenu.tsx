"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { ArrowDownToLine, ArrowUpRight, Menu, X } from "lucide-react";

interface NavItem {
  readonly href: string;
  readonly label: string;
}

interface MobileNavMenuProps {
  readonly items: ReadonlyArray<NavItem>;
}

export function MobileNavMenu({ items }: MobileNavMenuProps) {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (!open) return;
    function onKeyDown(event: KeyboardEvent): void {
      if (event.key === "Escape") setOpen(false);
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open]);

  return (
    <div className="md:hidden">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        aria-expanded={open}
        aria-controls="mobile-nav-panel"
        aria-label={open ? "Fermer le menu" : "Ouvrir le menu de navigation"}
        className="inline-flex h-11 w-11 items-center justify-center rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-pill-hover)] active:scale-[0.95]"
      >
        {open ? (
          <X className="h-5 w-5" strokeWidth={1.75} />
        ) : (
          <Menu className="h-5 w-5" strokeWidth={1.75} />
        )}
      </button>

      {open && (
        <>
          <button
            type="button"
            aria-label="Fermer le menu"
            onClick={() => setOpen(false)}
            className="fixed inset-0 top-16 z-40 bg-black/35 backdrop-blur-[2px]"
          />
          <nav
            id="mobile-nav-panel"
            aria-label="Navigation mobile"
            className="fixed inset-x-0 top-16 z-50 border-b border-[var(--border-strong)] bg-[var(--bg-elevated)] px-5 pt-3 pb-6 shadow-[0_18px_40px_-14px_rgba(0,0,0,0.28)]"
          >
            <ul className="divide-y divide-[var(--border)]">
              {items.map((item) => (
                <li key={item.href}>
                  <Link
                    href={item.href}
                    onClick={() => setOpen(false)}
                    className="flex min-h-[48px] items-center justify-between text-[15px] font-medium text-[var(--ink)] transition-colors hover:text-[var(--accent)]"
                  >
                    <span>{item.label}</span>
                  </Link>
                </li>
              ))}
              <li>
                <a
                  href="https://github.com/nosleepman1/sunuarchi"
                  target="_blank"
                  rel="noreferrer"
                  onClick={() => setOpen(false)}
                  className="flex min-h-[48px] items-center justify-between text-[15px] font-medium text-[var(--ink-secondary)] transition-colors hover:text-[var(--ink)]"
                >
                  <span>Dépôt GitHub</span>
                  <ArrowUpRight className="h-4 w-4" strokeWidth={1.75} />
                </a>
              </li>
            </ul>

            <div className="mt-4 pt-2">
              <Link
                href="/download/"
                onClick={() => setOpen(false)}
                className="flex h-12 w-full items-center justify-center gap-2 rounded-full bg-[var(--btn-primary-bg)] px-5 text-sm font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.98]"
              >
                <ArrowDownToLine className="h-4 w-4" strokeWidth={1.75} />
                <span>Télécharger SunuArchi Desktop</span>
              </Link>
            </div>
          </nav>
        </>
      )}
    </div>
  );
}

import type { Metadata } from "next";
import Link from "next/link";
import { ArrowDownToLine } from "lucide-react";

import { QuickstartGuide } from "@/features/product";

export const metadata: Metadata = {
  title: "Documentation",
  description:
    "Guide de démarrage rapide SunuArchi : installation Windows, connexion OAuth GitHub & Trello, mode hors-ligne Ollama et serveur MCP.",
};

export default function DocsPage() {
  return (
    <section className="mx-auto max-w-5xl px-5 py-16 sm:px-8 sm:py-24">
      <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
        <div className="max-w-2xl">
          <p className="text-sm font-medium text-[var(--accent)]">
            Documentation produit
          </p>
          <h1 className="mt-2 font-display text-4xl leading-[1.06] font-semibold tracking-[-0.035em] text-[var(--ink)] sm:text-5xl">
            Démarrer en trois minutes.
          </h1>
          <p className="mt-4 text-base leading-relaxed text-[var(--ink-secondary)]">
            De l&apos;installation initiale jusqu&apos;à l&apos;intégration dans votre
            éditeur de code ou votre serveur Ollama local.
          </p>
        </div>

        <Link
          href="/download/"
          className="inline-flex h-11 shrink-0 items-center gap-2 rounded-full bg-[var(--btn-primary-bg)] px-5 text-sm font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.97]"
        >
          <ArrowDownToLine className="h-4 w-4" strokeWidth={1.75} />
          <span>Téléchargements</span>
        </Link>
      </div>

      <div className="mt-12">
        <QuickstartGuide />
      </div>
    </section>
  );
}

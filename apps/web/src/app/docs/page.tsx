import type { Metadata } from "next";
import Link from "next/link";
import { ArrowDownToLine } from "lucide-react";

import { QuickstartGuide } from "@/features/product";
import { SectionIndex } from "@/shared/components/SectionIndex";

export const metadata: Metadata = {
  title: "Documentation",
  description:
    "Guide de démarrage rapide SunuArchi : installation Windows, connexion OAuth GitHub & Trello, mode hors-ligne Ollama et serveur MCP.",
};

export default function DocsPage() {
  return (
    <section className="mx-auto max-w-6xl px-5 py-16 sm:px-8 sm:py-20">
      <SectionIndex index="01" label="Guide utilisateur" />

      <div className="mt-6 flex flex-col justify-between gap-6 md:flex-row md:items-end">
        <div className="max-w-2xl">
          <h1 className="font-serif text-4xl leading-[1.05] tracking-tight text-[var(--ink)] sm:text-5xl">
            Démarrer en trois minutes.
          </h1>
          <p className="mt-4 text-base leading-relaxed text-[var(--ink-secondary)]">
            De l&apos;installation initiale jusqu&apos;à l&apos;intégration dans votre éditeur
            de code ou votre serveur Ollama local.
          </p>
        </div>

        <Link
          href="/download/"
          className="inline-flex h-10 shrink-0 items-center gap-2 rounded-[3px] bg-[var(--accent)] px-4 text-xs font-semibold text-[var(--accent-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--accent-hover)] active:scale-[0.97]"
        >
          <ArrowDownToLine className="h-3.5 w-3.5" strokeWidth={1.75} />
          <span>Accéder aux téléchargements</span>
        </Link>
      </div>

      <div className="mt-12">
        <QuickstartGuide />
      </div>
    </section>
  );
}

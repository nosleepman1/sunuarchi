import type { Metadata } from "next";
import Link from "next/link";
import { ArrowRight } from "lucide-react";

import { DownloadMatrix, getLatestRelease } from "@/features/releases";
import { SectionIndex } from "@/shared/components/SectionIndex";

export const metadata: Metadata = {
  title: "Téléchargements",
  description:
    "Téléchargez SunuArchi Desktop pour Windows (.exe), l'extension VS Code (.vsix) et la configuration du serveur MCP natif.",
};

export default async function DownloadPage() {
  const release = await getLatestRelease();

  return (
    <section className="mx-auto max-w-6xl px-5 py-16 sm:px-8 sm:py-20">
      <SectionIndex index="01" label={`Distribution · ${release.version}`} />

      <div className="mt-6 max-w-3xl">
        <h1 className="font-serif text-4xl leading-[1.05] tracking-tight text-[var(--ink)] sm:text-5xl">
          Télécharger SunuArchi
        </h1>
        <p className="mt-4 text-base leading-relaxed text-[var(--ink-secondary)]">
          Tous les binaires officiels sont publiés directement depuis les
          releases GitHub du projet. Version actuelle :{" "}
          <span className="font-mono text-sm font-medium text-[var(--ink)] tabular-nums">
            {release.version}
          </span>{" "}
          ({release.publishedDate}).
        </p>
      </div>

      <div className="mt-12">
        <DownloadMatrix release={release} />
      </div>

      <div className="mt-10 flex flex-wrap items-center justify-between gap-4 border-t border-[var(--border)] pt-6 text-sm text-[var(--ink-secondary)]">
        <p>
          Besoin d&apos;aide pour configurer une clé Groq gratuite, Ollama ou
          l&apos;OAuth GitHub ?
        </p>
        <Link
          href="/docs/"
          className="inline-flex items-center gap-1.5 font-mono text-xs font-medium text-[var(--accent)] hover:underline"
        >
          <span>Ouvrir le guide de démarrage</span>
          <ArrowRight className="h-3.5 w-3.5" strokeWidth={1.75} />
        </Link>
      </div>
    </section>
  );
}

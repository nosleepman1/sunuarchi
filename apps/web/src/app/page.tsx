import {
  AgentPipelineSection,
  HeroSection,
  SpecsSection,
  SurfacesBand,
} from "@/features/product";
import { getLatestRelease } from "@/features/releases";
import { ArchitectureShowcase, SAMPLE_DOSSIER } from "@/features/showcase";
import { SectionIndex } from "@/shared/components/SectionIndex";

export default async function HomePage() {
  const release = await getLatestRelease();

  return (
    <>
      <HeroSection release={release} />

      <section id="atelier" className="border-b border-[var(--border)]">
        <div className="mx-auto max-w-6xl px-5 py-16 sm:px-8 sm:py-24">
          <SectionIndex index="01" label="Dossier d'architecture vérifié" />

          <div className="mt-6 grid grid-cols-1 gap-6 lg:grid-cols-12">
            <div className="lg:col-span-6">
              <h2 className="font-serif text-3xl leading-[1.08] tracking-tight text-[var(--ink)] sm:text-4xl">
                Un exemple complet sorti du moteur Rust.
              </h2>
            </div>
            <div className="lg:col-span-6">
              <p className="text-[15px] leading-relaxed text-[var(--ink-secondary)]">
                Parcourez un dossier généré à partir d&apos;un brief en français :
                schéma MCD Merise, DDL SQLite validé avec{" "}
                <code className="font-mono text-xs">PRAGMA foreign_keys = ON</code>,
                diagramme UML et découpage Agile.
              </p>
            </div>
          </div>

          <div className="mt-10">
            <ArchitectureShowcase dossier={SAMPLE_DOSSIER} />
          </div>
        </div>
      </section>

      <AgentPipelineSection />
      <SurfacesBand />
      <SpecsSection />
    </>
  );
}

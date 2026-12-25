import {
  AgentPipelineSection,
  HeroSection,
  SpecsSection,
  SurfacesBand,
} from "@/features/product";
import { getLatestRelease } from "@/features/releases";
import { ArchitectureShowcase, SAMPLE_DOSSIER } from "@/features/showcase";

export default async function HomePage() {
  const release = await getLatestRelease();

  return (
    <>
      <HeroSection release={release} />

      <section id="atelier" className="bg-[var(--bg)] pb-16 sm:pb-24">
        <div className="mx-auto max-w-6xl px-4 sm:px-8">
          <ArchitectureShowcase dossier={SAMPLE_DOSSIER} />
        </div>
      </section>

      <AgentPipelineSection />
      <SurfacesBand />
      <SpecsSection />
    </>
  );
}

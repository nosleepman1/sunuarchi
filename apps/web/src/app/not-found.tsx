import Link from "next/link";

export default function NotFound() {
  return (
    <section className="mx-auto max-w-3xl px-5 py-24 text-center sm:px-8">
      <p className="font-mono text-xs text-[var(--ink-muted)] tabular-nums">
        404 · Page introuvable
      </p>
      <h1 className="mt-3 font-display text-4xl font-semibold tracking-[-0.03em] text-[var(--ink)] sm:text-5xl">
        Cette page n&apos;existe pas.
      </h1>
      <p className="mt-4 text-sm leading-relaxed text-[var(--ink-secondary)]">
        L&apos;adresse demandée ne correspond à aucune route active du portail
        SunuArchi.
      </p>
      <div className="mt-8 flex flex-wrap justify-center gap-3">
        <Link
          href="/"
          className="inline-flex h-10 items-center rounded-full bg-[var(--btn-primary-bg)] px-5 text-xs font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.97]"
        >
          Retour à l&apos;accueil
        </Link>
        <Link
          href="/download/"
          className="inline-flex h-10 items-center rounded-full bg-[var(--bg-pill)] px-5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-pill-hover)]"
        >
          Téléchargements
        </Link>
      </div>
    </section>
  );
}

import Link from "next/link";

export default function NotFound() {
  return (
    <section className="mx-auto max-w-3xl px-5 py-24 sm:px-8">
      <p className="font-mono text-xs uppercase tracking-[0.14em] text-[var(--ink-muted)] tabular-nums">
        404 · RESSOURCE INTROUVABLE
      </p>
      <h1 className="mt-4 font-serif text-4xl text-[var(--ink)] sm:text-5xl">
        Cette page n&apos;existe pas.
      </h1>
      <p className="mt-4 text-sm leading-relaxed text-[var(--ink-secondary)]">
        L&apos;adresse demandée ne correspond à aucune route active du portail
        SunuArchi.
      </p>
      <div className="mt-8 flex flex-wrap gap-3">
        <Link
          href="/"
          className="inline-flex h-10 items-center rounded-[3px] bg-[var(--accent)] px-4 text-xs font-semibold text-[var(--accent-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--accent-hover)] active:scale-[0.97]"
        >
          Retour à l&apos;accueil
        </Link>
        <Link
          href="/download/"
          className="inline-flex h-10 items-center rounded-[3px] border border-[var(--border-strong)] px-4 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-subtle)]"
        >
          Téléchargements
        </Link>
      </div>
    </section>
  );
}

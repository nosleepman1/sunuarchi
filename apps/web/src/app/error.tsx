"use client";

import Link from "next/link";

interface ErrorBoundaryProps {
  readonly error: Error & { digest?: string };
  readonly reset: () => void;
}

export default function ErrorPage({ error, reset }: ErrorBoundaryProps) {
  return (
    <section className="mx-auto max-w-3xl px-5 py-24 sm:px-8">
      <p className="font-mono text-xs uppercase tracking-[0.14em] text-[var(--ink-muted)]">
        ERREUR APPLICATIVE
      </p>
      <h1 className="mt-4 font-serif text-4xl text-[var(--ink)]">
        Impossible d&apos;afficher cette vue.
      </h1>
      <p className="mt-3 text-sm leading-relaxed text-[var(--ink-secondary)]">
        {error.message || "Une interruption inattendue est survenue lors du rendu."}
      </p>
      <div className="mt-8 flex flex-wrap gap-3">
        <button
          type="button"
          onClick={reset}
          className="inline-flex h-10 items-center rounded-[3px] bg-[var(--accent)] px-4 text-xs font-semibold text-[var(--accent-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--accent-hover)] active:scale-[0.97]"
        >
          Réessayer
        </button>
        <Link
          href="/"
          className="inline-flex h-10 items-center rounded-[3px] border border-[var(--border-strong)] px-4 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-subtle)]"
        >
          Retour à l&apos;accueil
        </Link>
      </div>
    </section>
  );
}

"use client";

import Link from "next/link";

interface ErrorBoundaryProps {
  readonly error: Error & { digest?: string };
  readonly reset: () => void;
}

export default function ErrorPage({ error, reset }: ErrorBoundaryProps) {
  return (
    <section className="mx-auto max-w-3xl px-5 py-24 text-center sm:px-8">
      <p className="text-sm font-medium text-[var(--accent)]">
        Erreur applicative
      </p>
      <h1 className="mt-3 font-display text-4xl font-semibold tracking-[-0.03em] text-[var(--ink)]">
        Impossible d&apos;afficher cette vue.
      </h1>
      <p className="mt-3 text-sm leading-relaxed text-[var(--ink-secondary)]">
        {error.message || "Une interruption inattendue est survenue lors du rendu."}
      </p>
      <div className="mt-8 flex flex-wrap justify-center gap-3">
        <button
          type="button"
          onClick={reset}
          className="inline-flex h-10 items-center rounded-full bg-[var(--btn-primary-bg)] px-5 text-xs font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.97]"
        >
          Réessayer
        </button>
        <Link
          href="/"
          className="inline-flex h-10 items-center rounded-full bg-[var(--bg-pill)] px-5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-pill-hover)]"
        >
          Retour à l&apos;accueil
        </Link>
      </div>
    </section>
  );
}

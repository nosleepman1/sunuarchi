export default function Loading() {
  return (
    <div
      aria-busy="true"
      aria-label="Chargement en cours"
      className="mx-auto max-w-6xl px-5 py-20 sm:px-8"
    >
      <div className="h-3 w-48 animate-pulse rounded-[2px] bg-[var(--bg-subtle)]" />
      <div className="mt-6 h-14 max-w-3xl animate-pulse rounded-[2px] bg-[var(--bg-subtle)]" />
      <div className="mt-4 h-6 max-w-xl animate-pulse rounded-[2px] bg-[var(--bg-subtle)]" />
      <div className="mt-12 h-72 w-full animate-pulse rounded-[4px] border border-[var(--border)] bg-[var(--bg-subtle)]/70" />
    </div>
  );
}

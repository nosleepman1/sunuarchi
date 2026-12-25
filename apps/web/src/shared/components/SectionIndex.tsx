interface SectionIndexProps {
  readonly index: string;
  readonly label: string;
  readonly inverted?: boolean;
}

export function SectionIndex({
  index,
  label,
  inverted = false,
}: SectionIndexProps) {
  return (
    <div
      className={`flex items-center gap-3 font-mono text-[11px] uppercase tracking-[0.14em] ${
        inverted ? "text-[var(--ink-on-dark-muted)]" : "text-[var(--ink-muted)]"
      }`}
    >
      <span
        className={`tabular-nums font-medium ${
          inverted ? "text-[var(--ink-on-dark)]" : "text-[var(--ink)]"
        }`}
      >
        {index}
      </span>
      <span
        aria-hidden="true"
        className={`h-px w-6 ${
          inverted ? "bg-[var(--border-dark)]" : "bg-[var(--border-strong)]"
        }`}
      />
      <span>{label}</span>
    </div>
  );
}

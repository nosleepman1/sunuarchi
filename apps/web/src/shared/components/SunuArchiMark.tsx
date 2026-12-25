interface SunuArchiMarkProps {
  readonly size?: number;
  readonly className?: string;
}

export function SunuArchiMark({
  size = 18,
  className,
}: SunuArchiMarkProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden="true"
      className={className}
    >
      <path
        d="M12 2.5L20.5 19.5H16.2L12 10.6L7.8 19.5H3.5L12 2.5Z"
        fill="currentColor"
      />
      <circle cx="12" cy="18.2" r="2.2" fill="var(--accent)" />
    </svg>
  );
}

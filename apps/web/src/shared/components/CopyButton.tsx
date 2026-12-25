"use client";

import { useEffect, useRef, useState } from "react";
import { Check, Copy } from "lucide-react";

import { cn } from "@/shared/lib/cn";

interface CopyButtonProps {
  readonly value: string;
  readonly label?: string;
  readonly inverted?: boolean;
  readonly className?: string;
}

export function CopyButton({
  value,
  label = "Copier",
  inverted = false,
  className,
}: CopyButtonProps) {
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
    };
  }, []);

  async function handleCopy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(value);
      setCopied(true);
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
      timerRef.current = window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  }

  return (
    <button
      type="button"
      onClick={() => void handleCopy()}
      aria-live="polite"
      className={cn(
        "inline-flex min-h-[32px] items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[11px] font-medium transition-[transform,background-color,color,border-color] duration-150 ease-out active:scale-[0.97]",
        inverted
          ? "border-[var(--border-dark)] bg-white/5 text-[var(--ink-on-dark)] hover:bg-white/10"
          : "border-[var(--border-strong)] bg-white text-[var(--ink)] hover:bg-[var(--bg-subtle)]",
        className
      )}
    >
      {copied ? (
        <>
          <Check
            className={cn(
              "h-3.5 w-3.5",
              inverted ? "text-[var(--ok-on-dark)]" : "text-[var(--ok)]"
            )}
            strokeWidth={1.75}
          />
          <span>Copié</span>
        </>
      ) : (
        <>
          <Copy className="h-3.5 w-3.5" strokeWidth={1.5} />
          <span>{label}</span>
        </>
      )}
    </button>
  );
}

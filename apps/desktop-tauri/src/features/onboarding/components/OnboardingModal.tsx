import { useEffect, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Cpu,
  ExternalLink,
  Loader2,
  WifiOff,
  X,
} from "lucide-react";

import {
  checkOllamaLocal,
  saveApiSettings,
  testLlmProvider,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  OllamaStatus,
  ProviderKind,
  ProviderTestResult,
} from "../../../shared/schemas/sunuarchi";

interface OnboardingModalProps {
  open: boolean;
  onClose: () => void;
  onConfigured: () => void;
}

type Choice = "groq" | "deepseek" | "ollama";

export function OnboardingModal({
  open,
  onClose,
  onConfigured,
}: OnboardingModalProps) {
  const [choice, setChoice] = useState<Choice>("groq");
  const [apiKey, setApiKey] = useState("");
  const [ollama, setOllama] = useState<OllamaStatus | null>(null);
  const [isTesting, setIsTesting] = useState(false);
  const [testResult, setTestResult] = useState<ProviderTestResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    checkOllamaLocal()
      .then(setOllama)
      .catch(() => setOllama(null));

    function onKeyDown(e: KeyboardEvent): void {
      if (e.key === "Escape") onClose();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  async function handleSaveAndTest(): Promise<void> {
    setIsTesting(true);
    setError(null);
    setTestResult(null);
    try {
      const kind: ProviderKind = choice;
      if (choice === "groq" || choice === "deepseek") {
        const trimmed = apiKey.trim();
        if (!trimmed) {
          setError("Collez votre clé API avant de tester la connexion.");
          return;
        }
        const envKey = choice === "groq" ? "GROQ_API_KEY" : "DEEPSEEK_API_KEY";
        await saveApiSettings({ [envKey]: trimmed }, []);
      }
      const res = await testLlmProvider(kind);
      setTestResult(res);
      if (res.ok) {
        onConfigured();
      }
    } catch (err) {
      setError(extractErrorMessage(err, "Impossible de valider la configuration."));
    } finally {
      setIsTesting(false);
    }
  }

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="onboarding-title"
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-[2px]"
    >
      <div
        className="w-full max-w-lg overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-panel)]"
        style={{ boxShadow: "var(--shadow-modal)" }}
      >
        <header className="flex items-start justify-between border-b border-[var(--border)] px-5 py-4">
          <div>
            <span className="font-mono text-[10px] tracking-wider text-[var(--ink-faint)] uppercase">
              Configuration initiale · 30 secondes
            </span>
            <h2
              id="onboarding-title"
              className="mt-1 text-base font-semibold text-[var(--ink)]"
            >
              Activez votre premier moteur IA
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer l'assistant"
            className="rounded-md p-1.5 text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <div className="space-y-4 px-5 py-4">
          <div className="grid grid-cols-3 gap-2">
            {(
              [
                {
                  id: "groq",
                  title: "Groq Gratuit",
                  sub: "LLM + Voix Whisper",
                },
                {
                  id: "deepseek",
                  title: "DeepSeek",
                  sub: "Architecture fine",
                },
                {
                  id: "ollama",
                  title: "Ollama Local",
                  sub: "100 % hors-ligne",
                },
              ] as const
            ).map((opt) => (
              <button
                key={opt.id}
                type="button"
                aria-pressed={choice === opt.id}
                onClick={() => {
                  setChoice(opt.id);
                  setError(null);
                  setTestResult(null);
                }}
                className={`rounded-xl border p-3 text-left transition-colors ${
                  choice === opt.id
                    ? "border-[var(--ink)] bg-[var(--bg-hover)]"
                    : "border-[var(--border)] bg-[var(--bg-subtle)]/50 hover:border-[var(--border-strong)]"
                }`}
              >
                <div className="text-xs font-semibold text-[var(--ink)]">
                  {opt.title}
                </div>
                <div className="mt-0.5 text-[11px] text-[var(--ink-faint)]">
                  {opt.sub}
                </div>
              </button>
            ))}
          </div>

          {choice !== "ollama" ? (
            <div className="space-y-2.5">
              <div className="flex items-center justify-between text-xs">
                <label
                  htmlFor="onboarding-api-key"
                  className="font-medium text-[var(--ink)]"
                >
                  {choice === "groq"
                    ? "Clé API Groq (gratuite)"
                    : "Clé API DeepSeek"}
                </label>
                <a
                  href={
                    choice === "groq"
                      ? "https://console.groq.com/keys"
                      : "https://platform.deepseek.com/api_keys"
                  }
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 text-[11px] font-medium text-[var(--accent)] hover:underline"
                >
                  Obtenir une clé <ExternalLink className="h-3 w-3" />
                </a>
              </div>
              <input
                id="onboarding-api-key"
                type="password"
                autoComplete="off"
                spellCheck={false}
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                placeholder={choice === "groq" ? "gsk_..." : "sk-..."}
                className="w-full rounded-lg border border-[var(--border-strong)] bg-[var(--bg-subtle)] px-3 py-2 font-mono text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:border-[var(--ink)] focus:outline-none"
              />
              <p className="text-[11px] text-[var(--ink-faint)]">
                Enregistrée uniquement sur votre ordinateur dans{" "}
                <code>%LOCALAPPDATA%</code>. Jamais envoyée ailleurs.
              </p>
            </div>
          ) : (
            <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)] p-3.5 text-xs">
              <div className="flex items-center gap-2 font-semibold text-[var(--ink)]">
                {ollama?.reachable ? (
                  <Cpu className="h-4 w-4 text-[var(--ok)]" />
                ) : (
                  <WifiOff className="h-4 w-4 text-[var(--warn)]" />
                )}
                {ollama?.reachable
                  ? "Ollama local détecté"
                  : "Ollama non détecté sur ce PC"}
              </div>
              <p className="mt-1 text-[11px] text-[var(--ink-muted)]">
                {ollama?.detail ??
                  "Installez Ollama puis exécutez : ollama pull qwen2.5:3b"}
              </p>
            </div>
          )}

          {error && (
            <div
              role="alert"
              className="rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-2 text-xs text-[var(--err)]"
            >
              {error}
            </div>
          )}

          {testResult && (
            <div
              role="status"
              className={`flex items-center gap-2 rounded-lg border px-3 py-2 text-xs ${
                testResult.ok
                  ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                  : "border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
              }`}
            >
              {testResult.ok ? (
                <CheckCircle2 className="h-4 w-4 shrink-0" />
              ) : (
                <AlertCircle className="h-4 w-4 shrink-0" />
              )}
              <span>{testResult.detail}</span>
            </div>
          )}
        </div>

        <footer className="flex items-center justify-between border-t border-[var(--border)] px-5 py-3">
          <button
            type="button"
            onClick={onClose}
            className="text-xs text-[var(--ink-muted)] hover:text-[var(--ink)]"
          >
            Plus tard
          </button>

          <div className="flex items-center gap-2">
            {testResult?.ok ? (
              <button
                type="button"
                onClick={onClose}
                className="rounded-lg bg-[var(--btn-solid-bg)] px-4 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform active:scale-[0.97]"
              >
                Commencer
              </button>
            ) : (
              <button
                type="button"
                disabled={isTesting}
                onClick={() => void handleSaveAndTest()}
                className="inline-flex items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-4 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-45"
              >
                {isTesting && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                {choice === "ollama"
                  ? "Vérifier Ollama"
                  : "Enregistrer & tester"}
              </button>
            )}
          </div>
        </footer>
      </div>
    </div>
  );
}

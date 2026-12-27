import { useEffect, useState } from "react";
import {
  Activity,
  AlertCircle,
  CheckCircle2,
  Cpu,
  FolderOpen,
  KeyRound,
  Loader2,
  Moon,
  RefreshCw,
  ShieldCheck,
  SlidersHorizontal,
  Sun,
  Trash2,
  X,
} from "lucide-react";

import {
  checkOllamaLocal,
  fetchApiSettings,
  saveApiSettings,
  testLlmProvider,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  ApiSettingItem,
  OllamaStatus,
  ProviderInfo,
  ProviderKind,
  ProviderTestResult,
  SettingsSnapshot,
} from "../../../shared/schemas/sunuarchi";
import { OAuthConnectCard } from "./OAuthConnectCard";

interface SettingsModalProps {
  open: boolean;
  onClose: () => void;
  onSaved: () => void;
  theme?: "dark" | "light";
  onChangeTheme?: (mode: "dark" | "light") => void;
  providers?: ProviderInfo[];
  selectedProvider?: ProviderKind | null;
  onChangeSelectedProvider?: (p: ProviderKind | null) => void;
  interactiveDiscovery?: boolean;
  onChangeInteractiveDiscovery?: (v: boolean) => void;
}

export function SettingsModal({
  open,
  onClose,
  onSaved,
  theme = "dark",
  onChangeTheme,
  providers = [],
  selectedProvider = null,
  onChangeSelectedProvider,
  interactiveDiscovery = true,
  onChangeInteractiveDiscovery,
}: SettingsModalProps) {
  const [activeSection, setActiveSection] = useState<"preferences" | "keys">(
    "preferences"
  );
  const [snapshot, setSnapshot] = useState<SettingsSnapshot | null>(null);
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const [clearKeys, setClearKeys] = useState<string[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [testingProvider, setTestingProvider] = useState<ProviderKind | null>(
    null
  );
  const [providerTestResults, setProviderTestResults] = useState<
    Partial<Record<ProviderKind, ProviderTestResult>>
  >({});
  const [ollamaStatus, setOllamaStatus] = useState<OllamaStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  async function reloadSettings(): Promise<void> {
    const data = await fetchApiSettings();
    setSnapshot(data);
    const initial: Record<string, string> = {};
    for (const item of data.items) {
      if (!item.is_secret && item.value_preview) {
        initial[item.key] = item.value_preview;
      }
    }
    setDrafts(initial);
  }

  useEffect(() => {
    if (!open) return;
    let active = true;
    setIsLoading(true);
    setError(null);
    setSavedNotice(null);
    setDrafts({});
    setClearKeys([]);

    Promise.all([
      fetchApiSettings(),
      checkOllamaLocal().catch(() => null),
    ])
      .then(([data, ol]) => {
        if (!active) return;
        setSnapshot(data);
        setOllamaStatus(ol);
        const initial: Record<string, string> = {};
        for (const item of data.items) {
          if (!item.is_secret && item.value_preview) {
            initial[item.key] = item.value_preview;
          }
        }
        setDrafts(initial);
      })
      .catch((err: unknown) => {
        if (!active) return;
        setError(
          extractErrorMessage(
            err,
            "Impossible de charger les paramètres locaux."
          )
        );
      })
      .finally(() => {
        if (active) setIsLoading(false);
      });

    return () => {
      active = false;
    };
  }, [open]);

  async function handleTestProvider(kind: ProviderKind): Promise<void> {
    setTestingProvider(kind);
    try {
      const res = await testLlmProvider(kind);
      setProviderTestResults((prev) => ({ ...prev, [kind]: res }));
    } catch (err) {
      setProviderTestResults((prev) => ({
        ...prev,
        [kind]: {
          kind,
          label: kind,
          ok: false,
          latency_ms: 0,
          detail: extractErrorMessage(err, "Test impossible."),
        },
      }));
    } finally {
      setTestingProvider(null);
    }
  }

  useEffect(() => {
    if (!open) return;
    function onKeyDown(e: KeyboardEvent): void {
      if (e.key === "Escape") onClose();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  function handleDraftChange(key: string, value: string): void {
    setDrafts((prev) => ({ ...prev, [key]: value }));
    setClearKeys((prev) => prev.filter((k) => k !== key));
    setSavedNotice(null);
  }

  function handleMarkClear(key: string): void {
    setDrafts((prev) => ({ ...prev, [key]: "" }));
    setClearKeys((prev) => (prev.includes(key) ? prev : [...prev, key]));
    setSavedNotice(null);
  }

  async function handleSave(): Promise<void> {
    setIsSaving(true);
    setError(null);
    setSavedNotice(null);
    try {
      const updated = await saveApiSettings(drafts, clearKeys);
      setSnapshot(updated);
      const nextDrafts: Record<string, string> = {};
      for (const item of updated.items) {
        if (!item.is_secret && item.value_preview) {
          nextDrafts[item.key] = item.value_preview;
        }
      }
      setDrafts(nextDrafts);
      setClearKeys([]);
      setSavedNotice("Clés sauvegardées en local et routeur rechargé à chaud.");
      onSaved();
    } catch (err) {
      setError(extractErrorMessage(err, "Échec de la sauvegarde locale."));
    } finally {
      setIsSaving(false);
    }
  }

  const llmItems = snapshot?.items.filter((i) => i.category === "llm") ?? [];
  const connectorItems =
    snapshot?.items.filter((i) => i.category === "connector") ?? [];

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-modal-title"
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4 backdrop-blur-[2px]"
    >
      <div
        className="flex max-h-[88vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-panel)]"
        style={{ boxShadow: "var(--shadow-modal)" }}
      >
        <header className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg-subtle)]/70 px-5 py-3.5">
          <div className="flex items-center gap-2.5">
            <span className="flex h-7 w-7 items-center justify-center rounded-lg border border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]">
              <SlidersHorizontal className="h-3.5 w-3.5" />
            </span>
            <div>
              <h2
                id="settings-modal-title"
                className="text-sm font-bold text-[var(--ink)]"
              >
                Paramètres personnalisés &amp; Clés API
              </h2>
              <p className="text-[11px] text-[var(--ink-muted)]">
                Thème, modèle IA par défaut, orchestration multi-agents et clés locales
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer les paramètres"
            className="rounded-md p-1.5 text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        {/* Sub-Navigation Tabs */}
        <div className="flex items-center gap-1 border-b border-[var(--border)] bg-[var(--bg-panel)] px-5 py-2">
          <button
            type="button"
            onClick={() => setActiveSection("preferences")}
            className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-medium transition-colors ${
              activeSection === "preferences"
                ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                : "text-[var(--ink-muted)] hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
            }`}
          >
            <SlidersHorizontal className="h-3 w-3" />
            Préférences &amp; Orchestration
          </button>
          <button
            type="button"
            onClick={() => setActiveSection("keys")}
            className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-medium transition-colors ${
              activeSection === "keys"
                ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                : "text-[var(--ink-muted)] hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
            }`}
          >
            <KeyRound className="h-3 w-3" />
            Clés API &amp; OAuth
          </button>
        </div>

        <div className="flex-1 space-y-5 overflow-y-auto px-5 py-4">
          {activeSection === "preferences" ? (
            <div className="space-y-4 text-xs">
              {/* Theme Selector */}
              <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 p-4">
                <div className="font-semibold text-[var(--ink)]">
                  Apparence &amp; Thème
                </div>
                <p className="mt-0.5 text-[11px] text-[var(--ink-muted)]">
                  Choisissez le contraste de l&apos;interface de travail.
                </p>
                <div className="mt-3 grid grid-cols-2 gap-2">
                  <button
                    type="button"
                    onClick={() => onChangeTheme?.("dark")}
                    className={`flex items-center justify-center gap-2 rounded-xl border px-3 py-2.5 font-medium transition-colors ${
                      theme === "dark"
                        ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--ink)]"
                        : "border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-muted)] hover:text-[var(--ink)]"
                    }`}
                  >
                    <Moon className="h-3.5 w-3.5" />
                    Carbone Sombre
                  </button>
                  <button
                    type="button"
                    onClick={() => onChangeTheme?.("light")}
                    className={`flex items-center justify-center gap-2 rounded-xl border px-3 py-2.5 font-medium transition-colors ${
                      theme === "light"
                        ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--ink)]"
                        : "border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-muted)] hover:text-[var(--ink)]"
                    }`}
                  >
                    <Sun className="h-3.5 w-3.5" />
                    Papier Clair
                  </button>
                </div>
              </div>

              {/* Default LLM Model Selector */}
              <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 p-4">
                <div className="flex items-center gap-1.5 font-semibold text-[var(--ink)]">
                  <Cpu className="h-3.5 w-3.5 text-[var(--accent)]" />
                  Fournisseur LLM prioritaire
                </div>
                <p className="mt-0.5 text-[11px] text-[var(--ink-muted)]">
                  En mode Auto, SunuArchi bascule automatiquement sur le prochain moteur disponible en cas de quota ou latence.
                </p>
                <div className="mt-3 flex flex-wrap gap-1.5">
                  <button
                    type="button"
                    onClick={() => onChangeSelectedProvider?.(null)}
                    className={`rounded-full border px-3 py-1 text-[11px] font-medium transition-colors ${
                      selectedProvider === null
                        ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--ink)]"
                        : "border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-muted)]"
                    }`}
                  >
                    Auto (Fallback intelligent)
                  </button>
                  {providers.map((p) => (
                    <button
                      key={p.kind}
                      type="button"
                      onClick={() => onChangeSelectedProvider?.(p.kind)}
                      className={`inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-[11px] font-medium transition-colors ${
                        selectedProvider === p.kind
                          ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--ink)]"
                          : "border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-muted)]"
                      }`}
                    >
                      <span
                        className={`h-1.5 w-1.5 rounded-full ${
                          p.configured ? "bg-[var(--ok)]" : "bg-[var(--ink-faint)]"
                        }`}
                      />
                      {p.label}
                    </button>
                  ))}
                </div>
              </div>

              {/* Orchestration & Context Graph */}
              <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 p-4 space-y-3">
                <div className="font-semibold text-[var(--ink)]">
                  Mode d&apos;orchestration des 5 agents
                </div>
                <label className="flex cursor-pointer items-start gap-2.5">
                  <input
                    type="checkbox"
                    checked={interactiveDiscovery}
                    onChange={(e) =>
                      onChangeInteractiveDiscovery?.(e.target.checked)
                    }
                    className="mt-0.5 accent-[var(--accent)]"
                  />
                  <div>
                    <div className="font-medium text-[var(--ink)]">
                      Cadrage interactif multi-étapes (style Claude / Antigravity)
                    </div>
                    <div className="text-[11px] text-[var(--ink-muted)]">
                      L&apos;agent pose des questions ciblées une par une avant de lancer la modélisation complète.
                    </div>
                  </div>
                </label>

                <div className="flex items-center justify-between rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] px-3 py-2 text-[11px]">
                  <span className="font-medium text-[var(--ink)]">
                    Context Graph Pruning (SynapseCode PPR + Knapsack)
                  </span>
                  <span className="rounded-full bg-[var(--ok-soft)] px-2 py-0.5 font-mono text-[10px] font-semibold text-[var(--ok)]">
                    Actif · -65 % tokens
                  </span>
                </div>
              </div>
            </div>
          ) : (
            <>
          {snapshot && (
            <div className="flex items-start gap-2.5 rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-2 text-[11px]">
              <FolderOpen className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[var(--accent)]" />
              <div className="min-w-0">
                <div className="font-semibold text-[var(--ink)]">
                  Fichier .env local
                </div>
                <div className="truncate font-mono text-[10px] text-[var(--ink-muted)]">
                  {snapshot.env_path}
                </div>
              </div>
            </div>
          )}

          {error && (
            <div className="flex items-start gap-2 rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-2 text-xs text-[var(--err)]">
              <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
              <span>{error}</span>
            </div>
          )}

          {savedNotice && (
            <div className="flex items-center gap-2 rounded-lg border border-[var(--ok-border)] bg-[var(--ok-soft)] px-3 py-2 text-xs text-[var(--ok)]">
              <CheckCircle2 className="h-4 w-4 shrink-0" />
              {savedNotice}
            </div>
          )}

          {isLoading ? (
            <div className="py-10 text-center text-xs text-[var(--ink-muted)]">
              Chargement de la configuration locale…
            </div>
          ) : (
            <>
              <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 p-3">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-[var(--ink)]">
                    <Activity className="h-3.5 w-3.5 text-[var(--accent)]" />{" "}
                    Diagnostic rapide des moteurs IA
                  </span>
                  {ollamaStatus && (
                    <span className="font-mono text-[10px] text-[var(--ink-faint)]">
                      {ollamaStatus.reachable
                        ? `Ollama OK (${ollamaStatus.installed_models.length} modèle(s))`
                        : "Ollama hors-ligne non détecté"}
                    </span>
                  )}
                </div>
                <div className="mt-2 flex flex-wrap gap-1.5">
                  {(
                    [
                      "groq",
                      "deepseek",
                      "gemini",
                      "claude",
                      "openai",
                      "ollama",
                    ] as const
                  ).map((kind) => {
                    const res = providerTestResults[kind];
                    return (
                      <button
                        key={kind}
                        type="button"
                        disabled={testingProvider === kind}
                        onClick={() => void handleTestProvider(kind)}
                        className={`inline-flex items-center gap-1 rounded-lg border px-2.5 py-1 font-mono text-[11px] transition-colors ${
                          res?.ok
                            ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                            : res && !res.ok
                              ? "border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
                              : "border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-muted)] hover:text-[var(--ink)]"
                        }`}
                      >
                        {testingProvider === kind && (
                          <Loader2 className="h-3 w-3 animate-spin" />
                        )}
                        Tester {kind}
                        {res?.ok && ` (${res.latency_ms}ms)`}
                      </button>
                    );
                  })}
                </div>
                {Object.values(providerTestResults)
                  .filter((r): r is ProviderTestResult => Boolean(r))
                  .slice(-1)
                  .map((last) => (
                    <p
                      key={last.kind}
                      className={`mt-2 text-[11px] ${
                        last.ok ? "text-[var(--ok)]" : "text-[var(--err)]"
                      }`}
                    >
                      {last.label} : {last.detail}
                    </p>
                  ))}
              </div>

              <OAuthConnectCard
                githubConfigured={
                  snapshot?.items.find((i) => i.key === "GITHUB_TOKEN")
                    ?.configured ?? false
                }
                trelloConfigured={
                  snapshot?.items.find((i) => i.key === "TRELLO_TOKEN")
                    ?.configured ?? false
                }
                githubClientId={drafts["GITHUB_OAUTH_CLIENT_ID"] ?? ""}
                trelloApiKey={drafts["TRELLO_API_KEY"] ?? ""}
                onUpdated={() => {
                  void reloadSettings();
                  onSaved();
                }}
              />

              <SettingSection
                title="Fournisseurs IA (Routeur Multi-LLMs + Voix Whisper)"
                items={llmItems}
                drafts={drafts}
                clearKeys={clearKeys}
                onChange={handleDraftChange}
                onClear={handleMarkClear}
              />

              <SettingSection
                title="Connecteurs externes (Trello · ClickUp · GitHub · Slack · Gmail)"
                items={connectorItems}
                drafts={drafts}
                clearKeys={clearKeys}
                onChange={handleDraftChange}
                onClear={handleMarkClear}
              />
            </>
          )}
            </>
          )}
        </div>

        <footer className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border)] bg-[var(--bg-subtle)]/70 px-5 py-3">
          <span className="inline-flex items-center gap-1.5 text-[11px] text-[var(--ink-muted)]">
            <ShieldCheck className="h-3.5 w-3.5 text-[var(--ok)]" />
            Les secrets déjà enregistrés ne sont jamais réaffichés en clair
          </span>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-md border border-[var(--border-strong)] bg-[var(--bg-panel)] px-3 py-1.5 text-xs font-semibold text-[var(--ink)] transition-colors hover:bg-[var(--bg-hover)]"
            >
              Fermer
            </button>
            <button
              type="button"
              disabled={isSaving || isLoading || !snapshot}
              onClick={() => void handleSave()}
              className="inline-flex items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-3.5 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
            >
              <RefreshCw
                className={`h-3.5 w-3.5 ${isSaving ? "animate-spin" : ""}`}
              />
              {isSaving ? "Sauvegarde…" : "Enregistrer & recharger"}
            </button>
          </div>
        </footer>
      </div>
    </div>
  );
}

interface SettingSectionProps {
  title: string;
  items: ApiSettingItem[];
  drafts: Record<string, string>;
  clearKeys: string[];
  onChange: (key: string, value: string) => void;
  onClear: (key: string) => void;
}

function SettingSection({
  title,
  items,
  drafts,
  clearKeys,
  onChange,
  onClear,
}: SettingSectionProps) {
  if (items.length === 0) return null;

  return (
    <section className="space-y-2">
      <h3 className="text-[10px] font-bold tracking-wider text-[var(--ink-faint)] uppercase">
        {title}
      </h3>
      <div className="divide-y divide-[var(--border)] overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)]/35">
        {items.map((item) => {
          const markedForClear = clearKeys.includes(item.key);
          const isSet = item.configured && !markedForClear;
          return (
            <div
              key={item.key}
              className="grid grid-cols-1 gap-2 px-3.5 py-2.5 sm:grid-cols-12 sm:items-center"
            >
              <div className="sm:col-span-5">
                <div className="text-xs font-semibold text-[var(--ink)]">
                  {item.label}
                </div>
                <div className="mt-0.5 flex items-center gap-1.5">
                  <code className="font-mono text-[10px] text-[var(--ink-faint)]">
                    {item.key}
                  </code>
                  <span
                    className={`rounded border px-1.5 py-0.5 text-[9px] font-semibold ${
                      markedForClear
                        ? "border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
                        : isSet
                          ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                          : "border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-faint)]"
                    }`}
                  >
                    {markedForClear
                      ? "Sera effacé"
                      : isSet
                        ? "Configuré"
                        : "Vide"}
                  </span>
                </div>
              </div>

              <div className="flex items-center gap-1.5 sm:col-span-7">
                <input
                  type={item.is_secret ? "password" : "text"}
                  autoComplete="off"
                  spellCheck={false}
                  value={drafts[item.key] ?? ""}
                  onChange={(e) => onChange(item.key, e.target.value)}
                  placeholder={
                    item.is_secret && isSet
                      ? `Actuel : ${item.value_preview} (laisser vide pour garder)`
                      : item.placeholder
                  }
                  className="w-full rounded-md border border-[var(--border-strong)] bg-[var(--bg-panel)] px-2.5 py-1.5 font-mono text-xs text-[var(--ink)] placeholder:font-sans placeholder:text-[var(--ink-faint)] focus:border-[var(--accent)] focus:outline-none"
                />
                {item.configured && !markedForClear && (
                  <button
                    type="button"
                    title={`Effacer ${item.key}`}
                    aria-label={`Effacer ${item.key}`}
                    onClick={() => onClear(item.key)}
                    className="rounded-md border border-[var(--border)] bg-[var(--bg-panel)] p-1.5 text-[var(--ink-muted)] transition-colors hover:border-[var(--err-border)] hover:bg-[var(--err-soft)] hover:text-[var(--err)]"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                )}
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}

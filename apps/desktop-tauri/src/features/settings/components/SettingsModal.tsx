import { useEffect, useState } from "react";
import {
  CheckCircle2,
  FolderOpen,
  KeyRound,
  RefreshCw,
  ShieldCheck,
  Trash2,
  X,
} from "lucide-react";

import {
  fetchApiSettings,
  saveApiSettings,
} from "../../../shared/api/bridge";
import type {
  ApiSettingItem,
  SettingsSnapshot,
} from "../../../shared/schemas/sunuarchi";

interface SettingsModalProps {
  open: boolean;
  onClose: () => void;
  onSaved: () => void;
}

export function SettingsModal({ open, onClose, onSaved }: SettingsModalProps) {
  const [snapshot, setSnapshot] = useState<SettingsSnapshot | null>(null);
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const [clearKeys, setClearKeys] = useState<string[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    let active = true;
    setIsLoading(true);
    setError(null);
    setSavedNotice(null);
    setDrafts({});
    setClearKeys([]);

    fetchApiSettings()
      .then((data) => {
        if (!active) return;
        setSnapshot(data);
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
          err instanceof Error
            ? err.message
            : "Impossible de charger les paramètres locaux."
        );
      })
      .finally(() => {
        if (active) setIsLoading(false);
      });

    return () => {
      active = false;
    };
  }, [open]);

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
      setError(
        err instanceof Error ? err.message : "Échec de la sauvegarde locale."
      );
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
      className="fixed inset-0 z-50 flex items-center justify-center bg-[#111827]/45 p-4"
    >
      <div className="flex max-h-[88vh] w-full max-w-2xl flex-col overflow-hidden rounded-lg border border-[#E4E0D6] bg-white shadow-xl">
        <header className="flex items-center justify-between border-b border-[#E4E0D6] bg-[#FAF9F6] px-5 py-3.5">
          <div className="flex items-center gap-2">
            <KeyRound className="h-4 w-4 text-[#A46F14]" />
            <div>
              <h2
                id="settings-modal-title"
                className="text-sm font-bold text-[#111827]"
              >
                Paramètres · Clés API &amp; Connecteurs
              </h2>
              <p className="text-[11px] text-[#6B7280]">
                Enregistrées localement sur votre PC · rechargement à chaud sans
                redémarrer
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer les paramètres"
            className="rounded-md p-1.5 text-[#6B7280] transition-colors hover:bg-[#E4E0D6]/60 hover:text-[#111827]"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <div className="flex-1 space-y-5 overflow-y-auto px-5 py-4">
          {snapshot && (
            <div className="flex items-start gap-2 rounded-md border border-[#E4E0D6] bg-[#F7F5F0] px-3 py-2 text-[11px] text-[#374151]">
              <FolderOpen className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[#A46F14]" />
              <div className="min-w-0">
                <div className="font-semibold text-[#111827]">
                  Fichier .env local
                </div>
                <div className="truncate font-mono text-[10px] text-[#4B5563]">
                  {snapshot.env_path}
                </div>
              </div>
            </div>
          )}

          {error && (
            <div className="rounded-md border border-[#FECACA] bg-[#FEF2F2] px-3 py-2 text-xs text-[#991B1B]">
              {error}
            </div>
          )}

          {savedNotice && (
            <div className="flex items-center gap-2 rounded-md border border-[#BBF7D0] bg-[#F0FDF4] px-3 py-2 text-xs text-[#166534]">
              <CheckCircle2 className="h-4 w-4 shrink-0" />
              {savedNotice}
            </div>
          )}

          {isLoading ? (
            <div className="py-10 text-center text-xs text-[#6B7280]">
              Chargement de la configuration locale…
            </div>
          ) : (
            <>
              <SettingSection
                title="Fournisseurs IA (Routeur Multi-LLMs + Voix)"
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
        </div>

        <footer className="flex flex-wrap items-center justify-between gap-2 border-t border-[#E4E0D6] bg-[#FAF9F6] px-5 py-3">
          <span className="inline-flex items-center gap-1.5 text-[11px] text-[#4B5563]">
            <ShieldCheck className="h-3.5 w-3.5 text-[#166534]" />
            Les secrets déjà enregistrés ne sont jamais réaffichés en clair
          </span>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-md border border-[#D8D3C8] bg-white px-3 py-1.5 text-xs font-semibold text-[#374151] transition-colors hover:border-[#111827]"
            >
              Fermer
            </button>
            <button
              type="button"
              disabled={isSaving || isLoading || !snapshot}
              onClick={() => void handleSave()}
              className="inline-flex items-center gap-1.5 rounded-md bg-[#111827] px-3.5 py-1.5 text-xs font-semibold text-white transition-transform hover:bg-[#1F2937] active:scale-[0.97] disabled:opacity-50"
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
    <section className="space-y-2.5">
      <h3 className="text-[11px] font-bold tracking-wider text-[#4B5563] uppercase">
        {title}
      </h3>
      <div className="divide-y divide-[#EFECE4] rounded-md border border-[#E4E0D6]">
        {items.map((item) => {
          const markedForClear = clearKeys.includes(item.key);
          const isSet = item.configured && !markedForClear;
          return (
            <div
              key={item.key}
              className="grid grid-cols-1 gap-2 px-3 py-2.5 sm:grid-cols-12 sm:items-center"
            >
              <div className="sm:col-span-5">
                <div className="flex items-center gap-1.5">
                  <span className="text-xs font-semibold text-[#111827]">
                    {item.label}
                  </span>
                </div>
                <div className="mt-0.5 flex items-center gap-1.5">
                  <code className="font-mono text-[10px] text-[#6B7280]">
                    {item.key}
                  </code>
                  <span
                    className={`rounded px-1.5 py-0.5 text-[9px] font-semibold ${
                      isSet
                        ? "bg-[#DCFCE7] text-[#166534]"
                        : "bg-[#F3F4F6] text-[#6B7280]"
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
                  className="w-full rounded-md border border-[#D8D3C8] bg-[#FAF9F6] px-2.5 py-1.5 font-mono text-xs text-[#111827] placeholder:font-sans placeholder:text-[#9CA3AF] focus:border-[#A46F14] focus:bg-white focus:outline-none"
                />
                {item.configured && !markedForClear && (
                  <button
                    type="button"
                    title={`Effacer ${item.key}`}
                    aria-label={`Effacer ${item.key}`}
                    onClick={() => onClear(item.key)}
                    className="rounded-md border border-[#E4E0D6] p-1.5 text-[#6B7280] transition-colors hover:border-[#FECACA] hover:bg-[#FEF2F2] hover:text-[#991B1B]"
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

import { useRef, useState } from "react";
import {
  AlertCircle,
  ArrowUp,
  CheckCircle2,
  ChevronDown,
  Loader2,
  Mic,
  Paperclip,
  Square,
} from "lucide-react";

import { transcribeVoiceBase64 } from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  ProviderInfo,
  ProviderKind,
} from "../../../shared/schemas/sunuarchi";

interface PromptComposerProps {
  need: string;
  onChangeNeed: (value: string) => void;
  onSubmit: () => void;
  isLoading: boolean;
  providers: ProviderInfo[];
  selectedProvider: ProviderKind | null;
  onSelectProvider: (kind: ProviderKind | null) => void;
  refiningProjectName?: string | null;
  onExitRefineMode?: () => void;
  interactiveDiscovery?: boolean;
  onToggleInteractiveDiscovery?: () => void;
}

export const SCENARIO_PRESETS: readonly {
  tag: string;
  label: string;
  summary: string;
  prompt: string;
}[] = [
  {
    tag: "PropTech & Social",
    label: "Gestion Locative · Réseau Social",
    summary: "Publications biens, likes, modération, recommandation, baux, cautions & incidents photo",
    prompt:
      "Application de gestion locative qui se comporte comme un réseau social : les propriétaires publient leurs biens, les utilisateurs réagissent (likes, commentaires), un admin modère les contenus et pilote la mise en avant avec un système de recommandation. Discussion directe pour location/vente, gestion complète des contrats, baux, cautions, paiements et quittances, plus signalements d'incidents avec photo envoyée au bailleur.",
  },
  {
    tag: "E-Commerce",
    label: "Boutique Wave · Stock & Crédit",
    summary: "Produits, ventes comptant/crédit, Wave & Orange Money",
    prompt:
      "Application de gestion pour une boutique à Keur Massar : suivi des produits et stocks, ventes au comptant ou à crédit client, paiements Wave et Orange Money, génération de reçus et alertes de rupture.",
  },
  {
    tag: "Éducation",
    label: "Stages & Soutenances GL",
    summary: "Conventions, encadreurs, jurys, notes & mémoires",
    prompt:
      "Système de gestion des stages et soutenances pour étudiants en Génie Logiciel : dépôt de conventions, suivi des encadreurs, jurys, notes et archivage des mémoires.",
  },
];

type VoiceNotice = {
  tone: "info" | "ok" | "error";
  text: string;
};

export function PromptComposer({
  need,
  onChangeNeed,
  onSubmit,
  isLoading,
  providers,
  selectedProvider,
  onSelectProvider,
  refiningProjectName,
  onExitRefineMode,
  interactiveDiscovery = false,
  onToggleInteractiveDiscovery,
}: PromptComposerProps) {
  const [isRecording, setIsRecording] = useState(false);
  const [isTranscribing, setIsTranscribing] = useState(false);
  const [voiceNotice, setVoiceNotice] = useState<VoiceNotice | null>(null);
  const recorderRef = useRef<MediaRecorder | null>(null);
  const chunksRef = useRef<Blob[]>([]);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  async function runTranscription(blob: Blob, filename: string): Promise<void> {
    setIsTranscribing(true);
    setVoiceNotice({ tone: "info", text: "Transcription Whisper…" });
    try {
      const base64 = await blobToBase64(blob);
      const text = await transcribeVoiceBase64(base64, filename);
      onChangeNeed(need.trim() ? `${need.trim()}\n${text}` : text);
      setVoiceNotice({ tone: "ok", text: "Audio transcrit." });
    } catch (err) {
      setVoiceNotice({
        tone: "error",
        text: extractErrorMessage(err, "Échec de la transcription vocale."),
      });
    } finally {
      setIsTranscribing(false);
    }
  }

  async function toggleRecording(): Promise<void> {
    if (isRecording) {
      recorderRef.current?.stop();
      setIsRecording(false);
      return;
    }

    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const mimeType = MediaRecorder.isTypeSupported("audio/webm;codecs=opus")
        ? "audio/webm;codecs=opus"
        : "audio/webm";
      const recorder = new MediaRecorder(stream, { mimeType });
      chunksRef.current = [];

      recorder.ondataavailable = (ev) => {
        if (ev.data.size > 0) {
          chunksRef.current.push(ev.data);
        }
      };

      recorder.onstop = () => {
        stream.getTracks().forEach((t) => t.stop());
        const blob = new Blob(chunksRef.current, { type: mimeType });
        void runTranscription(blob, "besoin_client.webm");
      };

      recorderRef.current = recorder;
      recorder.start();
      setIsRecording(true);
      setVoiceNotice({
        tone: "info",
        text: "Enregistrement en cours… cliquez sur Arrêter.",
      });
    } catch (err) {
      setVoiceNotice({
        tone: "error",
        text: extractErrorMessage(
          err,
          "Micro indisponible ou permission refusée par Windows."
        ),
      });
    }
  }

  function handleAudioFileSelect(
    event: React.ChangeEvent<HTMLInputElement>
  ): void {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;
    void runTranscription(file, file.name);
  }

  function handleKeyDown(event: React.KeyboardEvent<HTMLTextAreaElement>): void {
    if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
      event.preventDefault();
      const minLen = refiningProjectName ? 4 : 8;
      if (!isLoading && need.trim().length >= minLen) {
        onSubmit();
      }
    }
  }

  const minLen = refiningProjectName ? 4 : 8;
  const canSubmit =
    !isLoading && !isTranscribing && need.trim().length >= minLen;
  const activeCount = providers.filter((p) => p.configured).length;

  return (
    <div
      className="rounded-[20px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] p-3.5 transition-[border-color,box-shadow] duration-150 focus-within:border-[var(--accent-border)] focus-within:ring-[3px] focus-within:ring-[var(--accent-soft)]"
      style={{ boxShadow: "var(--shadow-composer)" }}
    >
      {refiningProjectName && (
        <div className="mb-2 flex items-center justify-between gap-2 border-b border-[var(--border)] pb-2 text-[11px]">
          <span className="inline-flex min-w-0 items-center gap-1.5 font-medium text-[var(--ink-muted)]">
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-[var(--accent)]" />
            <span className="truncate">
              Itération sur{" "}
              <strong className="font-semibold text-[var(--ink)]">
                {refiningProjectName}
              </strong>
            </span>
          </span>
          {onExitRefineMode && (
            <button
              type="button"
              onClick={onExitRefineMode}
              className="shrink-0 rounded-full border border-[var(--border)] px-2 py-0.5 text-[10px] font-medium text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
            >
              Nouveau projet
            </button>
          )}
        </div>
      )}

      <textarea
        rows={3}
        value={need}
        onChange={(e) => onChangeNeed(e.target.value)}
        onKeyDown={handleKeyDown}
        placeholder={
          refiningProjectName
            ? "Ex. « Ajoute une entité Livreur avec suivi GPS et recalcule les sprints »…"
            : "Décrivez le projet logiciel à concevoir, ou dictez-le au micro…"
        }
        className="w-full resize-none bg-transparent px-1 py-0.5 text-[13.5px] leading-relaxed text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:outline-none"
      />

      {voiceNotice && (
        <div
          role={voiceNotice.tone === "error" ? "alert" : "status"}
          className={`mb-2.5 flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-[11.5px] ${
            voiceNotice.tone === "error"
              ? "bg-[var(--err-soft)] text-[var(--err)]"
              : voiceNotice.tone === "ok"
                ? "bg-[var(--ok-soft)] text-[var(--ok)]"
                : "bg-[var(--bg-hover)] text-[var(--ink-muted)]"
          }`}
        >
          {voiceNotice.tone === "error" ? (
            <AlertCircle className="h-3.5 w-3.5 shrink-0" />
          ) : voiceNotice.tone === "ok" ? (
            <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
          ) : (
            <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin" />
          )}
          <span className="min-w-0 truncate">{voiceNotice.text}</span>
        </div>
      )}

      {/* Calm Inner Action Bar */}
      <div className="mt-2 flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border)] pt-2.5">
        <div className="flex flex-wrap items-center gap-1">
          <button
            type="button"
            disabled={isLoading || isTranscribing}
            onClick={() => void toggleRecording()}
            title={isRecording ? "Arrêter la dictée" : "Dicter au micro"}
            className={`inline-flex h-7 items-center gap-1.5 rounded-full px-2.5 text-xs font-medium transition-[transform,background-color,color] duration-150 active:scale-[0.97] disabled:opacity-45 ${
              isRecording
                ? "bg-[var(--err-soft)] text-[var(--err)]"
                : "text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
            }`}
          >
            {isRecording ? (
              <>
                <Square className="h-2.5 w-2.5 fill-current" />
                <span>Arrêter</span>
              </>
            ) : (
              <>
                <Mic className="h-3.5 w-3.5" />
                <span className="hidden sm:inline">Dicter</span>
              </>
            )}
          </button>

          <input
            ref={fileInputRef}
            type="file"
            accept=".webm,.wav,.mp3,.ogg,.m4a,audio/*"
            onChange={handleAudioFileSelect}
            className="hidden"
          />
          <button
            type="button"
            disabled={isLoading || isTranscribing || isRecording}
            onClick={() => fileInputRef.current?.click()}
            title="Importer une note vocale (.mp3, .wav, .m4a, .ogg, .webm)"
            aria-label="Importer un fichier audio"
            className="flex h-7 w-7 items-center justify-center rounded-full text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)] disabled:opacity-45"
          >
            <Paperclip className="h-3.5 w-3.5" />
          </button>

          <span
            aria-hidden="true"
            className="mx-0.5 h-3.5 w-px bg-[var(--border)]"
          />

          <div className="relative flex items-center">
            <select
              aria-label="Modèle LLM"
              value={selectedProvider ?? "auto"}
              onChange={(e) => {
                const val = e.target.value;
                onSelectProvider(
                  val === "auto" ? null : (val as ProviderKind)
                );
              }}
              style={{ appearance: "none", WebkitAppearance: "none" }}
              className="h-7 cursor-pointer appearance-none rounded-full bg-[var(--bg-subtle)] py-0 pr-7 pl-2.5 text-[11.5px] font-medium text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)] focus:outline-none"
            >
              <option value="auto" className="bg-[var(--bg-panel)]">
                Auto ({activeCount} actif{activeCount > 1 ? "s" : ""})
              </option>
              {providers.map((provider) => (
                <option
                  key={provider.kind}
                  value={provider.kind}
                  className="bg-[var(--bg-panel)]"
                >
                  {provider.label}
                  {provider.offline
                    ? " · Offline"
                    : provider.configured
                      ? ""
                      : " (clé requise)"}
                </option>
              ))}
            </select>
            <ChevronDown className="pointer-events-none absolute right-2 h-3 w-3 text-[var(--ink-faint)]" />
          </div>

          {!refiningProjectName && onToggleInteractiveDiscovery && (
            <>
              <span
                aria-hidden="true"
                className="mx-0.5 h-3.5 w-px bg-[var(--border)]"
              />
              <button
                type="button"
                disabled={isLoading}
                onClick={onToggleInteractiveDiscovery}
                title="Lorsque activé, l'agent pose d'abord 3 à 5 questions à choix multiple (style Claude Code) avant de générer l'architecture"
                className={`inline-flex h-7 items-center gap-1.5 rounded-full border px-2.5 text-[11px] font-medium transition-colors ${
                  interactiveDiscovery
                    ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                    : "border-transparent bg-[var(--bg-subtle)] text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
                }`}
              >
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    interactiveDiscovery
                      ? "bg-[var(--accent)]"
                      : "bg-[var(--ink-faint)]"
                  }`}
                />
                <span>Cadrage Q&amp;R</span>
              </button>
            </>
          )}
        </div>

        <div className="flex items-center gap-2">
          <span className="hidden font-mono text-[10px] text-[var(--ink-faint)] sm:inline">
            Ctrl+↵
          </span>
          <button
            type="button"
            disabled={!canSubmit}
            onClick={onSubmit}
            title={
              !refiningProjectName && interactiveDiscovery
                ? "Lancer le cadrage interactif Q&R (Ctrl+Entrée)"
                : "Lancer les agents (Ctrl+Entrée)"
            }
            aria-label="Lancer l'analyse"
            className="flex h-8 w-8 items-center justify-center rounded-full bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)] transition-[transform,background-color] duration-150 hover:bg-[var(--btn-solid-hover)] active:scale-[0.94] disabled:cursor-not-allowed disabled:opacity-30"
          >
            {isLoading ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <ArrowUp className="h-4 w-4" strokeWidth={2} />
            )}
          </button>
        </div>
      </div>
    </div>
  );
}

function blobToBase64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onloadend = () => {
      if (typeof reader.result === "string") {
        resolve(reader.result);
      } else {
        reject(new Error("Lecture audio impossible"));
      }
    };
    reader.onerror = () => reject(new Error("Erreur de lecture du flux audio"));
    reader.readAsDataURL(blob);
  });
}

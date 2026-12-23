import { useRef, useState } from "react";
import {
  AlertCircle,
  ArrowUp,
  CheckCircle2,
  Loader2,
  Mic,
  Paperclip,
  Square,
} from "lucide-react";

import { transcribeVoiceBase64 } from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";

interface PromptComposerProps {
  need: string;
  onChangeNeed: (value: string) => void;
  onSubmit: () => void;
  isLoading: boolean;
}

export const SCENARIO_PRESETS: readonly { label: string; prompt: string }[] = [
  {
    label: "Boutique Wave · Keur Massar",
    prompt:
      "Application de gestion pour une boutique à Keur Massar : suivi des produits et stocks, ventes au comptant ou à crédit client, paiements Wave et Orange Money, génération de reçus et alertes de rupture.",
  },
  {
    label: "Pharmacie de Garde · Dakar",
    prompt:
      "Plateforme de localisation des pharmacies de garde à Dakar avec recherche de disponibilité de médicaments, réservation en ligne, suivi d'ordonnances et paiement mobile.",
  },
  {
    label: "Gestion Stages · ISI",
    prompt:
      "Système de gestion des stages et soutenances pour étudiants en Génie Logiciel à l'ISI : dépôt de conventions, suivi des encadreurs, jurys, notes et archivage des mémoires.",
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
}: PromptComposerProps) {
  const [isRecording, setIsRecording] = useState(false);
  const [isTranscribing, setIsTranscribing] = useState(false);
  const [voiceNotice, setVoiceNotice] = useState<VoiceNotice | null>(null);
  const recorderRef = useRef<MediaRecorder | null>(null);
  const chunksRef = useRef<Blob[]>([]);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  async function runTranscription(blob: Blob, filename: string): Promise<void> {
    setIsTranscribing(true);
    setVoiceNotice({ tone: "info", text: "Transcription Whisper en cours…" });
    try {
      const base64 = await blobToBase64(blob);
      const text = await transcribeVoiceBase64(base64, filename);
      onChangeNeed(need.trim() ? `${need.trim()}\n${text}` : text);
      setVoiceNotice({ tone: "ok", text: "Audio transcrit avec succès." });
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
        text: "Écoute en cours… cliquez sur Arrêter pour transcrire.",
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
      if (!isLoading && need.trim().length >= 8) {
        onSubmit();
      }
    }
  }

  const canSubmit = !isLoading && !isTranscribing && need.trim().length >= 8;

  return (
    <div
      className="rounded-xl border border-[var(--border-strong)] bg-[var(--bg-elevated)] p-2.5 transition-colors focus-within:border-[var(--accent)]"
      style={{ boxShadow: "var(--shadow-float)" }}
    >
      <textarea
        rows={3}
        value={need}
        onChange={(e) => onChangeNeed(e.target.value)}
        onKeyDown={handleKeyDown}
        placeholder="Décrivez votre projet logiciel (acteurs, règles métier, paiements Wave/OM…)"
        className="w-full resize-none bg-transparent px-1.5 py-1 text-xs leading-relaxed text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:outline-none"
      />

      {voiceNotice && (
        <div
          className={`mb-2 flex items-start gap-1.5 rounded-lg border px-2.5 py-1.5 text-[11px] ${
            voiceNotice.tone === "error"
              ? "border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
              : voiceNotice.tone === "ok"
                ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                : "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
          }`}
        >
          {voiceNotice.tone === "error" ? (
            <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
          ) : voiceNotice.tone === "ok" ? (
            <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0" />
          ) : (
            <Loader2 className="mt-0.5 h-3.5 w-3.5 shrink-0 animate-spin" />
          )}
          <span className="min-w-0 break-words">{voiceNotice.text}</span>
        </div>
      )}

      <div className="flex items-center justify-between gap-2 border-t border-[var(--border)] pt-2">
        <div className="flex items-center gap-1">
          <button
            type="button"
            disabled={isLoading || isTranscribing}
            onClick={() => void toggleRecording()}
            title={isRecording ? "Arrêter la dictée" : "Dicter au micro (Whisper)"}
            className={`inline-flex h-8 items-center gap-1.5 rounded-lg border px-2.5 text-xs font-medium transition-transform active:scale-[0.97] disabled:opacity-50 ${
              isRecording
                ? "border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
                : "border-[var(--border)] bg-[var(--bg-subtle)] text-[var(--ink-muted)] hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
            }`}
          >
            {isRecording ? (
              <>
                <Square className="h-3 w-3 fill-current" />
                <span>Arrêter</span>
              </>
            ) : (
              <>
                <Mic className="h-3.5 w-3.5" />
                <span>Dicter</span>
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
            className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 text-xs font-medium text-[var(--ink-muted)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink)] disabled:opacity-50"
          >
            <Paperclip className="h-3.5 w-3.5" />
            <span className="hidden sm:inline">Audio</span>
          </button>
        </div>

        <div className="flex items-center gap-2">
          <span className="hidden font-mono text-[10px] text-[var(--ink-faint)] sm:inline">
            Ctrl+↵
          </span>
          <button
            type="button"
            disabled={!canSubmit}
            onClick={onSubmit}
            className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-[var(--accent)] px-3 text-xs font-semibold text-white transition-transform hover:bg-[var(--accent-hover)] active:scale-[0.97] disabled:cursor-not-allowed disabled:opacity-45"
          >
            {isLoading ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                <span>Exécution…</span>
              </>
            ) : (
              <>
                <span>Lancer</span>
                <ArrowUp className="h-3.5 w-3.5" />
              </>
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

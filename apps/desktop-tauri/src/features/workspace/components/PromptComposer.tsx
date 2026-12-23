import { useRef, useState } from "react";
import { Loader2, Mic, Play, Square } from "lucide-react";

import { transcribeVoiceBase64 } from "../../../shared/api/bridge";

interface PromptComposerProps {
  need: string;
  onChangeNeed: (value: string) => void;
  onSubmit: () => void;
  isLoading: boolean;
}

const PRESETS: readonly { label: string; prompt: string }[] = [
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

export function PromptComposer({
  need,
  onChangeNeed,
  onSubmit,
  isLoading,
}: PromptComposerProps) {
  const [isRecording, setIsRecording] = useState(false);
  const [voiceStatus, setVoiceStatus] = useState<string | null>(null);
  const recorderRef = useRef<MediaRecorder | null>(null);
  const chunksRef = useRef<Blob[]>([]);

  async function toggleRecording(): Promise<void> {
    if (isRecording) {
      recorderRef.current?.stop();
      setIsRecording(false);
      return;
    }

    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const recorder = new MediaRecorder(stream);
      chunksRef.current = [];

      recorder.ondataavailable = (ev) => {
        if (ev.data.size > 0) {
          chunksRef.current.push(ev.data);
        }
      };

      recorder.onstop = async () => {
        stream.getTracks().forEach((t) => t.stop());
        const blob = new Blob(chunksRef.current, { type: "audio/webm" });
        setVoiceStatus("Transcription Whisper en cours...");
        try {
          const base64 = await blobToBase64(blob);
          const text = await transcribeVoiceBase64(base64, "besoin_client.webm");
          onChangeNeed(need.trim() ? `${need.trim()}\n${text}` : text);
          setVoiceStatus("Vocal transcrit avec succès.");
        } catch (err) {
          setVoiceStatus(
            err instanceof Error ? err.message : "Erreur transcription vocale"
          );
        }
      };

      recorderRef.current = recorder;
      recorder.start();
      setIsRecording(true);
      setVoiceStatus("Enregistrement en cours... cliquez pour arrêter.");
    } catch {
      setVoiceStatus("Micro indisponible ou permission refusée.");
    }
  }

  return (
    <section className="rounded-lg border border-[#E4E0D6] bg-white p-4">
      <div className="mb-2 flex items-center justify-between">
        <h2 className="text-sm font-bold text-[#111827]">
          Besoin client ou cahier des charges
        </h2>
        <span className="text-[11px] text-[#6B7280]">
          Texte libre ou vocal Whisper
        </span>
      </div>

      <textarea
        rows={4}
        value={need}
        onChange={(e) => onChangeNeed(e.target.value)}
        placeholder="Décrivez le projet logiciel à concevoir (acteurs, règles métier, paiements Wave/OM, contraintes...)"
        className="w-full resize-none rounded-md border border-[#D8D3C8] bg-[#FAF9F6] px-3 py-2 text-sm text-[#111827] placeholder:text-[#9CA3AF] focus:border-[#111827] focus:bg-white focus:outline-none"
      />

      <div className="mt-2 flex flex-wrap items-center gap-1.5">
        {PRESETS.map((preset) => (
          <button
            key={preset.label}
            type="button"
            disabled={isLoading}
            onClick={() => onChangeNeed(preset.prompt)}
            className="rounded border border-[#E4E0D6] bg-[#F7F5F0] px-2 py-1 text-[11px] font-medium text-[#374151] transition-colors hover:border-[#111827] hover:text-[#111827] disabled:opacity-50"
          >
            {preset.label}
          </button>
        ))}
      </div>

      <div className="mt-3 flex items-center justify-between gap-2 border-t border-[#F0EDE6] pt-3">
        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={isLoading}
            onClick={() => void toggleRecording()}
            className={`inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-semibold transition-transform active:scale-[0.97] ${
              isRecording
                ? "border-[#991B1B] bg-[#FEF2F2] text-[#991B1B]"
                : "border-[#D8D3C8] bg-white text-[#111827] hover:border-[#111827]"
            }`}
          >
            {isRecording ? (
              <>
                <Square className="h-3.5 w-3.5" /> Arrêter
              </>
            ) : (
              <>
                <Mic className="h-3.5 w-3.5" /> Dicter au micro
              </>
            )}
          </button>
          {voiceStatus && (
            <span className="text-[11px] text-[#4B5563]">{voiceStatus}</span>
          )}
        </div>

        <button
          type="button"
          disabled={isLoading || need.trim().length < 8}
          onClick={onSubmit}
          className="inline-flex items-center gap-2 rounded-md bg-[#A46F14] px-4 py-2 text-xs font-semibold text-white transition-transform hover:bg-[#8A5B0E] active:scale-[0.97] disabled:cursor-not-allowed disabled:opacity-50"
        >
          {isLoading ? (
            <>
              <Loader2 className="h-3.5 w-3.5 animate-spin" /> Exécution des 4
              agents...
            </>
          ) : (
            <>
              <Play className="h-3.5 w-3.5" /> Lancer les 4 Agents
            </>
          )}
        </button>
      </div>
    </section>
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

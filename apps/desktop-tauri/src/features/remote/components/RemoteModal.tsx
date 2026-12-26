import { useEffect, useState } from "react";
import {
  Check,
  Copy,
  Globe,
  Loader2,
  Power,
  RefreshCw,
  ShieldCheck,
  Smartphone,
  Wifi,
  X,
} from "lucide-react";

import {
  getRemoteStatus,
  revokeRemoteSessions,
  startRemoteServer,
  startRemoteTunnel,
  stopRemoteServer,
  stopRemoteTunnel,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type { RemoteStatus } from "../../../shared/schemas/sunuarchi";

interface RemoteModalProps {
  open: boolean;
  onClose: () => void;
  onStatusChange: (status: RemoteStatus) => void;
}

export function RemoteModal({
  open,
  onClose,
  onStatusChange,
}: RemoteModalProps) {
  const [status, setStatus] = useState<RemoteStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [tunnelBusy, setTunnelBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!open) return;
    setError(null);
    getRemoteStatus()
      .then((s) => {
        setStatus(s);
        onStatusChange(s);
      })
      .catch((err) =>
        setError(extractErrorMessage(err, "Impossible de lire l'état Remote."))
      );

    function onKeyDown(e: KeyboardEvent): void {
      if (e.key === "Escape") onClose();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose, onStatusChange]);

  if (!open) return null;

  async function runAction(fn: () => Promise<RemoteStatus>): Promise<void> {
    setBusy(true);
    setError(null);
    try {
      const next = await fn();
      setStatus(next);
      onStatusChange(next);
    } catch (err) {
      setError(extractErrorMessage(err, "Opération Remote échouée."));
    } finally {
      setBusy(false);
    }
  }

  async function handleToggleTunnel(): Promise<void> {
    setTunnelBusy(true);
    setError(null);
    try {
      const next = status?.tunnel_active
        ? await stopRemoteTunnel()
        : await startRemoteTunnel();
      setStatus(next);
      onStatusChange(next);
    } catch (err) {
      setError(
        extractErrorMessage(err, "Impossible de démarrer le tunnel HTTPS.")
      );
    } finally {
      setTunnelBusy(false);
    }
  }

  async function copyUrl(): Promise<void> {
    if (!status?.pair_url) return;
    try {
      await navigator.clipboard.writeText(status.pair_url);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  }

  const running = Boolean(status?.running);
  const displayUrl = status?.tunnel_url ?? status?.local_url ?? "";

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="remote-modal-title"
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-[2px]"
    >
      <div
        className="w-full max-w-lg overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-panel)]"
        style={{ boxShadow: "var(--shadow-modal)" }}
      >
        <header className="flex items-start justify-between border-b border-[var(--border)] px-5 py-4">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-xl border border-[var(--border-strong)] bg-[var(--bg-subtle)] text-[var(--accent)]">
              <Smartphone className="h-4 w-4" />
            </div>
            <div>
              <h2
                id="remote-modal-title"
                className="font-display text-base font-semibold text-[var(--ink)]"
              >
                Mode Remote · Piloter depuis votre téléphone
              </h2>
              <p className="text-[11.5px] text-[var(--ink-muted)]">
                Tout s&apos;exécute sur ce PC · Streaming temps réel SSE
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer la fenêtre Remote"
            className="rounded-lg p-1.5 text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <div className="space-y-4 px-5 py-4">
          {/* Primary Power Strip */}
          <div className="flex items-center justify-between gap-3 rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/70 p-3.5">
            <div className="flex items-center gap-2.5">
              <span
                className={`h-2.5 w-2.5 rounded-full ${
                  running ? "bg-[var(--ok)]" : "bg-[var(--ink-faint)]"
                }`}
              />
              <div>
                <div className="text-xs font-semibold text-[var(--ink)]">
                  {running ? "Serveur Remote actif" : "Serveur Remote arrêté"}
                </div>
                <div className="font-mono text-[11px] text-[var(--ink-faint)] tabular-nums">
                  {running
                    ? `${status?.lan_ip}:${status?.port}`
                    : "Aucune connexion entrante autorisée"}
                </div>
              </div>
            </div>

            <button
              type="button"
              disabled={busy}
              onClick={() =>
                void runAction(() =>
                  running ? stopRemoteServer() : startRemoteServer(8787)
                )
              }
              className={`inline-flex h-8 items-center gap-1.5 rounded-full px-3.5 text-xs font-semibold transition-[transform,background-color] duration-150 active:scale-[0.97] disabled:opacity-45 ${
                running
                  ? "border border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
                  : "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)] hover:bg-[var(--btn-solid-hover)]"
              }`}
            >
              {busy ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
              ) : (
                <Power className="h-3.5 w-3.5" />
              )}
              <span>{running ? "Arrêter" : "Activer"}</span>
            </button>
          </div>

          {error && (
            <div
              role="alert"
              className="rounded-xl border border-[var(--err-border)] bg-[var(--err-soft)] px-3.5 py-2.5 text-xs text-[var(--err)]"
            >
              {error}
            </div>
          )}

          {running && status && (
            <>
              {/* QR Code & Pairing URL */}
              <div className="grid grid-cols-1 gap-4 rounded-xl border border-[var(--border)] bg-[var(--bg-elevated)] p-4 sm:grid-cols-12 sm:items-center">
                <div className="flex justify-center sm:col-span-5">
                  <div className="rounded-xl border border-[var(--border-strong)] bg-white p-2.5">
                    <img
                      src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(status.qr_svg)}`}
                      alt="QR Code d'appairage SunuArchi Remote"
                      className="h-40 w-40"
                    />
                  </div>
                </div>

                <div className="space-y-2.5 sm:col-span-7">
                  <div className="inline-flex items-center gap-1.5 rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-0.5 font-mono text-[10px] text-[var(--ink-muted)]">
                    {status.tunnel_active ? (
                      <>
                        <Globe className="h-3 w-3 text-[var(--ok)]" />
                        <span>Tunnel HTTPS 4G actif</span>
                      </>
                    ) : (
                      <>
                        <Wifi className="h-3 w-3 text-[var(--accent)]" />
                        <span>Wi-Fi local / Partage de connexion</span>
                      </>
                    )}
                  </div>

                  <p className="text-xs leading-relaxed text-[var(--ink-muted)]">
                    Scannez ce QR Code avec l&apos;appareil photo de votre
                    téléphone. L&apos;appairage est chiffré par jeton 256 bits
                    sans exposer vos clés API.
                  </p>

                  <div className="truncate rounded-lg border border-[var(--border)] bg-[var(--bg-code)] px-2.5 py-1.5 font-mono text-[10.5px] text-[var(--ink-muted)]">
                    {displayUrl}
                  </div>

                  <div className="flex flex-wrap gap-1.5 pt-0.5">
                    <button
                      type="button"
                      onClick={() => void copyUrl()}
                      className="inline-flex h-7 items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-[var(--bg-subtle)] px-3 text-[11px] font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)]"
                    >
                      {copied ? (
                        <>
                          <Check className="h-3 w-3 text-[var(--ok)]" />
                          <span>Lien copié</span>
                        </>
                      ) : (
                        <>
                          <Copy className="h-3 w-3" />
                          <span>Copier le lien</span>
                        </>
                      )}
                    </button>

                    <button
                      type="button"
                      disabled={busy}
                      onClick={() =>
                        void runAction(() => revokeRemoteSessions())
                      }
                      title="Déconnecter tous les téléphones et régénérer un nouveau QR Code"
                      className="inline-flex h-7 items-center gap-1.5 rounded-full border border-[var(--border)] px-3 text-[11px] font-medium text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
                    >
                      <RefreshCw className="h-3 w-3" />
                      <span>Révoquer</span>
                    </button>
                  </div>
                </div>
              </div>

              {/* Optional 1-Click 4G HTTPS Tunnel (cloudflared) */}
              <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 px-3.5 py-3">
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-1.5 text-xs font-semibold text-[var(--ink)]">
                    <Globe className="h-3.5 w-3.5 text-[var(--accent)]" />
                    <span>Accès 4G / Hors Wi-Fi (Tunnel HTTPS)</span>
                  </div>
                  <p className="mt-0.5 text-[11px] text-[var(--ink-faint)]">
                    {status.cloudflared_available
                      ? "Active aussi le micro Whisper sur téléphone via HTTPS."
                      : "Nécessite cloudflared (winget install Cloudflare.cloudflared)."}
                  </p>
                </div>

                <button
                  type="button"
                  disabled={tunnelBusy || !status.cloudflared_available}
                  onClick={() => void handleToggleTunnel()}
                  className="inline-flex h-8 shrink-0 items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-3.5 text-xs font-medium text-[var(--ink)] transition-colors hover:bg-[var(--bg-hover)] disabled:cursor-not-allowed disabled:opacity-45"
                >
                  {tunnelBusy && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                  <span>
                    {status.tunnel_active
                      ? "Fermer tunnel"
                      : "Activer HTTPS 4G"}
                  </span>
                </button>
              </div>
            </>
          )}

          <div className="flex items-center gap-2 text-[11px] text-[var(--ink-faint)]">
            <ShieldCheck className="h-3.5 w-3.5 shrink-0 text-[var(--ok)]" />
            <span>
              Cookie HttpOnly SameSite=Strict · Zéro clé API transmise au mobile
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}

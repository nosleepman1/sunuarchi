import { useEffect, useState } from "react";
import {
  AlertCircle,
  ArrowUp,
  ChevronRight,
  Folder,
  FolderPlus,
  Loader2,
  X,
} from "lucide-react";

import {
  browsePcDirectories,
  createPcWorkspaceFolder,
} from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type { BrowseDirectoryResult } from "../../../shared/schemas/sunuarchi";

interface WorkspaceFolderModalProps {
  open: boolean;
  mode: "create_project" | "bind_workspace";
  initialPath?: string | null;
  projectName?: string;
  onClose: () => void;
  onConfirm: (payload: { name: string; workspaceDir: string }) => Promise<void>;
}

export function WorkspaceFolderModal({
  open,
  mode,
  initialPath,
  projectName = "",
  onClose,
  onConfirm,
}: WorkspaceFolderModalProps) {
  const [name, setName] = useState(projectName);
  const [listing, setListing] = useState<BrowseDirectoryResult | null>(null);
  const [newFolderName, setNewFolderName] = useState("");
  const [isLoading, setIsLoading] = useState(false);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setName(projectName);
    setNewFolderName("");
    setError(null);
    void loadDirectory(initialPath ?? null);
  }, [open, initialPath, projectName]);

  async function loadDirectory(path: string | null): Promise<void> {
    setIsLoading(true);
    setError(null);
    try {
      const res = await browsePcDirectories(path);
      setListing(res);
    } catch (err) {
      setError(
        extractErrorMessage(err, "Impossible d'explorer ce dossier local.")
      );
    } finally {
      setIsLoading(false);
    }
  }

  async function handleCreateSubfolder(): Promise<void> {
    if (!listing || !newFolderName.trim()) return;
    setIsLoading(true);
    setError(null);
    try {
      const createdPath = await createPcWorkspaceFolder(
        listing.current_path,
        newFolderName.trim()
      );
      setNewFolderName("");
      await loadDirectory(createdPath);
    } catch (err) {
      setError(
        extractErrorMessage(err, "Impossible de créer ce sous-dossier.")
      );
    } finally {
      setIsLoading(false);
    }
  }

  async function handleSubmit(): Promise<void> {
    if (!listing) return;
    if (mode === "create_project" && name.trim().length < 2) {
      setError("Veuillez saisir un nom de projet (minimum 2 caractères).");
      return;
    }
    setIsSubmitting(true);
    setError(null);
    try {
      await onConfirm({
        name: name.trim(),
        workspaceDir: listing.current_path,
      });
      onClose();
    } catch (err) {
      setError(
        extractErrorMessage(err, "Impossible de valider ce dossier de travail.")
      );
    } finally {
      setIsSubmitting(false);
    }
  }

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4 backdrop-blur-xs"
      role="dialog"
      aria-modal="true"
      aria-label="Choisir le dossier de travail du projet"
    >
      <div className="flex max-h-[86vh] w-full max-w-xl flex-col overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-panel)] shadow-2xl">
        <header className="flex items-center justify-between border-b border-[var(--border)] px-5 py-3.5">
          <div className="flex items-center gap-2">
            <Folder className="h-4 w-4 text-[var(--accent)]" />
            <h2 className="text-sm font-semibold text-[var(--ink)]">
              {mode === "create_project"
                ? "Nouveau projet & dossier local PC"
                : "Associer un dossier de travail PC"}
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer"
            className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <div className="flex-1 space-y-4 overflow-y-auto p-5 text-xs">
          {mode === "create_project" && (
            <label className="block space-y-1.5">
              <span className="font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--ink-faint)]">
                Nom du projet
              </span>
              <input
                type="text"
                autoFocus
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ex : SunuImmo Social, Marketplace Dakar…"
                className="w-full rounded-xl border border-[var(--border-strong)] bg-[var(--bg-subtle)] px-3 py-2 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:bg-[var(--bg-elevated)] focus:outline-none"
              />
            </label>
          )}

          {/* Current path + Up button */}
          <div className="space-y-2">
            <div className="flex items-center justify-between gap-2">
              <span className="font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--ink-faint)]">
                Répertoire cible (CLAUDE.md, .agent/, docs/, sql/)
              </span>
              <button
                type="button"
                disabled={!listing?.parent_path || isLoading}
                onClick={() => void loadDirectory(listing?.parent_path ?? null)}
                className="inline-flex items-center gap-1 rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1 text-[11px] font-medium text-[var(--ink-muted)] hover:text-[var(--ink)] disabled:opacity-40"
              >
                <ArrowUp className="h-3 w-3" />
                Parent
              </button>
            </div>

            <div className="truncate rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-2 font-mono text-[11px] text-[var(--ink)]">
              {listing?.current_path ?? "Chargement…"}
            </div>

            {/* Quick roots */}
            {listing && listing.quick_roots.length > 0 && (
              <div className="flex flex-wrap gap-1.5">
                {listing.quick_roots.map((rt) => (
                  <button
                    key={rt.path}
                    type="button"
                    onClick={() => void loadDirectory(rt.path)}
                    className="rounded-full border border-[var(--border)] bg-[var(--bg-elevated)] px-2.5 py-1 text-[11px] font-medium text-[var(--ink-muted)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
                  >
                    {rt.name}
                  </button>
                ))}
              </div>
            )}

            {/* Create new folder */}
            <div className="flex items-center gap-2">
              <input
                type="text"
                value={newFolderName}
                onChange={(e) => setNewFolderName(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") void handleCreateSubfolder();
                }}
                placeholder="Créer un nouveau sous-dossier ici…"
                className="flex-1 rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
              <button
                type="button"
                disabled={!newFolderName.trim() || isLoading}
                onClick={() => void handleCreateSubfolder()}
                className="inline-flex items-center gap-1.5 rounded-xl border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-3 py-1.5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)] disabled:opacity-40"
              >
                <FolderPlus className="h-3.5 w-3.5 text-[var(--accent)]" />
                Créer
              </button>
            </div>

            {/* Directory list */}
            <div className="max-h-52 space-y-1 overflow-y-auto rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/50 p-2">
              {isLoading ? (
                <div className="flex items-center justify-center gap-2 py-8 text-[var(--ink-faint)]">
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  Lecture du répertoire…
                </div>
              ) : listing && listing.entries.length > 0 ? (
                listing.entries.map((entry) => (
                  <button
                    key={entry.path}
                    type="button"
                    onClick={() => void loadDirectory(entry.path)}
                    className="flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-xs text-[var(--ink)] transition-colors hover:bg-[var(--bg-hover)]"
                  >
                    <span className="inline-flex min-w-0 items-center gap-2">
                      <Folder className="h-3.5 w-3.5 shrink-0 text-[var(--accent)]" />
                      <span className="truncate">{entry.name}</span>
                    </span>
                    <ChevronRight className="h-3.5 w-3.5 shrink-0 text-[var(--ink-faint)]" />
                  </button>
                ))
              ) : (
                <div className="py-6 text-center text-[11px] text-[var(--ink-faint)]">
                  Aucun sous-dossier dans ce répertoire.
                </div>
              )}
            </div>
          </div>

          {error && (
            <div className="flex items-start gap-2 rounded-xl border border-[var(--err-border)] bg-[var(--err-soft)] px-3 py-2 text-[11.5px] text-[var(--err)]">
              <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
              <span>{error}</span>
            </div>
          )}
        </div>

        <footer className="flex items-center justify-end gap-2 border-t border-[var(--border)] px-5 py-3">
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg border border-[var(--border)] px-3.5 py-1.5 text-xs font-medium text-[var(--ink-muted)] hover:bg-[var(--bg-hover)]"
          >
            Annuler
          </button>
          <button
            type="button"
            disabled={!listing || isSubmitting}
            onClick={() => void handleSubmit()}
            className="inline-flex items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-4 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
          >
            {isSubmitting && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
            <span>
              {mode === "create_project"
                ? "Créer le projet ici"
                : "Sélectionner ce dossier"}
            </span>
          </button>
        </footer>
      </div>
    </div>
  );
}

import { useState } from "react";
import {
  Check,
  Database,
  KeyRound,
  Pencil,
  Search,
  SquarePen,
  Trash2,
  X,
} from "lucide-react";

import type {
  ProjectRecord,
  ProviderInfo,
} from "../../../shared/schemas/sunuarchi";

interface ProjectSidebarProps {
  providers: ProviderInfo[];
  projects: ProjectRecord[];
  activeProjectId: string | null;
  onSelectProject: (project: ProjectRecord) => void;
  onRenameProject: (projectId: string, newName: string) => Promise<void>;
  onDeleteProject: (projectId: string) => Promise<void>;
  onNewSession: () => void;
  onOpenSettings: () => void;
}

export function ProjectSidebar({
  providers,
  projects,
  activeProjectId,
  onSelectProject,
  onRenameProject,
  onDeleteProject,
  onNewSession,
  onOpenSettings,
}: ProjectSidebarProps) {
  const [query, setQuery] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editValue, setEditValue] = useState("");
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);

  const normalizedQuery = query.trim().toLowerCase();
  const filteredProjects = normalizedQuery
    ? projects.filter(
        (p) =>
          p.name.toLowerCase().includes(normalizedQuery) ||
          p.summary.toLowerCase().includes(normalizedQuery)
      )
    : projects;

  const activeLlms = providers.filter((p) => p.configured).length;

  async function commitRename(projectId: string): Promise<void> {
    const trimmed = editValue.trim();
    setEditingId(null);
    if (!trimmed) return;
    await onRenameProject(projectId, trimmed);
  }

  async function commitDelete(projectId: string): Promise<void> {
    setConfirmDeleteId(null);
    await onDeleteProject(projectId);
  }

  return (
    <aside className="flex w-[248px] shrink-0 flex-col border-r border-[var(--border)] bg-[var(--bg-sidebar)]">
      {/* Top Primary Action + Search */}
      <div className="space-y-2 p-3">
        <button
          type="button"
          onClick={onNewSession}
          className="flex h-9 w-full items-center justify-between rounded-xl border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-3 text-xs font-medium text-[var(--ink)] transition-[transform,background-color,border-color] duration-150 ease-out hover:bg-[var(--bg-hover)] active:scale-[0.98]"
          style={{ boxShadow: "var(--shadow-card)" }}
        >
          <span className="inline-flex items-center gap-2">
            <SquarePen className="h-3.5 w-3.5 text-[var(--accent)]" strokeWidth={1.75} />
            <span>Nouvelle session</span>
          </span>
          <kbd className="rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--ink-faint)]">
            +
          </kbd>
        </button>

        <div className="relative">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-[var(--ink-faint)]" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filtrer les sessions…"
            aria-label="Rechercher une session"
            className="h-8 w-full rounded-xl border border-transparent bg-[var(--bg-subtle)] pr-2.5 pl-8 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] transition-[border-color,background-color] duration-150 focus:border-[var(--border-strong)] focus:bg-[var(--bg-elevated)] focus:outline-none"
          />
        </div>
      </div>

      {/* Sessions List */}
      <div className="flex-1 overflow-y-auto px-2.5 pb-2">
        <div className="flex items-center justify-between px-2 py-1.5">
          <span className="font-mono text-[10px] font-medium uppercase tracking-[0.1em] text-[var(--ink-faint)]">
            Projets locaux
          </span>
          <span className="font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
            {filteredProjects.length}
          </span>
        </div>

        {filteredProjects.length === 0 ? (
          <div className="mx-1 mt-1 rounded-xl border border-dashed border-[var(--border)] px-3 py-5 text-center text-[11.5px] leading-relaxed text-[var(--ink-faint)]">
            {projects.length === 0
              ? "Vos architectures générées s'afficheront ici automatiquement."
              : "Aucune session correspondante."}
          </div>
        ) : (
          <ul className="space-y-1">
            {filteredProjects.map((proj) => {
              const isActive = proj.id === activeProjectId;
              const isEditing = editingId === proj.id;
              const isConfirmingDelete = confirmDeleteId === proj.id;

              return (
                <li
                  key={proj.id}
                  className={`group relative rounded-xl transition-colors duration-150 ${
                    isActive
                      ? "bg-[var(--bg-hover)]"
                      : "hover:bg-[var(--bg-subtle)]"
                  }`}
                >
                  {isActive && (
                    <span
                      aria-hidden="true"
                      className="absolute top-2 bottom-2 left-0 w-[2.5px] rounded-r-full bg-[var(--accent)]"
                    />
                  )}

                  {isEditing ? (
                    <div className="flex items-center gap-1 p-1.5">
                      <input
                        type="text"
                        aria-label={`Nouveau nom pour ${proj.name}`}
                        autoFocus
                        value={editValue}
                        onChange={(e) => setEditValue(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") void commitRename(proj.id);
                          if (e.key === "Escape") setEditingId(null);
                        }}
                        className="min-w-0 flex-1 rounded-lg border border-[var(--accent-border)] bg-[var(--bg-elevated)] px-2 py-1 text-xs text-[var(--ink)] focus:outline-none"
                      />
                      <button
                        type="button"
                        aria-label="Valider le nom"
                        onClick={() => void commitRename(proj.id)}
                        className="rounded-md p-1 text-[var(--ok)] hover:bg-[var(--bg-panel)]"
                      >
                        <Check className="h-3.5 w-3.5" />
                      </button>
                      <button
                        type="button"
                        aria-label="Annuler"
                        onClick={() => setEditingId(null)}
                        className="rounded-md p-1 text-[var(--ink-muted)] hover:bg-[var(--bg-panel)]"
                      >
                        <X className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  ) : isConfirmingDelete ? (
                    <div className="flex items-center justify-between gap-1 px-3 py-2 text-[11px]">
                      <span className="truncate font-medium text-[var(--err)]">
                        Supprimer ?
                      </span>
                      <div className="flex items-center gap-1">
                        <button
                          type="button"
                          onClick={() => void commitDelete(proj.id)}
                          className="rounded-md bg-[var(--err-soft)] px-2 py-0.5 font-semibold text-[var(--err)]"
                        >
                          Oui
                        </button>
                        <button
                          type="button"
                          onClick={() => setConfirmDeleteId(null)}
                          className="rounded-md px-1.5 py-0.5 text-[var(--ink-muted)] hover:text-[var(--ink)]"
                        >
                          Non
                        </button>
                      </div>
                    </div>
                  ) : (
                    <div className="flex items-center gap-1 px-2.5 py-2">
                      <button
                        type="button"
                        aria-current={isActive ? "true" : undefined}
                        onClick={() => onSelectProject(proj)}
                        className="flex min-w-0 flex-1 flex-col text-left"
                      >
                        <span className="truncate text-[12.5px] font-medium text-[var(--ink)]">
                          {proj.name}
                        </span>
                        <span className="mt-0.5 truncate text-[11px] text-[var(--ink-faint)]">
                          {proj.summary}
                        </span>
                      </button>
                      <div className="flex shrink-0 items-center opacity-0 transition-opacity duration-150 group-focus-within:opacity-100 group-hover:opacity-100">
                        <button
                          type="button"
                          title="Renommer"
                          aria-label={`Renommer ${proj.name}`}
                          onClick={() => {
                            setEditingId(proj.id);
                            setEditValue(proj.name);
                            setConfirmDeleteId(null);
                          }}
                          className="rounded-md p-1 text-[var(--ink-faint)] hover:bg-[var(--bg-elevated)] hover:text-[var(--ink)]"
                        >
                          <Pencil className="h-3 w-3" />
                        </button>
                        <button
                          type="button"
                          title="Supprimer"
                          aria-label={`Supprimer ${proj.name}`}
                          onClick={() => {
                            setConfirmDeleteId(proj.id);
                            setEditingId(null);
                          }}
                          className="rounded-md p-1 text-[var(--ink-faint)] hover:bg-[var(--err-soft)] hover:text-[var(--err)]"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </div>
                    </div>
                  )}
                </li>
              );
            })}
          </ul>
        )}
      </div>

      {/* Bottom Engine & Settings Dock */}
      <div className="border-t border-[var(--border)] p-2.5">
        <div className="mb-1.5 flex items-center justify-between rounded-lg bg-[var(--bg-subtle)]/70 px-2.5 py-1.5 text-[11px]">
          <span className="inline-flex items-center gap-1.5 font-medium text-[var(--ink-muted)]">
            <Database className="h-3 w-3 text-[var(--ok)]" />
            <span>SQLite local</span>
          </span>
          <span className="inline-flex items-center gap-1.5 font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                activeLlms > 0 ? "bg-[var(--ok)]" : "bg-[var(--warn)]"
              }`}
            />
            {activeLlms} LLM{activeLlms > 1 ? "s" : ""}
          </span>
        </div>

        <button
          type="button"
          onClick={onOpenSettings}
          className="flex h-8 w-full items-center gap-2 rounded-xl px-2.5 text-xs font-medium text-[var(--ink-muted)] transition-colors duration-150 hover:bg-[var(--bg-hover)] hover:text-[var(--ink)] active:scale-[0.98]"
        >
          <KeyRound className="h-3.5 w-3.5" />
          <span>Paramètres · Clés &amp; OAuth</span>
        </button>
      </div>
    </aside>
  );
}

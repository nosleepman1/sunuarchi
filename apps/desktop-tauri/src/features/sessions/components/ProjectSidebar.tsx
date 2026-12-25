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
    <aside className="flex w-[232px] shrink-0 flex-col border-r border-[var(--border)] bg-[var(--bg-sidebar)]">
      <div className="space-y-1.5 p-2.5">
        <button
          type="button"
          onClick={onNewSession}
          className="flex h-8 w-full items-center gap-2 rounded-lg px-2.5 text-xs font-medium text-[var(--ink)] transition-colors hover:bg-[var(--bg-hover)] active:scale-[0.98]"
        >
          <SquarePen className="h-3.5 w-3.5 text-[var(--ink-muted)]" />
          <span>Nouvelle session</span>
        </button>

        <div className="relative">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-[var(--ink-faint)]" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Rechercher…"
            aria-label="Rechercher une session"
            className="h-7 w-full rounded-lg border border-transparent bg-[var(--bg-subtle)] pr-2.5 pl-8 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:border-[var(--border-strong)] focus:outline-none"
          />
        </div>
      </div>

      <div className="flex-1 overflow-y-auto px-2 pb-2">
        <div className="flex items-center justify-between px-2 py-1.5">
          <span className="text-[11px] font-medium text-[var(--ink-faint)]">
            Sessions
          </span>
          <span className="font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
            {filteredProjects.length}
          </span>
        </div>

        {filteredProjects.length === 0 ? (
          <p className="px-2 py-3 text-xs text-[var(--ink-faint)]">
            {projects.length === 0
              ? "Aucune session enregistrée."
              : "Aucun résultat."}
          </p>
        ) : (
          <ul className="space-y-0.5">
            {filteredProjects.map((proj) => {
              const isActive = proj.id === activeProjectId;
              const isEditing = editingId === proj.id;
              const isConfirmingDelete = confirmDeleteId === proj.id;

              return (
                <li
                  key={proj.id}
                  className={`group rounded-lg transition-colors ${
                    isActive
                      ? "bg-[var(--bg-hover)]"
                      : "hover:bg-[var(--bg-subtle)]"
                  }`}
                >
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
                        className="min-w-0 flex-1 rounded border border-[var(--border-strong)] bg-[var(--bg-panel)] px-2 py-1 text-xs text-[var(--ink)] focus:outline-none"
                      />
                      <button
                        type="button"
                        aria-label="Valider le nom"
                        onClick={() => void commitRename(proj.id)}
                        className="rounded p-1 text-[var(--ok)] hover:bg-[var(--bg-panel)]"
                      >
                        <Check className="h-3.5 w-3.5" />
                      </button>
                      <button
                        type="button"
                        aria-label="Annuler"
                        onClick={() => setEditingId(null)}
                        className="rounded p-1 text-[var(--ink-muted)] hover:bg-[var(--bg-panel)]"
                      >
                        <X className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  ) : isConfirmingDelete ? (
                    <div className="flex items-center justify-between gap-1 px-2.5 py-2 text-[11px]">
                      <span className="truncate text-[var(--err)]">
                        Supprimer ?
                      </span>
                      <div className="flex items-center gap-1">
                        <button
                          type="button"
                          onClick={() => void commitDelete(proj.id)}
                          className="rounded bg-[var(--err-soft)] px-2 py-0.5 font-semibold text-[var(--err)]"
                        >
                          Oui
                        </button>
                        <button
                          type="button"
                          onClick={() => setConfirmDeleteId(null)}
                          className="rounded px-1.5 py-0.5 text-[var(--ink-muted)] hover:text-[var(--ink)]"
                        >
                          Non
                        </button>
                      </div>
                    </div>
                  ) : (
                    <div className="flex items-center gap-1 px-2 py-1.5">
                      <button
                        type="button"
                        aria-current={isActive ? "true" : undefined}
                        onClick={() => onSelectProject(proj)}
                        className="flex min-w-0 flex-1 flex-col text-left"
                      >
                        <span className="truncate text-xs font-medium text-[var(--ink)]">
                          {proj.name}
                        </span>
                        <span className="mt-0.5 truncate text-[11px] text-[var(--ink-faint)]">
                          {proj.summary}
                        </span>
                      </button>
                      <div className="flex shrink-0 items-center opacity-0 transition-opacity group-hover:opacity-100 group-focus-within:opacity-100">
                        <button
                          type="button"
                          title="Renommer"
                          aria-label={`Renommer ${proj.name}`}
                          onClick={() => {
                            setEditingId(proj.id);
                            setEditValue(proj.name);
                            setConfirmDeleteId(null);
                          }}
                          className="rounded p-1 text-[var(--ink-faint)] hover:bg-[var(--bg-panel)] hover:text-[var(--ink)]"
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
                          className="rounded p-1 text-[var(--ink-faint)] hover:bg-[var(--err-soft)] hover:text-[var(--err)]"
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

      <div className="border-t border-[var(--border)] p-2">
        <div className="flex items-center justify-between px-2 py-1 text-[11px] text-[var(--ink-faint)]">
          <span className="inline-flex items-center gap-1.5">
            <Database className="h-3 w-3 text-[var(--ok)]" />
            <span>SQLite</span>
          </span>
          <span className="font-mono text-[10px] tabular-nums">
            {activeLlms} LLM actif{activeLlms > 1 ? "s" : ""}
          </span>
        </div>

        <button
          type="button"
          onClick={onOpenSettings}
          className="mt-0.5 flex h-8 w-full items-center gap-2 rounded-lg px-2.5 text-xs font-medium text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
        >
          <KeyRound className="h-3.5 w-3.5" />
          <span>Paramètres · Clés API</span>
        </button>
      </div>
    </aside>
  );
}

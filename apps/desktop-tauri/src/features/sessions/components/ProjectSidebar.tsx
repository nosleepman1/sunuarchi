import { useState } from "react";
import {
  Check,
  ChevronDown,
  ChevronRight,
  Database,
  Folder,
  FolderOpen,
  FolderPlus,
  MessageSquare,
  Pencil,
  Search,
  Settings2,
  SquarePen,
  Trash2,
  X,
} from "lucide-react";

import type {
  ProjectRecord,
  ProviderInfo,
  SessionRecord,
} from "../../../shared/schemas/sunuarchi";

interface ProjectSidebarProps {
  width: number;
  providers: ProviderInfo[];
  projects: ProjectRecord[];
  activeProjectId: string | null;
  conversationsByProject: Record<string, SessionRecord[]>;
  onSelectProject: (project: ProjectRecord) => void;
  onCreateProjectWorkspace: () => void;
  onBindProjectWorkspace: (project: ProjectRecord) => void;
  onOpenWorkspaceFolder: (path: string) => void;
  onRenameProject: (projectId: string, newName: string) => Promise<void>;
  onDeleteProject: (projectId: string) => Promise<void>;
  onNewSession: () => void;
  onOpenSettings: () => void;
}

export function ProjectSidebar({
  width,
  providers,
  projects,
  activeProjectId,
  conversationsByProject,
  onSelectProject,
  onCreateProjectWorkspace,
  onBindProjectWorkspace,
  onOpenWorkspaceFolder,
  onRenameProject,
  onDeleteProject,
  onNewSession,
  onOpenSettings,
}: ProjectSidebarProps) {
  const [query, setQuery] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editValue, setEditValue] = useState("");
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [expandedProjects, setExpandedProjects] = useState<
    Record<string, boolean>
  >({});

  const normalizedQuery = query.trim().toLowerCase();
  const filteredProjects = normalizedQuery
    ? projects.filter(
        (p) =>
          p.name.toLowerCase().includes(normalizedQuery) ||
          p.summary.toLowerCase().includes(normalizedQuery) ||
          (p.workspace_dir ?? "").toLowerCase().includes(normalizedQuery)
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

  function folderBasename(path: string): string {
    const parts = path.replace(/\\/g, "/").split("/").filter(Boolean);
    return parts[parts.length - 1] ?? path;
  }

  return (
    <aside
      style={{ width }}
      className="flex shrink-0 flex-col border-r border-[var(--border)] bg-[var(--bg-sidebar)]"
    >
      {/* Top Primary Actions: New Conversation + New PC Project */}
      <div className="space-y-2 p-3">
        <div className="grid grid-cols-2 gap-1.5">
          <button
            type="button"
            onClick={onNewSession}
            className="flex h-8 items-center justify-center gap-1.5 rounded-xl border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-2 text-[11.5px] font-medium text-[var(--ink)] transition-[transform,background-color,border-color] duration-150 ease-out hover:bg-[var(--bg-hover)] active:scale-[0.98]"
            style={{ boxShadow: "var(--shadow-card)" }}
          >
            <SquarePen
              className="h-3.5 w-3.5 shrink-0 text-[var(--accent)]"
              strokeWidth={1.75}
            />
            <span className="truncate">Nouveau chat</span>
          </button>

          <button
            type="button"
            onClick={onCreateProjectWorkspace}
            title="Créer un projet lié à un dossier local sur votre ordinateur"
            className="flex h-8 items-center justify-center gap-1.5 rounded-xl border border-[var(--accent-border)] bg-[var(--accent-soft)] px-2 text-[11.5px] font-medium text-[var(--accent)] transition-[transform,background-color] duration-150 ease-out hover:opacity-90 active:scale-[0.98]"
          >
            <FolderPlus className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} />
            <span className="truncate">Projet PC</span>
          </button>
        </div>

        <div className="relative">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-[var(--ink-faint)]" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filtrer projets & dossiers…"
            aria-label="Rechercher un projet ou une session"
            className="h-8 w-full rounded-xl border border-transparent bg-[var(--bg-subtle)] pr-2.5 pl-8 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] transition-[border-color,background-color] duration-150 focus:border-[var(--border-strong)] focus:bg-[var(--bg-elevated)] focus:outline-none"
          />
        </div>
      </div>

      {/* Projects & Nested Conversations Tree */}
      <div className="flex-1 overflow-y-auto px-2.5 pb-2">
        <div className="flex items-center justify-between px-2 py-1.5">
          <span className="font-mono text-[10px] font-medium uppercase tracking-[0.1em] text-[var(--ink-faint)]">
            Projets &amp; conversations
          </span>
          <span className="font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
            {filteredProjects.length}
          </span>
        </div>

        {filteredProjects.length === 0 ? (
          <div className="mx-1 mt-1 rounded-xl border border-dashed border-[var(--border)] px-3 py-5 text-center text-[11.5px] leading-relaxed text-[var(--ink-faint)]">
            {projects.length === 0
              ? "Créez un Projet PC ou lancez une conversation pour démarrer."
              : "Aucun projet correspondant."}
          </div>
        ) : (
          <ul className="space-y-1">
            {filteredProjects.map((proj) => {
              const isActive = proj.id === activeProjectId;
              const isEditing = editingId === proj.id;
              const isConfirmingDelete = confirmDeleteId === proj.id;
              const conversations = conversationsByProject[proj.id] ?? [];
              const isExpanded =
                expandedProjects[proj.id] ??
                (isActive && conversations.length > 0);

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
                    <div className="px-2 py-1.5">
                      <div className="flex items-center gap-1">
                        <button
                          type="button"
                          aria-label="Déplier les conversations"
                          onClick={() =>
                            setExpandedProjects((prev) => ({
                              ...prev,
                              [proj.id]: !isExpanded,
                            }))
                          }
                          className="flex h-5 w-4 shrink-0 items-center justify-center rounded text-[var(--ink-faint)] hover:text-[var(--ink)]"
                        >
                          {isExpanded ? (
                            <ChevronDown className="h-3 w-3" />
                          ) : (
                            <ChevronRight className="h-3 w-3" />
                          )}
                        </button>
                        <button
                          type="button"
                          aria-current={isActive ? "true" : undefined}
                          onClick={() => onSelectProject(proj)}
                          className="flex min-w-0 flex-1 flex-col text-left"
                        >
                          <span className="truncate text-[12.5px] font-medium text-[var(--ink)]">
                            {proj.name}
                          </span>
                          <span className="mt-0.5 truncate text-[10.5px] text-[var(--ink-faint)]">
                            {proj.summary || "Prêt pour la 1ère analyse"}
                          </span>
                        </button>
                        <div className="flex shrink-0 items-center opacity-0 transition-opacity duration-150 group-focus-within:opacity-100 group-hover:opacity-100">
                          <button
                            type="button"
                            title={
                              proj.workspace_dir
                                ? `Dossier lié : ${proj.workspace_dir}`
                                : "Lier un dossier PC"
                            }
                            aria-label={`Dossier PC de ${proj.name}`}
                            onClick={() => onBindProjectWorkspace(proj)}
                            className="rounded-md p-1 text-[var(--ink-faint)] hover:bg-[var(--bg-elevated)] hover:text-[var(--accent)]"
                          >
                            <Folder className="h-3 w-3" />
                          </button>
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

                      {proj.workspace_dir && (
                        <button
                          type="button"
                          onClick={() =>
                            onOpenWorkspaceFolder(proj.workspace_dir!)
                          }
                          title={`Ouvrir ${proj.workspace_dir}`}
                          className="mt-1 ml-5 inline-flex max-w-[calc(100%-20px)] items-center gap-1 rounded-md border border-[var(--border)] bg-[var(--bg-panel)]/70 px-1.5 py-0.5 font-mono text-[10px] text-[var(--ink-muted)] hover:border-[var(--accent-border)] hover:text-[var(--accent)]"
                        >
                          <FolderOpen className="h-2.5 w-2.5 shrink-0 text-[var(--accent)]" />
                          <span className="truncate">
                            {folderBasename(proj.workspace_dir)}
                          </span>
                        </button>
                      )}

                      {isExpanded && conversations.length > 0 && (
                        <ul className="mt-1.5 ml-4 space-y-0.5 border-l border-[var(--border)] pl-2.5">
                          {conversations.slice(0, 6).map((conv, idx) => (
                            <li key={conv.id}>
                              <button
                                type="button"
                                onClick={() => onSelectProject(proj)}
                                className="flex w-full items-center justify-between gap-1.5 rounded-md px-1.5 py-1 text-left text-[11px] text-[var(--ink-muted)] hover:bg-[var(--bg-elevated)] hover:text-[var(--ink)]"
                              >
                                <span className="inline-flex min-w-0 items-center gap-1.5">
                                  <MessageSquare className="h-2.5 w-2.5 shrink-0 text-[var(--ink-faint)]" />
                                  <span className="truncate">
                                    Itération #{conversations.length - idx}
                                  </span>
                                </span>
                                <span className="shrink-0 font-mono text-[9.5px] text-[var(--ink-faint)]">
                                  {conv.provider}
                                </span>
                              </button>
                            </li>
                          ))}
                        </ul>
                      )}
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
          <Settings2 className="h-3.5 w-3.5" />
          <span>Paramètres · Thème &amp; Clés</span>
        </button>
      </div>
    </aside>
  );
}

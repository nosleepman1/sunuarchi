import { useState } from "react";
import {
  Database,
  FolderKanban,
  KeyRound,
  Plus,
  Search,
  Wifi,
  WifiOff,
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
  onNewSession: () => void;
  onOpenSettings: () => void;
}

export function ProjectSidebar({
  providers,
  projects,
  activeProjectId,
  onSelectProject,
  onNewSession,
  onOpenSettings,
}: ProjectSidebarProps) {
  const [query, setQuery] = useState("");

  const normalizedQuery = query.trim().toLowerCase();
  const filteredProjects = normalizedQuery
    ? projects.filter(
        (p) =>
          p.name.toLowerCase().includes(normalizedQuery) ||
          p.summary.toLowerCase().includes(normalizedQuery) ||
          p.domain.toLowerCase().includes(normalizedQuery)
      )
    : projects;

  return (
    <aside className="flex w-64 shrink-0 flex-col border-r border-[var(--border)] bg-[var(--bg-panel)]">
      {/* Top Action: New Session */}
      <div className="space-y-2 border-b border-[var(--border)] p-3">
        <button
          type="button"
          onClick={onNewSession}
          className="flex w-full items-center justify-center gap-1.5 rounded-lg bg-[var(--accent)] px-3 py-2 text-xs font-semibold text-white transition-transform hover:bg-[var(--accent-hover)] active:scale-[0.97]"
        >
          <Plus className="h-3.5 w-3.5" />
          Nouvelle analyse
        </button>

        <div className="relative">
          <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-[var(--ink-faint)]" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filtrer les sessions…"
            aria-label="Filtrer les sessions locales"
            className="w-full rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] py-1.5 pr-2.5 pl-8 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:border-[var(--accent-border)] focus:bg-[var(--bg-panel)] focus:outline-none"
          />
        </div>
      </div>

      {/* Saved SQLite Sessions */}
      <div className="flex-1 overflow-y-auto px-2.5 py-2.5">
        <div className="mb-2 flex items-center justify-between px-1.5">
          <span className="flex items-center gap-1.5 text-[10px] font-semibold tracking-wider text-[var(--ink-faint)] uppercase">
            <FolderKanban className="h-3 w-3" /> Sessions locales
          </span>
          <span className="font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
            {filteredProjects.length}
          </span>
        </div>

        {filteredProjects.length === 0 ? (
          <p className="rounded-lg border border-dashed border-[var(--border)] px-3 py-4 text-xs text-[var(--ink-faint)]">
            {projects.length === 0
              ? "Aucune session enregistrée. Lancez votre première analyse GL."
              : "Aucune session ne correspond à ce filtre."}
          </p>
        ) : (
          <ul className="space-y-1">
            {filteredProjects.map((proj) => {
              const isActive = proj.id === activeProjectId;
              return (
                <li key={proj.id}>
                  <button
                    type="button"
                    onClick={() => onSelectProject(proj)}
                    className={`relative w-full rounded-lg border px-2.5 py-2 text-left transition-colors ${
                      isActive
                        ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
                        : "border-transparent hover:border-[var(--border)] hover:bg-[var(--bg-subtle)]"
                    }`}
                  >
                    {isActive && (
                      <span className="absolute top-2 bottom-2 left-0 w-0.5 rounded-r bg-[var(--accent)]" />
                    )}
                    <div className="truncate text-xs font-semibold text-[var(--ink)]">
                      {proj.name}
                    </div>
                    <div className="mt-0.5 line-clamp-2 text-[11px] text-[var(--ink-muted)]">
                      {proj.summary}
                    </div>
                    <div className="mt-1.5 flex items-center justify-between gap-2 text-[10px] tabular-nums">
                      <span className="font-mono font-medium text-[var(--accent)]">
                        {proj.budget_min_fcfa.toLocaleString("fr-FR")}–
                        {proj.budget_max_fcfa.toLocaleString("fr-FR")} F
                      </span>
                    </div>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>

      {/* Bottom Compact Telemetry + Settings Footer */}
      <div className="space-y-2 border-t border-[var(--border)] bg-[var(--bg-subtle)]/50 p-3">
        <div className="flex items-center justify-between text-[10px] text-[var(--ink-faint)]">
          <span className="inline-flex items-center gap-1 font-medium">
            <Database className="h-3 w-3 text-[var(--ok)]" /> SQLite embarqué
          </span>
          <span className="font-mono tabular-nums">
            {providers.filter((p) => p.configured).length}/{providers.length}{" "}
            LLM
          </span>
        </div>

        <div className="flex flex-wrap gap-1">
          {providers.map((p) => (
            <span
              key={p.kind}
              className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 font-mono text-[10px] ${
                p.configured
                  ? "border border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink)]"
                  : "text-[var(--ink-faint)] opacity-55"
              }`}
            >
              {p.offline ? (
                <WifiOff className="h-2.5 w-2.5" />
              ) : (
                <Wifi
                  className={`h-2.5 w-2.5 ${p.configured ? "text-[var(--ok)]" : ""}`}
                />
              )}
              {p.kind}
            </span>
          ))}
        </div>

        <button
          type="button"
          onClick={onOpenSettings}
          className="flex w-full items-center justify-center gap-1.5 rounded-md border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 py-1.5 text-xs font-medium text-[var(--ink)] transition-colors hover:border-[var(--accent-border)] hover:bg-[var(--accent-soft)] active:scale-[0.98]"
        >
          <KeyRound className="h-3.5 w-3.5 text-[var(--accent)]" />
          Paramètres · Clés API
        </button>
      </div>
    </aside>
  );
}

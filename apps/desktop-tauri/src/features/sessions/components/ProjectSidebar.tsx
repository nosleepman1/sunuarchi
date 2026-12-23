import { useState } from "react";
import { Database, KeyRound, Search, SquarePen } from "lucide-react";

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
          p.summary.toLowerCase().includes(normalizedQuery)
      )
    : projects;

  const activeLlms = providers.filter((p) => p.configured).length;

  return (
    <aside className="flex w-[232px] shrink-0 flex-col border-r border-[var(--border)] bg-[var(--bg-sidebar)]">
      {/* Top Action Row (quiet monochrome, zero loud blue CTA) */}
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

      {/* Flat Monochrome Sessions List */}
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
              return (
                <li key={proj.id}>
                  <button
                    type="button"
                    onClick={() => onSelectProject(proj)}
                    className={`flex w-full flex-col rounded-lg px-2.5 py-2 text-left transition-colors ${
                      isActive
                        ? "bg-[var(--bg-hover)] text-[var(--ink)]"
                        : "text-[var(--ink-muted)] hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
                    }`}
                  >
                    <span className="truncate text-xs font-medium text-[var(--ink)]">
                      {proj.name}
                    </span>
                    <span className="mt-0.5 truncate text-[11px] text-[var(--ink-faint)]">
                      {proj.summary}
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>

      {/* Minimal Bottom Footer */}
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

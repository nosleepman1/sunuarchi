import {
  Cpu,
  Database,
  FolderKanban,
  KeyRound,
  Wifi,
  WifiOff,
} from "lucide-react";

import type {
  ProjectRecord,
  ProviderInfo,
  ProviderKind,
} from "../../../shared/schemas/sunuarchi";

interface ProjectSidebarProps {
  providers: ProviderInfo[];
  selectedProvider: ProviderKind | null;
  onSelectProvider: (kind: ProviderKind | null) => void;
  projects: ProjectRecord[];
  activeProjectId: string | null;
  onSelectProject: (project: ProjectRecord) => void;
  onOpenSettings: () => void;
}

export function ProjectSidebar({
  providers,
  selectedProvider,
  onSelectProvider,
  projects,
  activeProjectId,
  onSelectProject,
  onOpenSettings,
}: ProjectSidebarProps) {
  const configuredCount = providers.filter((p) => p.configured).length;

  return (
    <aside className="flex w-68 shrink-0 flex-col border-r border-[#E4E0D6] bg-white">
      <div className="border-b border-[#E4E0D6] px-4 py-4">
        <div className="flex items-center justify-between">
          <span className="text-xs font-semibold tracking-[0.14em] text-[#A46F14] uppercase">
            L&apos;Aube d&apos;Or · ISI KM
          </span>
          <span className="inline-flex items-center gap-1 rounded border border-[#E4E0D6] px-1.5 py-0.5 text-[10px] font-medium text-[#4B5563] tabular-nums">
            <Database className="h-3 w-3" /> SQLite
          </span>
        </div>
        <h1 className="mt-1 text-lg font-bold tracking-tight text-[#111827]">
          SunuArchi
        </h1>
        <p className="text-xs text-[#4B5563]">
          Atelier Multi-Agents · Génie Logiciel
        </p>
      </div>

      <div className="border-b border-[#E4E0D6] px-4 py-3">
        <div className="mb-2 flex items-center justify-between">
          <span className="flex items-center gap-1.5 text-[11px] font-semibold tracking-wider text-[#4B5563] uppercase">
            <Cpu className="h-3.5 w-3.5" /> Routeur Multi-LLMs
          </span>
          <span className="text-[11px] text-[#6B7280] tabular-nums">
            {configuredCount} actif(s)
          </span>
        </div>

        <select
          aria-label="Choisir le fournisseur LLM"
          value={selectedProvider ?? "auto"}
          onChange={(e) => {
            const val = e.target.value;
            onSelectProvider(val === "auto" ? null : (val as ProviderKind));
          }}
          className="w-full rounded-md border border-[#D8D3C8] bg-[#F7F5F0] px-2.5 py-1.5 text-xs font-medium text-[#111827] focus:border-[#A46F14] focus:outline-none"
        >
          <option value="auto">Auto (Fallback Groq → Cloud → Ollama)</option>
          {providers.map((provider) => (
            <option key={provider.kind} value={provider.kind}>
              {provider.label}
              {provider.offline
                ? " · Hors-ligne"
                : provider.configured
                  ? " · Prêt"
                  : " · Clé .env requise"}
            </option>
          ))}
        </select>

        <div className="mt-2 flex flex-wrap gap-1.5">
          {providers.map((p) => (
            <span
              key={p.kind}
              className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] font-medium ${
                p.configured
                  ? "border border-[#111827]/15 bg-[#F7F5F0] text-[#111827]"
                  : "border border-transparent bg-transparent text-[#9CA3AF]"
              }`}
            >
              {p.offline ? (
                <WifiOff className="h-2.5 w-2.5" />
              ) : (
                <Wifi className="h-2.5 w-2.5" />
              )}
              {p.kind}
            </span>
          ))}
        </div>
      </div>

      <div className="flex-1 overflow-y-auto px-3 py-3">
        <div className="mb-2 flex items-center justify-between px-1">
          <span className="flex items-center gap-1.5 text-[11px] font-semibold tracking-wider text-[#4B5563] uppercase">
            <FolderKanban className="h-3.5 w-3.5" /> Sessions locales
          </span>
          <span className="text-[11px] text-[#6B7280] tabular-nums">
            {projects.length}
          </span>
        </div>

        {projects.length === 0 ? (
          <p className="rounded-md border border-dashed border-[#D8D3C8] px-3 py-4 text-xs text-[#6B7280]">
            Aucun projet enregistré. Lancez votre première analyse pour
            sauvegarder l&apos;architecture dans SQLite.
          </p>
        ) : (
          <ul className="space-y-1">
            {projects.map((proj) => {
              const isActive = proj.id === activeProjectId;
              return (
                <li key={proj.id}>
                  <button
                    type="button"
                    onClick={() => onSelectProject(proj)}
                    className={`w-full rounded-md border px-2.5 py-2 text-left transition-colors ${
                      isActive
                        ? "border-[#111827] bg-[#F7F5F0]"
                        : "border-transparent hover:border-[#E4E0D6] hover:bg-[#FAF9F6]"
                    }`}
                  >
                    <div className="truncate text-xs font-semibold text-[#111827]">
                      {proj.name}
                    </div>
                    <div className="mt-0.5 line-clamp-2 text-[11px] text-[#6B7280]">
                      {proj.summary}
                    </div>
                    <div className="mt-1 text-[10px] font-medium text-[#A46F14] tabular-nums">
                      {proj.budget_min_fcfa.toLocaleString("fr-FR")} –{" "}
                      {proj.budget_max_fcfa.toLocaleString("fr-FR")} FCFA
                    </div>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>

      <div className="border-t border-[#E4E0D6] p-3">
        <button
          type="button"
          onClick={onOpenSettings}
          className="flex w-full items-center justify-center gap-1.5 rounded-md border border-[#D8D3C8] bg-[#FAF9F6] px-3 py-2 text-xs font-semibold text-[#111827] transition-colors hover:border-[#111827] hover:bg-white active:scale-[0.98]"
        >
          <KeyRound className="h-3.5 w-3.5 text-[#A46F14]" />
          Paramètres · Clés API
        </button>
      </div>
    </aside>
  );
}

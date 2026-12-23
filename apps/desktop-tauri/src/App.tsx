import { useEffect, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Cpu,
  Database,
  GitBranch,
  KeyRound,
  Layers,
  ListTodo,
  Moon,
  PanelLeft,
  Share2,
  Sparkles,
  Sun,
} from "lucide-react";

import {
  fetchConnectorsStatus,
  fetchProjectArtifacts,
  fetchProjects,
  fetchProviders,
  loadProjectBundle,
  runAgentAnalysis,
} from "./shared/api/bridge";
import { extractErrorMessage } from "./shared/utils/errors";
import type {
  AnalysisBundle,
  ArtifactRecord,
  ConnectorStatus,
  ProjectRecord,
  ProviderInfo,
  ProviderKind,
} from "./shared/schemas/sunuarchi";
import { ProjectSidebar } from "./features/sessions/components/ProjectSidebar";
import {
  PromptComposer,
  SCENARIO_PRESETS,
} from "./features/workspace/components/PromptComposer";
import { AgentTracePanel } from "./features/workspace/components/AgentTracePanel";
import { DiagramsView } from "./features/diagrams/components/DiagramsView";
import { SprintsEstimateView } from "./features/sprints/components/SprintsEstimateView";
import { SyncPanel } from "./features/sync/components/SyncPanel";
import { SettingsModal } from "./features/settings/components/SettingsModal";

type WorkbenchTab = "diagrams" | "sprints" | "sync";
type ThemeMode = "dark" | "light";

const THEME_STORAGE_KEY = "sunuarchi_theme_mode";

function getInitialTheme(): ThemeMode {
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // Fallback dark Antigravity par défaut
  }
  return "dark";
}

export function App() {
  const [theme, setTheme] = useState<ThemeMode>(getInitialTheme);
  const [sidebarOpen, setSidebarOpen] = useState(true);

  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [connectorsStatus, setConnectorsStatus] = useState<ConnectorStatus[]>(
    []
  );
  const [selectedProvider, setSelectedProvider] = useState<ProviderKind | null>(
    null
  );
  const [projects, setProjects] = useState<ProjectRecord[]>([]);
  const [activeProjectId, setActiveProjectId] = useState<string | null>(null);
  const [archivedArtifacts, setArchivedArtifacts] = useState<ArtifactRecord[]>(
    []
  );

  const [need, setNeed] = useState("");
  const [lastSubmittedNeed, setLastSubmittedNeed] = useState<string | null>(
    null
  );
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [bundle, setBundle] = useState<AnalysisBundle | null>(null);
  const [activeTab, setActiveTab] = useState<WorkbenchTab>("diagrams");
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // Ignore storage quota errors
    }
  }, [theme]);

  useEffect(() => {
    void refreshMeta();
  }, []);

  async function refreshMeta(): Promise<void> {
    try {
      const [provList, projList, connList] = await Promise.all([
        fetchProviders(),
        fetchProjects(),
        fetchConnectorsStatus(),
      ]);
      setProviders(provList);
      setProjects(projList);
      setConnectorsStatus(connList);
    } catch {
      // Fallback silencieux si lancé hors Tauri et serveur Axum arrêté
    }
  }

  function handleNewSession(): void {
    setBundle(null);
    setActiveProjectId(null);
    setArchivedArtifacts([]);
    setLastSubmittedNeed(null);
    setError(null);
    setNeed("");
    setActiveTab("diagrams");
  }

  async function handleRunAnalysis(overrideNeed?: string): Promise<void> {
    const promptToRun = (overrideNeed ?? need).trim();
    if (promptToRun.length < 8 || isLoading) return;

    setIsLoading(true);
    setError(null);
    setArchivedArtifacts([]);
    setLastSubmittedNeed(promptToRun);
    try {
      const result = await runAgentAnalysis(promptToRun, selectedProvider);
      setBundle(result);
      setActiveProjectId(result.project_id);
      setActiveTab("diagrams");
      await refreshMeta();
    } catch (err) {
      setError(
        extractErrorMessage(err, "Erreur inattendue lors de l'analyse")
      );
    } finally {
      setIsLoading(false);
    }
  }

  async function handleSelectProject(project: ProjectRecord): Promise<void> {
    setActiveProjectId(project.id);
    setLastSubmittedNeed(project.summary);
    setError(null);
    try {
      const reloaded = await loadProjectBundle(project.id);
      setBundle(reloaded);
      setArchivedArtifacts([]);
      setActiveTab("diagrams");
    } catch (err) {
      try {
        const items = await fetchProjectArtifacts(project.id);
        setArchivedArtifacts(items);
        if (items.length === 0) {
          setError(
            extractErrorMessage(err, "Impossible de recharger cette session.")
          );
        }
      } catch {
        setArchivedArtifacts([]);
        setError(
          extractErrorMessage(err, "Impossible de recharger cette session.")
        );
      }
    }
  }

  const configuredProvidersCount = providers.filter((p) => p.configured).length;
  const activeConnectorsCount = connectorsStatus.filter(
    (c) => c.configured
  ).length;

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-[var(--bg-app)] text-[var(--ink)]">
      {/* Top Antigravity IDE Command Bar */}
      <header className="flex h-11 shrink-0 items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-panel)] px-3">
        <div className="flex min-w-0 items-center gap-2">
          <button
            type="button"
            onClick={() => setSidebarOpen((v) => !v)}
            aria-label="Afficher ou masquer les sessions"
            title="Sessions locales"
            className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
          >
            <PanelLeft className="h-4 w-4" />
          </button>

          <div className="flex items-center gap-2">
            <span className="flex h-6 w-6 items-center justify-center rounded-md bg-[var(--accent)] text-white">
              <Sparkles className="h-3.5 w-3.5" />
            </span>
            <span className="text-[13px] font-bold tracking-tight text-[var(--ink)]">
              SunuArchi
            </span>
          </div>

          <span className="text-[var(--border-strong)]">/</span>

          <span className="truncate text-xs font-medium text-[var(--ink-muted)]">
            {bundle ? bundle.model.name : "Nouvelle session GL"}
          </span>

          <span className="hidden rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--ink-faint)] md:inline-block">
            L&apos;Aube d&apos;Or · ISI KM
          </span>
        </div>

        <div className="flex items-center gap-2">
          {/* Live Agent Status Pill */}
          <div className="hidden items-center gap-1.5 rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1 text-[11px] font-medium text-[var(--ink-muted)] lg:flex">
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                isLoading
                  ? "animate-pulse bg-[var(--accent)]"
                  : "bg-[var(--ok)]"
              }`}
            />
            {isLoading ? "4 Agents en cours…" : "4 Agents prêts"}
          </div>

          {/* Inline Model Selector Pill */}
          <div className="flex items-center gap-1.5 rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2 py-1">
            <Cpu className="h-3.5 w-3.5 text-[var(--accent)]" />
            <select
              aria-label="Choisir le fournisseur LLM"
              value={selectedProvider ?? "auto"}
              onChange={(e) => {
                const val = e.target.value;
                setSelectedProvider(
                  val === "auto" ? null : (val as ProviderKind)
                );
              }}
              className="bg-transparent text-xs font-medium text-[var(--ink)] focus:outline-none"
            >
              <option value="auto" className="bg-[var(--bg-panel)]">
                Auto ({configuredProvidersCount} actif
                {configuredProvidersCount > 1 ? "s" : ""})
              </option>
              {providers.map((provider) => (
                <option
                  key={provider.kind}
                  value={provider.kind}
                  className="bg-[var(--bg-panel)]"
                >
                  {provider.label}
                  {provider.offline
                    ? " · Offline"
                    : provider.configured
                      ? " · Prêt"
                      : " · Clé requise"}
                </option>
              ))}
            </select>
          </div>

          {/* Theme Switcher */}
          <button
            type="button"
            onClick={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}
            aria-label={
              theme === "dark" ? "Passer en mode clair" : "Passer en mode sombre"
            }
            title={theme === "dark" ? "Mode clair" : "Mode sombre"}
            className="flex h-7 w-7 items-center justify-center rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] text-[var(--ink-muted)] transition-colors hover:border-[var(--border-strong)] hover:text-[var(--ink)]"
          >
            {theme === "dark" ? (
              <Sun className="h-3.5 w-3.5" />
            ) : (
              <Moon className="h-3.5 w-3.5" />
            )}
          </button>

          {/* Settings Trigger */}
          <button
            type="button"
            onClick={() => setIsSettingsOpen(true)}
            className="inline-flex h-7 items-center gap-1.5 rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 text-xs font-medium text-[var(--ink)] transition-colors hover:border-[var(--accent-border)] hover:bg-[var(--accent-soft)] active:scale-[0.97]"
          >
            <KeyRound className="h-3.5 w-3.5 text-[var(--accent)]" />
            <span className="hidden sm:inline">Clés API</span>
          </button>
        </div>
      </header>

      {/* Main 3-Pane Antigravity Workbench */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        {sidebarOpen && (
          <ProjectSidebar
            providers={providers}
            projects={projects}
            activeProjectId={activeProjectId}
            onSelectProject={(p) => void handleSelectProject(p)}
            onNewSession={handleNewSession}
            onOpenSettings={() => setIsSettingsOpen(true)}
          />
        )}

        {/* Center Pane: Agent Stream + Floating Docked Composer */}
        <section className="flex w-full shrink-0 flex-col border-r border-[var(--border)] bg-[var(--bg-app)] lg:w-[420px] xl:w-[465px]">
          <div className="flex-1 overflow-y-auto px-4 py-4">
            {!bundle && !isLoading && !error && !lastSubmittedNeed ? (
              <div className="flex h-full flex-col justify-center py-6">
                <div className="mb-3 inline-flex h-10 w-10 items-center justify-center rounded-xl border border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]">
                  <Sparkles className="h-5 w-5" />
                </div>
                <h1 className="text-xl font-bold tracking-tight text-[var(--ink)]">
                  Que voulez-vous architecturer ?
                </h1>
                <p className="mt-1.5 text-xs leading-relaxed text-[var(--ink-muted)]">
                  Décrivez un besoin client par texte, dictée vocale ou note
                  audio. L&apos;équipe de 4 agents Rust conçoit le MCD Merise,
                  les vues UML, valide le SQLite en sandbox et chiffre le projet
                  en FCFA.
                </p>

                <div className="mt-5 space-y-2">
                  <div className="text-[10px] font-semibold tracking-wider text-[var(--ink-faint)] uppercase">
                    Scénarios de démonstration rapides
                  </div>
                  {SCENARIO_PRESETS.map((preset) => (
                    <button
                      key={preset.label}
                      type="button"
                      onClick={() => {
                        setNeed(preset.prompt);
                      }}
                      className="group flex w-full flex-col rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] px-3 py-2.5 text-left transition-colors hover:border-[var(--accent-border)] hover:bg-[var(--accent-soft)]"
                    >
                      <span className="text-xs font-semibold text-[var(--ink)] group-hover:text-[var(--accent)]">
                        {preset.label}
                      </span>
                      <span className="mt-0.5 line-clamp-2 text-[11px] text-[var(--ink-muted)]">
                        {preset.prompt}
                      </span>
                    </button>
                  ))}
                </div>
              </div>
            ) : (
              <div className="space-y-4">
                {lastSubmittedNeed && (
                  <div className="rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] px-3.5 py-2.5">
                    <div className="mb-1 flex items-center justify-between text-[10px] font-semibold tracking-wider text-[var(--ink-faint)] uppercase">
                      <span>Brief soumis</span>
                      {bundle && (
                        <span className="font-mono text-[var(--accent)]">
                          {bundle.provider_used}
                        </span>
                      )}
                    </div>
                    <p className="text-xs leading-relaxed text-[var(--ink)]">
                      {lastSubmittedNeed}
                    </p>
                  </div>
                )}

                {error && (
                  <div className="flex items-start gap-2.5 rounded-lg border border-[var(--err-border)] bg-[var(--err-soft)] p-3 text-xs text-[var(--err)]">
                    <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
                    <div className="min-w-0">
                      <div className="font-semibold">Analyse interrompue</div>
                      <p className="mt-0.5 break-words opacity-95">{error}</p>
                    </div>
                  </div>
                )}

                <AgentTracePanel
                  logs={bundle?.step_logs ?? []}
                  providerUsed={bundle?.provider_used ?? null}
                  clarifications={bundle?.model.clarification_questions ?? []}
                  isLoading={isLoading}
                />
              </div>
            )}
          </div>

          {/* Docked Floating Composer */}
          <div className="shrink-0 border-t border-[var(--border)] bg-[var(--bg-app)] p-3">
            <PromptComposer
              need={need}
              onChangeNeed={setNeed}
              onSubmit={() => void handleRunAnalysis()}
              isLoading={isLoading}
            />
          </div>
        </section>

        {/* Right Pane: Artifact Studio & Inspector */}
        <main className="hidden min-w-0 flex-1 flex-col overflow-hidden bg-[var(--bg-panel)] lg:flex">
          <header className="flex h-11 shrink-0 items-center justify-between gap-3 border-b border-[var(--border)] px-4">
            <div className="flex min-w-0 items-center gap-2">
              <h2 className="truncate text-xs font-bold text-[var(--ink)]">
                {bundle ? bundle.model.name : "Studio d'artefacts & livrables"}
              </h2>
              {bundle && (
                <div className="hidden items-center gap-1.5 xl:flex">
                  <span className="rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--ink-muted)] tabular-nums">
                    {bundle.model.entities.length} entités
                  </span>
                  <span
                    className={`inline-flex items-center gap-1 rounded border px-1.5 py-0.5 font-mono text-[10px] ${
                      bundle.sql_report.valid
                        ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                        : "border-[var(--err-border)] bg-[var(--err-soft)] text-[var(--err)]"
                    }`}
                  >
                    <CheckCircle2 className="h-3 w-3" />
                    {bundle.sql_report.valid ? "SQLite OK" : "SQL à revoir"}
                  </span>
                </div>
              )}
            </div>

            {bundle && (
              <nav
                className="flex items-center gap-1 rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] p-0.5"
                aria-label="Vues projet"
              >
                <TabButton
                  active={activeTab === "diagrams"}
                  onClick={() => setActiveTab("diagrams")}
                  icon={<Layers className="h-3.5 w-3.5" />}
                  label="Diagrammes & SQL"
                />
                <TabButton
                  active={activeTab === "sprints"}
                  onClick={() => setActiveTab("sprints")}
                  icon={<ListTodo className="h-3.5 w-3.5" />}
                  label="Sprints & FCFA"
                />
                <TabButton
                  active={activeTab === "sync"}
                  onClick={() => setActiveTab("sync")}
                  icon={<Share2 className="h-3.5 w-3.5" />}
                  label={`Connecteurs (${activeConnectorsCount}/5)`}
                />
              </nav>
            )}
          </header>

          <div className="flex-1 overflow-y-auto p-4">
            {bundle ? (
              <>
                {activeTab === "diagrams" && <DiagramsView bundle={bundle} />}
                {activeTab === "sprints" && (
                  <SprintsEstimateView bundle={bundle} />
                )}
                {activeTab === "sync" && (
                  <SyncPanel
                    bundle={bundle}
                    connectorsStatus={connectorsStatus}
                  />
                )}
              </>
            ) : archivedArtifacts.length > 0 ? (
              <div className="space-y-3">
                <div className="text-xs font-semibold text-[var(--ink)]">
                  Artefacts archivés ({archivedArtifacts.length})
                </div>
                {archivedArtifacts
                  .filter((a) => a.kind === "merise_mcd_svg")
                  .slice(0, 1)
                  .map((svg) => (
                    <div
                      key={svg.id}
                      className="overflow-auto rounded-lg border border-[var(--border)] bg-white p-3"
                      dangerouslySetInnerHTML={{ __html: svg.content }}
                    />
                  ))}
                {archivedArtifacts
                  .filter((a) => a.kind === "sql_ddl")
                  .slice(0, 1)
                  .map((sql) => (
                    <pre
                      key={sql.id}
                      className="overflow-auto rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] p-3 text-xs text-[var(--ink)]"
                    >
                      {sql.content}
                    </pre>
                  ))}
              </div>
            ) : (
              <div className="flex h-full flex-col items-center justify-center px-6 text-center">
                <div className="flex h-12 w-12 items-center justify-center rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)] text-[var(--ink-faint)]">
                  <GitBranch className="h-6 w-6" />
                </div>
                <h3 className="mt-4 text-sm font-bold text-[var(--ink)]">
                  Espace d&apos;inspection des artefacts
                </h3>
                <p className="mt-1.5 max-w-md text-xs leading-relaxed text-[var(--ink-muted)]">
                  Lancez une analyse ou sélectionnez une session locale pour
                  inspecter les diagrammes Merise SVG, UML Mermaid, le schéma
                  SQLite validé, le chiffrage FCFA et la synchronisation
                  externe.
                </p>

                <div className="mt-6 grid w-full max-w-lg grid-cols-2 gap-px overflow-hidden rounded-lg border border-[var(--border)] bg-[var(--border)] text-left">
                  {[
                    {
                      icon: Layers,
                      title: "Merise & UML",
                      desc: "MCD SVG · Classes · MLD · Séquence · PlantUML · StarUML",
                    },
                    {
                      icon: Database,
                      title: "Sandbox SQLite",
                      desc: "PRAGMA foreign_keys = ON + auto-correction SQL",
                    },
                    {
                      icon: ListTodo,
                      title: "Sprints & FCFA",
                      desc: "Découpage Agile P0/P1/P2 + barème marché Dakar",
                    },
                    {
                      icon: Share2,
                      title: "5 Connecteurs",
                      desc: "Trello · ClickUp · GitHub · Slack · Gmail (HITL)",
                    },
                  ].map((item) => (
                    <div
                      key={item.title}
                      className="bg-[var(--bg-panel)] p-3.5"
                    >
                      <item.icon className="h-4 w-4 text-[var(--accent)]" />
                      <div className="mt-2 text-xs font-semibold text-[var(--ink)]">
                        {item.title}
                      </div>
                      <div className="mt-0.5 text-[11px] text-[var(--ink-muted)]">
                        {item.desc}
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </div>
        </main>
      </div>

      <SettingsModal
        open={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
        onSaved={() => void refreshMeta()}
      />
    </div>
  );
}

interface TabButtonProps {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  label: string;
}

function TabButton({ active, onClick, icon, label }: TabButtonProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`inline-flex items-center gap-1.5 rounded-md px-2.5 py-1 text-xs font-medium transition-colors ${
        active
          ? "bg-[var(--bg-panel)] text-[var(--ink)] shadow-xs"
          : "text-[var(--ink-muted)] hover:text-[var(--ink)]"
      }`}
    >
      {icon}
      {label}
    </button>
  );
}

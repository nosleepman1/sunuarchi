import { useEffect, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Code2,
  Cpu,
  Database,
  FileText,
  FolderOpen,
  KeyRound,
  Layers,
  ListTodo,
  Maximize2,
  Minimize2,
  Moon,
  PanelLeft,
  PanelRightClose,
  PanelRightOpen,
  Share2,
  Smartphone,
  Sun,
  X,
} from "lucide-react";

import {
  createProjectContainer,
  deleteProject,
  discoverRequirements,
  fetchConnectorsStatus,
  fetchProjectArtifacts,
  fetchProjects,
  fetchProviders,
  getRemoteStatus,
  listProjectConversations,
  loadProjectBundle,
  openPathInExplorer,
  refineProject,
  renameProject,
  runAgentAnalysis,
  setProjectWorkspace,
  subscribeStreamEvents,
} from "./shared/api/bridge";
import { extractErrorMessage } from "./shared/utils/errors";
import type {
  AgentStepLog,
  AnalysisBundle,
  ArtifactRecord,
  ConnectorStatus,
  DiscoveryAnswer,
  DiscoveryRound,
  ProjectRecord,
  ProviderInfo,
  ProviderKind,
  RemoteStatus,
  SessionRecord,
  TeamMember,
} from "./shared/schemas/sunuarchi";
import { ProjectSidebar } from "./features/sessions/components/ProjectSidebar";
import { WorkspaceFolderModal } from "./features/sessions/components/WorkspaceFolderModal";
import {
  PromptComposer,
  SCENARIO_PRESETS,
} from "./features/workspace/components/PromptComposer";
import { AgentTracePanel } from "./features/workspace/components/AgentTracePanel";
import { DiscoveryPanel } from "./features/discovery/components/DiscoveryPanel";
import {
  DiagramsView,
  type DiagramTab,
} from "./features/diagrams/components/DiagramsView";
import { SprintsEstimateView } from "./features/sprints/components/SprintsEstimateView";
import { TechArchitectureView } from "./features/architecture/components/TechArchitectureView";
import { ReadyToCodeView } from "./features/ready-to-code/components/ReadyToCodeView";
import { SyncPanel } from "./features/sync/components/SyncPanel";
import { PdfPreviewPane } from "./features/quote/components/PdfPreviewPane";
import { SettingsModal } from "./features/settings/components/SettingsModal";
import { OnboardingModal } from "./features/onboarding/components/OnboardingModal";
import { RemoteModal } from "./features/remote/components/RemoteModal";

type WorkbenchTab =
  | "diagrams"
  | "architecture"
  | "sprints"
  | "pdf"
  | "ready_to_code"
  | "sync";
type ThemeMode = "dark" | "light";

const THEME_STORAGE_KEY = "sunuarchi_theme_mode";
const ONBOARDING_DISMISSED_KEY = "sunuarchi_onboarding_dismissed";
const LEFT_WIDTH_KEY = "sunuarchi_left_width";
const RIGHT_WIDTH_KEY = "sunuarchi_right_width";

function readStoredNumber(key: string, fallback: number, min: number, max: number): number {
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return fallback;
    const n = Number(raw);
    if (Number.isFinite(n)) return Math.min(max, Math.max(min, n));
  } catch {
    // Ignore storage issues
  }
  return fallback;
}

function getInitialTheme(): ThemeMode {
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // Par défaut : Antigravity charcoal dark
  }
  return "dark";
}

export function App() {
  const [theme, setTheme] = useState<ThemeMode>(getInitialTheme);
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [leftWidth, setLeftWidth] = useState<number>(() =>
    readStoredNumber(LEFT_WIDTH_KEY, 256, 200, 400)
  );
  const [rightWidth, setRightWidth] = useState<number>(() =>
    readStoredNumber(RIGHT_WIDTH_KEY, 540, 380, 920)
  );
  const [artifactPaneOpen, setArtifactPaneOpen] = useState(false);
  const [artifactMaximized, setArtifactMaximized] = useState(false);
  const [conversationsByProject, setConversationsByProject] = useState<
    Record<string, SessionRecord[]>
  >({});
  const [workspaceModal, setWorkspaceModal] = useState<{
    open: boolean;
    mode: "create_project" | "bind_workspace";
    targetProject: ProjectRecord | null;
  }>({ open: false, mode: "create_project", targetProject: null });
  const [customPdfPreview, setCustomPdfPreview] = useState<{
    html: string;
    title: string;
  } | null>(null);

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
  const [requestedDiagramTab, setRequestedDiagramTab] =
    useState<DiagramTab>("mcd_svg");
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const [isOnboardingOpen, setIsOnboardingOpen] = useState(false);
  const [isRemoteOpen, setIsRemoteOpen] = useState(false);
  const [remoteStatus, setRemoteStatus] = useState<RemoteStatus | null>(null);
  const [liveSteps, setLiveSteps] = useState<AgentStepLog[]>([]);
  const [liveCurrentStage, setLiveCurrentStage] = useState<string | null>(null);
  const [refineMode, setRefineMode] = useState(true);
  const [onboardingChecked, setOnboardingChecked] = useState(false);
  const [interactiveDiscovery, setInteractiveDiscovery] = useState(true);
  const [pendingNeed, setPendingNeed] = useState<string | null>(null);
  const [discoveryRound, setDiscoveryRound] = useState<DiscoveryRound | null>(
    null
  );
  const [discoveryRoundNum, setDiscoveryRoundNum] = useState(0);
  const [accumulatedAnswers, setAccumulatedAnswers] = useState<
    DiscoveryAnswer[]
  >([]);
  const [draftTeamMembers, setDraftTeamMembers] = useState<TeamMember[]>([]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // Ignore storage errors
    }
  }, [theme]);

  useEffect(() => {
    void refreshMeta();
    void getRemoteStatus()
      .then(setRemoteStatus)
      .catch(() => {});

    const unsubscribe = subscribeStreamEvents((ev) => {
      if (ev.type === "run_started") {
        setIsLoading(true);
        setError(null);
        setLiveSteps([]);
        setLiveCurrentStage("Initialisation des agents…");
        setLastSubmittedNeed(
          ev.source === "remote" ? `[Téléphone] ${ev.prompt}` : ev.prompt
        );
      } else if (ev.type === "stage_started") {
        setLiveCurrentStage(ev.label);
      } else if (ev.type === "stage_completed") {
        setLiveSteps((prev) => [...prev, ev.step]);
      } else if (ev.type === "run_completed") {
        setIsLoading(false);
        setLiveCurrentStage(null);
        setLiveSteps(ev.bundle.step_logs);
        setBundle(ev.bundle);
        setActiveProjectId(ev.bundle.project_id);
        setRefineMode(true);
        setActiveTab("diagrams");
        setRequestedDiagramTab("mcd_svg");
        setArtifactPaneOpen(true);
        void refreshMeta();
      } else if (ev.type === "run_failed") {
        setIsLoading(false);
        setLiveCurrentStage(null);
        setError(ev.message);
      }
    });
    return unsubscribe;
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

      if (!onboardingChecked) {
        setOnboardingChecked(true);
        const cloudConfigured = provList.filter(
          (p) => p.kind !== "ollama" && p.configured
        ).length;
        let dismissed = false;
        try {
          dismissed =
            window.localStorage.getItem(ONBOARDING_DISMISSED_KEY) === "1";
        } catch {
          dismissed = false;
        }
        if (cloudConfigured === 0 && !dismissed && provList.length > 0) {
          setIsOnboardingOpen(true);
        }
      }
    } catch {
      // Fallback silencieux hors Tauri
    }
  }

  function handleDismissOnboarding(): void {
    setIsOnboardingOpen(false);
    try {
      window.localStorage.setItem(ONBOARDING_DISMISSED_KEY, "1");
    } catch {
      // Ignore storage errors
    }
  }

  function handleNewSession(): void {
    setBundle(null);
    setActiveProjectId(null);
    setArchivedArtifacts([]);
    setLastSubmittedNeed(null);
    setError(null);
    setNeed("");
    setPendingNeed(null);
    setDiscoveryRound(null);
    setDiscoveryRoundNum(0);
    setAccumulatedAnswers([]);
    setActiveTab("diagrams");
    setArtifactPaneOpen(false);
    setArtifactMaximized(false);
    setRefineMode(true);
  }

  async function handleRenameProject(
    projectId: string,
    newName: string
  ): Promise<void> {
    try {
      const updated = await renameProject(projectId, newName);
      setProjects((prev) =>
        prev.map((p) => (p.id === projectId ? updated : p))
      );
      if (bundle && bundle.project_id === projectId) {
        setBundle({
          ...bundle,
          model: { ...bundle.model, name: updated.name },
        });
      }
    } catch (err) {
      setError(
        extractErrorMessage(err, "Impossible de renommer cette session.")
      );
    }
  }

  async function handleDeleteProject(projectId: string): Promise<void> {
    try {
      await deleteProject(projectId);
      setProjects((prev) => prev.filter((p) => p.id !== projectId));
      if (activeProjectId === projectId) {
        handleNewSession();
      }
    } catch (err) {
      setError(
        extractErrorMessage(err, "Impossible de supprimer cette session.")
      );
    }
  }

  function openArtifact(tab: WorkbenchTab, diagramTab?: DiagramTab): void {
    setActiveTab(tab);
    if (diagramTab) {
      setRequestedDiagramTab(diagramTab);
    }
    setArtifactPaneOpen(true);
  }

  function composePromptWithAnswers(
    baseNeed: string,
    answers: DiscoveryAnswer[]
  ): string {
    const lines = answers
      .map((a) => {
        const parts = [...a.selected_options];
        if (a.custom_answer.trim()) {
          parts.push(a.custom_answer.trim());
        }
        return parts.length > 0 ? `- ${a.question} => ${parts.join(" ; ")}` : "";
      })
      .filter(Boolean);
    if (lines.length === 0) return baseNeed;
    return `${baseNeed}\n\nARBITRAGES VALIDÉS PAR L'UTILISATEUR :\n${lines.join("\n")}`;
  }

  async function executeFullBuild(
    finalPrompt: string,
    roster: TeamMember[]
  ): Promise<void> {
    setIsLoading(true);
    setError(null);
    setDiscoveryRound(null);
    setPendingNeed(null);
    setArchivedArtifacts([]);
    try {
      const result = await runAgentAnalysis(
        finalPrompt,
        selectedProvider,
        roster
      );
      setBundle(result);
      setActiveProjectId(result.project_id);
      setRefineMode(true);
      setActiveTab("diagrams");
      setRequestedDiagramTab("mcd_svg");
      setArtifactPaneOpen(true);
      await refreshMeta();
    } catch (err) {
      setNeed(finalPrompt);
      setError(
        extractErrorMessage(err, "Erreur inattendue lors de l'analyse")
      );
    } finally {
      setIsLoading(false);
    }
  }

  async function handleContinueDiscovery(
    roundAnswers: DiscoveryAnswer[]
  ): Promise<void> {
    if (!pendingNeed || isLoading) return;
    const merged = [...accumulatedAnswers, ...roundAnswers];
    setAccumulatedAnswers(merged);
    setIsLoading(true);
    setError(null);
    try {
      const nextRound = await discoverRequirements(
        pendingNeed,
        merged,
        selectedProvider
      );
      setDiscoveryRound(nextRound);
      setDiscoveryRoundNum((n) => n + 1);
    } catch (err) {
      setError(
        extractErrorMessage(err, "Impossible d'approfondir le cadrage Q&R.")
      );
    } finally {
      setIsLoading(false);
    }
  }

  async function handleConfirmDiscoveryAndBuild(
    roundAnswers: DiscoveryAnswer[]
  ): Promise<void> {
    if (!pendingNeed || isLoading) return;
    const allAnswers = [...accumulatedAnswers, ...roundAnswers];
    const enriched = composePromptWithAnswers(pendingNeed, allAnswers);
    setAccumulatedAnswers([]);
    await executeFullBuild(enriched, draftTeamMembers);
  }

  async function handleSkipDiscoveryAndBuild(): Promise<void> {
    if (!pendingNeed || isLoading) return;
    const enriched = composePromptWithAnswers(pendingNeed, accumulatedAnswers);
    setAccumulatedAnswers([]);
    await executeFullBuild(enriched, draftTeamMembers);
  }

  async function handleRunAnalysis(overrideNeed?: string): Promise<void> {
    const promptToRun = (overrideNeed ?? need).trim();
    const isRefining = Boolean(bundle && refineMode && !overrideNeed);
    const minChars = isRefining ? 4 : 8;
    if (promptToRun.length < minChars || isLoading) return;

    // Mode Cadrage Q&R interactif (style Claude Code) sur tout nouveau projet
    if (!isRefining && interactiveDiscovery) {
      setIsLoading(true);
      setError(null);
      setBundle(null);
      setArchivedArtifacts([]);
      setArtifactPaneOpen(false);
      setLastSubmittedNeed(promptToRun);
      setPendingNeed(promptToRun);
      setAccumulatedAnswers([]);
      setNeed("");
      try {
        const round = await discoverRequirements(
          promptToRun,
          [],
          selectedProvider
        );
        if (round.questions.length === 0) {
          await executeFullBuild(promptToRun, draftTeamMembers);
        } else {
          setDiscoveryRound(round);
          setDiscoveryRoundNum(1);
        }
      } catch (err) {
        setNeed(promptToRun);
        setPendingNeed(null);
        setError(
          extractErrorMessage(err, "Erreur lors du cadrage interactif Q&R")
        );
      } finally {
        setIsLoading(false);
      }
      return;
    }

    setIsLoading(true);
    setError(null);
    setDiscoveryRound(null);
    setPendingNeed(null);
    setArchivedArtifacts([]);
    setLastSubmittedNeed(promptToRun);
    setNeed("");
    try {
      const result =
        isRefining && bundle
          ? await refineProject(
              bundle.project_id,
              promptToRun,
              selectedProvider
            )
          : await runAgentAnalysis(
              promptToRun,
              selectedProvider,
              draftTeamMembers
            );
      setBundle(result);
      setActiveProjectId(result.project_id);
      setRefineMode(true);
      setActiveTab("diagrams");
      setRequestedDiagramTab("mcd_svg");
      setArtifactPaneOpen(true);
      await refreshMeta();
    } catch (err) {
      setNeed(promptToRun);
      setError(
        extractErrorMessage(err, "Erreur inattendue lors de l'analyse")
      );
    } finally {
      setIsLoading(false);
    }
  }

  function startHorizontalResize(
    side: "left" | "right",
    e: React.MouseEvent<HTMLDivElement>
  ): void {
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = side === "left" ? leftWidth : rightWidth;
    document.body.style.cursor = "col-resize";
    document.body.style.userSelect = "none";

    function onMove(ev: MouseEvent): void {
      const delta = ev.clientX - startX;
      if (side === "left") {
        const next = Math.min(400, Math.max(200, startWidth + delta));
        setLeftWidth(next);
        try {
          window.localStorage.setItem(LEFT_WIDTH_KEY, String(next));
        } catch {}
      } else {
        const next = Math.min(920, Math.max(380, startWidth - delta));
        setRightWidth(next);
        try {
          window.localStorage.setItem(RIGHT_WIDTH_KEY, String(next));
        } catch {}
      }
    }

    function onUp(): void {
      document.body.style.cursor = "";
      document.body.style.userSelect = "";
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    }

    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  }

  async function refreshProjectConversations(projectId: string): Promise<void> {
    try {
      const convs = await listProjectConversations(projectId);
      setConversationsByProject((prev) => ({ ...prev, [projectId]: convs }));
    } catch {
      // Ignore outside Tauri/API
    }
  }

  function handleOpenPdfPreview(html: string, title: string): void {
    setCustomPdfPreview({ html, title });
    setActiveTab("pdf");
    setArtifactPaneOpen(true);
  }

  async function handleConfirmWorkspaceModal(payload: {
    name: string;
    workspaceDir: string;
  }): Promise<void> {
    if (workspaceModal.mode === "create_project") {
      const created = await createProjectContainer(
        payload.name,
        payload.workspaceDir
      );
      setProjects((prev) => [created, ...prev]);
      setActiveProjectId(created.id);
      setBundle(null);
      setLastSubmittedNeed(null);
      setError(null);
      setRefineMode(false);
    } else if (workspaceModal.targetProject) {
      const updated = await setProjectWorkspace(
        workspaceModal.targetProject.id,
        payload.workspaceDir
      );
      setProjects((prev) =>
        prev.map((p) => (p.id === updated.id ? updated : p))
      );
    }
  }

  async function handleSelectProject(project: ProjectRecord): Promise<void> {
    setActiveProjectId(project.id);
    setLastSubmittedNeed(project.summary || null);
    setError(null);
    setCustomPdfPreview(null);
    void refreshProjectConversations(project.id);
    try {
      const reloaded = await loadProjectBundle(project.id);
      setBundle(reloaded);
      setRefineMode(true);
      setArchivedArtifacts([]);
      setActiveTab("diagrams");
      setRequestedDiagramTab("mcd_svg");
      setArtifactPaneOpen(true);
    } catch (err) {
      setBundle(null);
      setRefineMode(false);
      try {
        const items = await fetchProjectArtifacts(project.id);
        setArchivedArtifacts(items);
        if (items.length > 0) {
          setArtifactPaneOpen(true);
        } else if (!project.workspace_dir) {
          setError(
            extractErrorMessage(err, "Impossible de recharger cette session.")
          );
        }
      } catch {
        setArchivedArtifacts([]);
      }
    }
  }

  const activeProject =
    projects.find((p) => p.id === activeProjectId) ?? null;
  const activeWorkspaceDir = activeProject?.workspace_dir ?? null;
  const showRightPane = artifactPaneOpen;
  const isFreshWelcome =
    !bundle && !discoveryRound && !isLoading && !error && !lastSubmittedNeed;
  const activeConnectorsCount = connectorsStatus.filter(
    (c) => c.configured
  ).length;
  const configuredProvidersCount = providers.filter((p) => p.configured).length;

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-[var(--bg-app)] text-[var(--ink)]">
      {/* Left Resizable Navigation Rail (Projects → Conversations + PC Workspace) */}
      {sidebarOpen && (
        <>
          <ProjectSidebar
            width={leftWidth}
            providers={providers}
            projects={projects}
            activeProjectId={activeProjectId}
            conversationsByProject={conversationsByProject}
            onSelectProject={(p) => void handleSelectProject(p)}
            onCreateProjectWorkspace={() =>
              setWorkspaceModal({
                open: true,
                mode: "create_project",
                targetProject: null,
              })
            }
            onBindProjectWorkspace={(proj) =>
              setWorkspaceModal({
                open: true,
                mode: "bind_workspace",
                targetProject: proj,
              })
            }
            onOpenWorkspaceFolder={(dir) => void openPathInExplorer(dir)}
            onRenameProject={handleRenameProject}
            onDeleteProject={handleDeleteProject}
            onNewSession={handleNewSession}
            onOpenSettings={() => setIsSettingsOpen(true)}
          />
          <div
            role="separator"
            aria-orientation="vertical"
            aria-label="Redimensionner la barre latérale gauche"
            onMouseDown={(e) => startHorizontalResize("left", e)}
            className="w-1 shrink-0 cursor-col-resize bg-transparent transition-colors hover:bg-[var(--accent)]/40"
          />
        </>
      )}

      {/* Main Content Area */}
      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        {/* Calm 44px Antigravity / Linear Window Top Bar */}
        <header className="flex h-11 shrink-0 items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-app)] px-3.5">
          <div className="flex min-w-0 items-center gap-2">
            <button
              type="button"
              onClick={() => setSidebarOpen((v) => !v)}
              aria-label="Afficher ou masquer la barre latérale"
              title="Sessions"
              className="flex h-7 w-7 items-center justify-center rounded-lg text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
            >
              <PanelLeft className="h-4 w-4" />
            </button>

            <div className="flex min-w-0 items-center gap-2 text-[13px]">
              <SunuArchiMark size={16} />
              <span className="font-display font-semibold tracking-[-0.02em] text-[var(--ink)]">
                SunuArchi
              </span>
              {(bundle || activeProject) && (
                <>
                  <span className="text-[var(--ink-faint)]">/</span>
                  <span className="truncate font-medium text-[var(--ink-muted)]">
                    {bundle?.model.name ?? activeProject?.name}
                  </span>
                </>
              )}
              {activeWorkspaceDir && (
                <button
                  type="button"
                  onClick={() => void openPathInExplorer(activeWorkspaceDir)}
                  title={`Ouvrir le dossier PC : ${activeWorkspaceDir}`}
                  className="hidden items-center gap-1 rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] px-2 py-0.5 font-mono text-[10px] text-[var(--ink-muted)] transition-colors hover:border-[var(--accent-border)] hover:text-[var(--accent)] lg:inline-flex"
                >
                  <FolderOpen className="h-3 w-3 text-[var(--accent)]" />
                  <span className="max-w-[160px] truncate">
                    {activeWorkspaceDir}
                  </span>
                </button>
              )}
            </div>
          </div>

          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => {
                if (!artifactPaneOpen && !bundle) {
                  setActiveTab("sync");
                }
                setArtifactPaneOpen((v) => !v);
              }}
              title={
                artifactPaneOpen
                  ? "Masquer le panneau droit (Connecteurs, PDF & Artefacts)"
                  : "Ouvrir le panneau droit (Connecteurs, PDF & Artefacts)"
              }
              className={`inline-flex h-7 items-center gap-1.5 rounded-full border px-2.5 text-xs font-medium transition-colors ${
                artifactPaneOpen
                  ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                  : "border-[var(--border-strong)] bg-[var(--bg-subtle)] text-[var(--ink)] hover:bg-[var(--bg-hover)]"
              }`}
            >
              {artifactPaneOpen ? (
                <PanelRightClose className="h-3.5 w-3.5" />
              ) : (
                <PanelRightOpen className="h-3.5 w-3.5" />
              )}
              <span>{bundle ? "Studio & PDF" : "Connecteurs"}</span>
            </button>

            <button
              type="button"
              onClick={() => setIsRemoteOpen(true)}
              aria-label="Mode Remote téléphone"
              title="Piloter ce PC depuis votre téléphone (QR Code)"
              className={`inline-flex h-7 items-center gap-1.5 rounded-full border px-2.5 text-xs font-medium transition-colors ${
                remoteStatus?.running
                  ? "border-[var(--ok-border)] bg-[var(--ok-soft)] text-[var(--ok)]"
                  : "border-[var(--border)] bg-[var(--bg-subtle)]/70 text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
              }`}
            >
              <Smartphone className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">Remote</span>
            </button>

            <button
              type="button"
              onClick={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}
              aria-label={
                theme === "dark"
                  ? "Passer en mode clair"
                  : "Passer en mode sombre"
              }
              title={theme === "dark" ? "Mode clair" : "Mode sombre"}
              className="flex h-7 w-7 items-center justify-center rounded-full border border-[var(--border)] bg-[var(--bg-subtle)]/70 text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
            >
              {theme === "dark" ? (
                <Sun className="h-3.5 w-3.5" />
              ) : (
                <Moon className="h-3.5 w-3.5" />
              )}
            </button>

            <button
              type="button"
              onClick={() => setIsSettingsOpen(true)}
              aria-label="Paramètres et clés API"
              title="Paramètres & Clés API"
              className="inline-flex h-7 items-center gap-1.5 rounded-full border border-[var(--border)] bg-[var(--bg-subtle)]/70 px-2.5 text-xs font-medium text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
            >
              <span
                className={`h-1.5 w-1.5 rounded-full ${
                  configuredProvidersCount > 0
                    ? "bg-[var(--ok)]"
                    : "bg-[var(--warn)]"
                }`}
              />
              <KeyRound className="h-3.5 w-3.5" />
            </button>
          </div>
        </header>

        {/* Dynamic Resizable Center Canvas + Right Inspector Pane */}
        <div className="flex min-h-0 flex-1 overflow-hidden">
          {/* Center Agent Conversation Canvas (always fluid flex-1) */}
          {!artifactMaximized && (
            <section className="flex min-w-[300px] flex-1 flex-col bg-[var(--bg-app)]">
              {isFreshWelcome ? (
                /* Flagship Antigravity Centered Start Canvas */
                <div className="relative flex flex-1 flex-col items-center justify-center overflow-y-auto px-6 py-10">
                  <div
                    aria-hidden="true"
                    className="welcome-dot-field pointer-events-none absolute inset-0"
                  />
                  <div className="relative w-full max-w-[680px]">
                    <div className="mb-7 flex flex-col items-center text-center">
                      <div
                        className="mb-4 flex h-11 w-11 items-center justify-center rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-elevated)]"
                        style={{ boxShadow: "var(--shadow-card)" }}
                      >
                        <SunuArchiMark size={22} />
                      </div>
                      <h1 className="font-display text-[28px] font-semibold tracking-[-0.035em] text-[var(--ink)] sm:text-[32px]">
                        Que souhaitez-vous architecturer ?
                      </h1>
                      <p className="mt-2 max-w-md text-[13.5px] leading-relaxed text-[var(--ink-muted)]">
                        Merise MCD · UML · SQLite validé · Architecture &amp;
                        Stack · Ready-to-Code — propulsé par 5 agents Rust.
                      </p>
                    </div>

                    <PromptComposer
                      need={need}
                      onChangeNeed={setNeed}
                      onSubmit={() => void handleRunAnalysis()}
                      isLoading={isLoading}
                      providers={providers}
                      selectedProvider={selectedProvider}
                      onSelectProvider={setSelectedProvider}
                      interactiveDiscovery={interactiveDiscovery}
                      onToggleInteractiveDiscovery={() =>
                        setInteractiveDiscovery((v) => !v)
                      }
                    />

                    {/* Refined 3-Column Scenario Starter Cards */}
                    <div className="mt-5 grid grid-cols-1 gap-2.5 sm:grid-cols-3">
                      {SCENARIO_PRESETS.map((preset) => (
                        <button
                          key={preset.label}
                          type="button"
                          onClick={() => setNeed(preset.prompt)}
                          className="group rounded-2xl border border-[var(--border)] bg-[var(--bg-elevated)]/85 p-3.5 text-left transition-[transform,border-color,background-color] duration-150 ease-out hover:border-[var(--border-strong)] hover:bg-[var(--bg-subtle)] active:scale-[0.98]"
                        >
                          <span className="font-mono text-[10px] font-medium uppercase tracking-[0.08em] text-[var(--accent)]">
                            {preset.tag}
                          </span>
                          <div className="mt-1 truncate text-xs font-semibold text-[var(--ink)]">
                            {preset.label}
                          </div>
                          <p className="mt-0.5 line-clamp-2 text-[11px] leading-snug text-[var(--ink-faint)]">
                            {preset.summary}
                          </p>
                        </button>
                      ))}
                    </div>
                  </div>
                </div>
              ) : (
                /* Active Agent Conversation Thread + Docked Composer */
                <>
                  <div className="flex-1 overflow-y-auto px-4 py-5">
                    <div
                      className={`mx-auto space-y-5 ${
                        showRightPane ? "max-w-full" : "max-w-[680px]"
                      }`}
                    >
                      {/* User Prompt Message Bubble */}
                      {lastSubmittedNeed && (
                        <div className="animate-fade-in flex justify-end">
                          <div className="max-w-[90%] rounded-2xl border border-[var(--border)] bg-[var(--bg-subtle)] px-4 py-2.5 text-[13px] leading-relaxed text-[var(--ink)]">
                            {lastSubmittedNeed}
                          </div>
                        </div>
                      )}

                      {/* Error Callout */}
                      {error && (
                        <div className="animate-fade-in flex items-start gap-2.5 rounded-xl border border-[var(--err-border)] bg-[var(--err-soft)] px-3.5 py-3 text-xs text-[var(--err)]">
                          <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
                          <div className="min-w-0">
                            <div className="font-semibold">
                              Analyse interrompue
                            </div>
                            <p className="mt-0.5 break-words opacity-95">
                              {error}
                            </p>
                          </div>
                        </div>
                      )}

                      {/* Interactive Discovery Panel (Claude Code Style Q&A Loop) */}
                      {discoveryRound && (
                        <DiscoveryPanel
                          key={`discovery-round-${discoveryRoundNum}`}
                          round={discoveryRound}
                          roundNumber={discoveryRoundNum}
                          teamMembers={draftTeamMembers}
                          onChangeTeamMembers={setDraftTeamMembers}
                          isBusy={isLoading}
                          onContinueDiscovery={(ans) =>
                            void handleContinueDiscovery(ans)
                          }
                          onConfirmAndBuild={(ans) =>
                            void handleConfirmDiscoveryAndBuild(ans)
                          }
                          onSkipAndBuild={() =>
                            void handleSkipDiscoveryAndBuild()
                          }
                        />
                      )}

                      {/* Agent Execution Timeline + Summary + Inline Artifact Cards */}
                      {!discoveryRound && (
                        <div className="space-y-4">
                          <AgentTracePanel
                            logs={
                              isLoading
                                ? liveSteps
                                : (bundle?.step_logs ?? liveSteps)
                            }
                            liveCurrentStage={liveCurrentStage}
                            providerUsed={bundle?.provider_used ?? null}
                            clarifications={
                              bundle?.model.clarification_questions ?? []
                            }
                            isLoading={isLoading}
                          />

                          {bundle && !isLoading && (
                            <div className="animate-fade-in space-y-3">
                              <p className="text-[13px] leading-relaxed text-[var(--ink)]">
                                <strong className="font-semibold">
                                  {bundle.model.name}
                                </strong>{" "}
                                — {bundle.model.summary}
                              </p>

                              {/* Antigravity-style Inline Artifact Cards */}
                              <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
                                <ArtifactLinkCard
                                  icon={<Layers className="h-3.5 w-3.5" />}
                                  title="MCD Merise & UML"
                                  meta={`${bundle.model.entities.length} entités · 8 vues`}
                                  active={
                                    showRightPane && activeTab === "diagrams"
                                  }
                                  onClick={() =>
                                    openArtifact("diagrams", "mcd_svg")
                                  }
                                />
                                <ArtifactLinkCard
                                  icon={<Database className="h-3.5 w-3.5" />}
                                  title="Schéma SQLite"
                                  meta={
                                    bundle.sql_report.valid
                                      ? `Validé · ${bundle.sql_report.tables_created.length} tables`
                                      : "Erreur SQL"
                                  }
                                  ok={bundle.sql_report.valid}
                                  active={
                                    showRightPane &&
                                    activeTab === "diagrams" &&
                                    requestedDiagramTab === "sql"
                                  }
                                  onClick={() => openArtifact("diagrams", "sql")}
                                />
                                <ArtifactLinkCard
                                  icon={<ListTodo className="h-3.5 w-3.5" />}
                                  title="Backlog & Devis"
                                  meta={`${bundle.model.sprints.reduce((s, sp) => s + sp.tasks.length, 0)} tickets · ${bundle.estimate.min_fcfa.toLocaleString("fr-FR")} F`}
                                  active={
                                    showRightPane && activeTab === "sprints"
                                  }
                                  onClick={() => openArtifact("sprints")}
                                />
                                <ArtifactLinkCard
                                  icon={<Cpu className="h-3.5 w-3.5" />}
                                  title="Architecture & Stack"
                                  meta={
                                    bundle.model.tech_architecture
                                      ? `${bundle.model.tech_architecture.layers.length} couches · ${bundle.model.tech_architecture.adrs.length} ADR`
                                      : "Agent 05 · Stack & Cloud"
                                  }
                                  active={
                                    showRightPane &&
                                    activeTab === "architecture"
                                  }
                                  onClick={() => openArtifact("architecture")}
                                />
                                <ArtifactLinkCard
                                  icon={<Code2 className="h-3.5 w-3.5" />}
                                  title="Ready-to-Code"
                                  meta="AGENTS.md · Prisma · OpenAPI"
                                  active={
                                    showRightPane &&
                                    activeTab === "ready_to_code"
                                  }
                                  onClick={() => openArtifact("ready_to_code")}
                                />
                                <ArtifactLinkCard
                                  icon={<FileText className="h-3.5 w-3.5" />}
                                  title="Aperçu & Devis PDF"
                                  meta="PDF natif + prévisualisation live"
                                  active={showRightPane && activeTab === "pdf"}
                                  onClick={() => openArtifact("pdf")}
                                />
                                <ArtifactLinkCard
                                  icon={<Share2 className="h-3.5 w-3.5" />}
                                  title="Connecteurs"
                                  meta={`${activeConnectorsCount}/5 live · Dry-Run`}
                                  active={showRightPane && activeTab === "sync"}
                                  onClick={() => openArtifact("sync")}
                                />
                              </div>
                            </div>
                          )}
                        </div>
                      )}
                    </div>
                  </div>

                  {/* Docked Bottom Composer */}
                  <div className="shrink-0 px-3 pt-1 pb-3">
                    <div
                      className={`mx-auto ${
                        showRightPane ? "max-w-full" : "max-w-[680px]"
                      }`}
                    >
                      <PromptComposer
                        need={need}
                        onChangeNeed={setNeed}
                        onSubmit={() => void handleRunAnalysis()}
                        isLoading={isLoading}
                        providers={providers}
                        selectedProvider={selectedProvider}
                        onSelectProvider={setSelectedProvider}
                        refiningProjectName={
                          bundle && refineMode ? bundle.model.name : null
                        }
                        onExitRefineMode={() => setRefineMode(false)}
                        interactiveDiscovery={interactiveDiscovery}
                        onToggleInteractiveDiscovery={() =>
                          setInteractiveDiscovery((v) => !v)
                        }
                      />
                    </div>
                  </div>
                </>
              )}
            </section>
          )}

          {/* Resizable Right Studio / Connectors / Live PDF Pane (Claude Artifacts Style) */}
          {showRightPane && (
            <>
              {!artifactMaximized && (
                <div
                  role="separator"
                  aria-orientation="vertical"
                  aria-label="Redimensionner le panneau droit"
                  onMouseDown={(e) => startHorizontalResize("right", e)}
                  className="w-1 shrink-0 cursor-col-resize bg-[var(--border)] transition-colors hover:bg-[var(--accent)]/60"
                />
              )}
              <main
                style={artifactMaximized ? undefined : { width: rightWidth }}
                className={`animate-fade-in flex min-w-0 flex-col overflow-hidden bg-[var(--bg-panel)] ${
                  artifactMaximized ? "flex-1" : "shrink-0"
                }`}
              >
                <header className="flex h-11 shrink-0 items-center justify-between gap-2 border-b border-[var(--border)] px-3">
                  <nav
                    className="no-scrollbar flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto pr-1"
                    aria-label="Vues artefacts"
                  >
                    {bundle && (
                      <>
                        <ArtifactTabButton
                          active={activeTab === "diagrams"}
                          onClick={() => setActiveTab("diagrams")}
                          icon={<Layers className="h-3.5 w-3.5 shrink-0" />}
                          label="Diagrammes & SQL"
                        />
                        <ArtifactTabButton
                          active={activeTab === "architecture"}
                          onClick={() => setActiveTab("architecture")}
                          icon={<Cpu className="h-3.5 w-3.5 shrink-0" />}
                          label="Architecture"
                        />
                        <ArtifactTabButton
                          active={activeTab === "sprints"}
                          onClick={() => setActiveTab("sprints")}
                          icon={<ListTodo className="h-3.5 w-3.5 shrink-0" />}
                          label="Backlog & Devis"
                        />
                        <ArtifactTabButton
                          active={activeTab === "ready_to_code"}
                          onClick={() => setActiveTab("ready_to_code")}
                          icon={<Code2 className="h-3.5 w-3.5 shrink-0" />}
                          label="Ready-to-Code"
                        />
                      </>
                    )}
                    <ArtifactTabButton
                      active={activeTab === "pdf"}
                      onClick={() => setActiveTab("pdf")}
                      icon={<FileText className="h-3.5 w-3.5 shrink-0" />}
                      label="PDF Live"
                    />
                    <ArtifactTabButton
                      active={activeTab === "sync"}
                      onClick={() => setActiveTab("sync")}
                      icon={<Share2 className="h-3.5 w-3.5 shrink-0" />}
                      label="Connecteurs"
                    />
                  </nav>

                  <div className="flex shrink-0 items-center gap-1">
                    {bundle?.sql_report.valid && (
                      <span className="mr-1 hidden items-center gap-1 rounded-full bg-[var(--ok-soft)] px-2 py-0.5 font-mono text-[10px] text-[var(--ok)] xl:inline-flex">
                        <CheckCircle2 className="h-3 w-3" /> SQLite OK
                      </span>
                    )}
                    <button
                      type="button"
                      onClick={() => setArtifactMaximized((m) => !m)}
                      title={
                        artifactMaximized ? "Restaurer le split" : "Plein écran"
                      }
                      aria-label="Agrandir ou restaurer le panneau d'artefacts"
                      className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
                    >
                      {artifactMaximized ? (
                        <Minimize2 className="h-3.5 w-3.5" />
                      ) : (
                        <Maximize2 className="h-3.5 w-3.5" />
                      )}
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        setArtifactMaximized(false);
                        setArtifactPaneOpen(false);
                      }}
                      title="Fermer le panneau droit"
                      aria-label="Fermer le panneau droit"
                      className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--ink-muted)] transition-colors hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
                    >
                      <X className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </header>

                <div className="flex-1 overflow-y-auto p-4">
                  {activeTab === "pdf" ? (
                    <PdfPreviewPane
                      bundle={bundle}
                      workspaceDir={activeWorkspaceDir}
                      customPreviewHtml={customPdfPreview?.html ?? null}
                      customPreviewTitle={customPdfPreview?.title ?? null}
                      onClearCustomPreview={() => setCustomPdfPreview(null)}
                    />
                  ) : activeTab === "sync" ? (
                    <SyncPanel
                      bundle={bundle}
                      connectorsStatus={connectorsStatus}
                      onOpenSettings={() => setIsSettingsOpen(true)}
                    />
                  ) : bundle ? (
                    <>
                      {activeTab === "diagrams" && (
                        <DiagramsView
                          bundle={bundle}
                          requestedTab={requestedDiagramTab}
                          workspaceDir={activeWorkspaceDir}
                          onPreviewPdf={handleOpenPdfPreview}
                        />
                      )}
                      {activeTab === "architecture" && (
                        <TechArchitectureView
                          bundle={bundle}
                          selectedProvider={selectedProvider}
                          onBundleUpdated={setBundle}
                        />
                      )}
                      {activeTab === "sprints" && (
                        <SprintsEstimateView
                          bundle={bundle}
                          workspaceDir={activeWorkspaceDir}
                          onPreviewPdf={handleOpenPdfPreview}
                          onBundleUpdated={setBundle}
                        />
                      )}
                      {activeTab === "ready_to_code" && (
                        <ReadyToCodeView
                          bundle={bundle}
                          workspaceDir={activeWorkspaceDir}
                          onRequestSelectWorkspace={() => {
                            if (activeProject) {
                              setWorkspaceModal({
                                open: true,
                                mode: "bind_workspace",
                                targetProject: activeProject,
                              });
                            }
                          }}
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
                          >
                            <img
                              src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg.content)}`}
                              alt="Diagramme MCD Merise archivé"
                              className="mx-auto block max-w-full"
                            />
                          </div>
                        ))}
                    </div>
                  ) : (
                    <SyncPanel
                      bundle={null}
                      connectorsStatus={connectorsStatus}
                      onOpenSettings={() => setIsSettingsOpen(true)}
                    />
                  )}
                </div>
              </main>
            </>
          )}
        </div>
      </div>

      <SettingsModal
        open={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
        onSaved={() => void refreshMeta()}
        theme={theme}
        onChangeTheme={setTheme}
        providers={providers}
        selectedProvider={selectedProvider}
        onChangeSelectedProvider={setSelectedProvider}
        interactiveDiscovery={interactiveDiscovery}
        onChangeInteractiveDiscovery={setInteractiveDiscovery}
      />

      <WorkspaceFolderModal
        open={workspaceModal.open}
        mode={workspaceModal.mode}
        initialPath={workspaceModal.targetProject?.workspace_dir ?? null}
        projectName={workspaceModal.targetProject?.name ?? ""}
        onClose={() =>
          setWorkspaceModal((prev) => ({ ...prev, open: false }))
        }
        onConfirm={handleConfirmWorkspaceModal}
      />

      <OnboardingModal
        open={isOnboardingOpen}
        onClose={handleDismissOnboarding}
        onConfigured={() => {
          void refreshMeta();
        }}
      />

      <RemoteModal
        open={isRemoteOpen}
        onClose={() => setIsRemoteOpen(false)}
        onStatusChange={setRemoteStatus}
      />
    </div>
  );
}

function SunuArchiMark({ size = 15 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden="true"
      className="shrink-0"
    >
      <path
        d="M12 2.5L20.5 19.5H16.2L12 10.6L7.8 19.5H3.5L12 2.5Z"
        fill="currentColor"
      />
      <circle cx="12" cy="18.2" r="2.1" fill="var(--accent)" />
    </svg>
  );
}

interface ArtifactTabButtonProps {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  label: string;
}

function ArtifactTabButton({
  active,
  onClick,
  icon,
  label,
}: ArtifactTabButtonProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`inline-flex h-7 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full px-3 text-xs font-medium transition-[transform,background-color,color] duration-150 ease-out active:scale-[0.97] ${
        active
          ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
          : "text-[var(--ink-muted)] hover:bg-[var(--bg-subtle)] hover:text-[var(--ink)]"
      }`}
    >
      {icon}
      {label}
    </button>
  );
}

interface ArtifactLinkCardProps {
  icon: React.ReactNode;
  title: string;
  meta: string;
  active: boolean;
  ok?: boolean;
  onClick: () => void;
}

function ArtifactLinkCard({
  icon,
  title,
  meta,
  active,
  ok,
  onClick,
}: ArtifactLinkCardProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`flex items-center gap-2.5 rounded-2xl border px-3.5 py-2.5 text-left transition-[transform,border-color,background-color] duration-150 active:scale-[0.98] ${
        active
          ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
          : "border-[var(--border)] bg-[var(--bg-elevated)] hover:border-[var(--border-strong)] hover:bg-[var(--bg-subtle)]"
      }`}
    >
      <span
        className={`flex h-7 w-7 shrink-0 items-center justify-center rounded-lg border border-[var(--border)] bg-[var(--bg-panel)] ${
          ok === true ? "text-[var(--ok)]" : "text-[var(--ink-muted)]"
        }`}
      >
        {icon}
      </span>
      <div className="min-w-0">
        <div className="truncate text-xs font-medium text-[var(--ink)]">
          {title}
        </div>
        <div className="truncate text-[11px] text-[var(--ink-faint)] tabular-nums">
          {meta}
        </div>
      </div>
    </button>
  );
}

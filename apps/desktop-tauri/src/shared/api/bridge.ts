import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { z } from "zod";

import {
  AnalysisBundleSchema,
  ArtifactRecordSchema,
  BrowseDirectoryResultSchema,
  ConnectorStatusSchema,
  DiscoveryRoundSchema,
  ExportSummarySchema,
  GitHubDeviceFlowStartSchema,
  GitHubDevicePollResultSchema,
  GitHubRepoChoiceSchema,
  MaterializeWorkspaceResultSchema,
  NativePdfResultSchema,
  OllamaStatusSchema,
  ProjectRecordSchema,
  ProviderInfoSchema,
  ProviderTestResultSchema,
  ReadyToCodePackSchema,
  RemoteStatusSchema,
  SessionRecordSchema,
  SettingsSnapshotSchema,
  StreamEventSchema,
  SyncOutcomeSchema,
  TrelloLocalOAuthSessionSchema,
  type AnalysisBundle,
  type ArtifactRecord,
  type BrowseDirectoryResult,
  type ConnectorStatus,
  type DiscoveryAnswer,
  type DiscoveryRound,
  type ExportSummary,
  type GitHubDeviceFlowStart,
  type GitHubDevicePollResult,
  type GitHubRepoChoice,
  type MaterializeWorkspaceResult,
  type NativePdfResult,
  type OllamaStatus,
  type ProjectRecord,
  type ProviderInfo,
  type ProviderKind,
  type ProviderTestResult,
  type ReadyToCodePack,
  type RemoteStatus,
  type SessionRecord,
  type SettingsSnapshot,
  type StreamEvent,
  type SyncOutcome,
  type SyncTarget,
  type TeamMember,
  type TrelloLocalOAuthSession,
} from "../schemas/sunuarchi";

const FALLBACK_API_BASE = "http://127.0.0.1:8000";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function httpJson<T>(
  path: string,
  init: RequestInit,
  schema: z.ZodType<T, z.ZodTypeDef, unknown>
): Promise<T> {
  const response = await fetch(`${FALLBACK_API_BASE}${path}`, {
    ...init,
    headers: { "Content-Type": "application/json", ...(init.headers ?? {}) },
  });
  const payload: unknown = await response.json();
  if (!response.ok) {
    const errObj = z.object({ error: z.string() }).safeParse(payload);
    throw new Error(
      errObj.success ? errObj.data.error : `Erreur HTTP ${response.status}`
    );
  }
  return schema.parse(payload);
}

export async function fetchProviders(): Promise<ProviderInfo[]> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("get_providers");
    return z.array(ProviderInfoSchema).parse(raw);
  }
  const res = await httpJson(
    "/providers",
    { method: "GET" },
    z.object({ providers: z.array(ProviderInfoSchema) })
  );
  return res.providers;
}

export async function fetchProjects(): Promise<ProjectRecord[]> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("list_projects");
    return z.array(ProjectRecordSchema).parse(raw);
  }
  const res = await httpJson(
    "/projects",
    { method: "GET" },
    z.object({ projects: z.array(ProjectRecordSchema) })
  );
  return res.projects;
}

export async function fetchConnectorsStatus(): Promise<ConnectorStatus[]> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("get_connectors_status");
    return z.array(ConnectorStatusSchema).parse(raw);
  }
  const res = await httpJson(
    "/connectors/status",
    { method: "GET" },
    z.object({ connectors: z.array(ConnectorStatusSchema) })
  );
  return res.connectors;
}

export async function loadProjectBundle(
  projectId: string
): Promise<AnalysisBundle> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("load_project_bundle", { projectId });
    return AnalysisBundleSchema.parse(raw);
  }
  return httpJson(
    `/projects/${encodeURIComponent(projectId)}/bundle`,
    { method: "GET" },
    AnalysisBundleSchema
  );
}

export async function fetchProjectArtifacts(
  projectId: string
): Promise<ArtifactRecord[]> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("get_project_artifacts", { projectId });
    return z.array(ArtifactRecordSchema).parse(raw);
  }
  return [];
}

export async function discoverRequirements(
  need: string,
  previousAnswers: DiscoveryAnswer[],
  preferredProvider: ProviderKind | null
): Promise<DiscoveryRound> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("discover_requirements", {
      need,
      previousAnswers,
      preferredProvider,
    });
    return DiscoveryRoundSchema.parse(raw);
  }
  return httpJson(
    "/discover",
    {
      method: "POST",
      body: JSON.stringify({
        need,
        previous_answers: previousAnswers,
        preferred_provider: preferredProvider,
      }),
    },
    DiscoveryRoundSchema
  );
}

export async function runAgentAnalysis(
  need: string,
  preferredProvider: ProviderKind | null,
  teamMembers: TeamMember[] = []
): Promise<AnalysisBundle> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("analyze_need", {
      need,
      preferredProvider,
      teamMembers,
    });
    return AnalysisBundleSchema.parse(raw);
  }
  return httpJson(
    "/analyze",
    {
      method: "POST",
      body: JSON.stringify({
        need,
        preferred_provider: preferredProvider,
        team_members: teamMembers,
      }),
    },
    AnalysisBundleSchema
  );
}

export async function assignTeamToProject(
  projectId: string,
  teamMembers: TeamMember[],
  manualOverrides: Record<string, string> = {},
  autoAssign = true
): Promise<AnalysisBundle> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("assign_team_to_project", {
      projectId,
      teamMembers,
      manualOverrides,
      autoAssign,
    });
    return AnalysisBundleSchema.parse(raw);
  }
  return httpJson(
    `/projects/${encodeURIComponent(projectId)}/assign-team`,
    {
      method: "POST",
      body: JSON.stringify({
        team_members: teamMembers,
        manual_overrides: manualOverrides,
        auto_assign: autoAssign,
      }),
    },
    AnalysisBundleSchema
  );
}

export async function generateTechArchitecture(
  projectId: string,
  stackPreference: string | null,
  preferredProvider: ProviderKind | null
): Promise<AnalysisBundle> {
  const cleanedPref = stackPreference?.trim() || null;
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("generate_tech_architecture", {
      projectId,
      stackPreference: cleanedPref,
      preferredProvider,
    });
    return AnalysisBundleSchema.parse(raw);
  }
  return httpJson(
    `/projects/${encodeURIComponent(projectId)}/tech-architecture`,
    {
      method: "POST",
      body: JSON.stringify({
        stack_preference: cleanedPref,
        preferred_provider: preferredProvider,
      }),
    },
    AnalysisBundleSchema
  );
}

export async function syncExternalConnectors(
  bundle: AnalysisBundle,
  targets: SyncTarget[],
  gmailRecipient: string | null,
  dispatchToAssignees = false
): Promise<SyncOutcome[]> {
  const request = {
    targets,
    confirmed: true,
    gmail_recipient: gmailRecipient?.trim() ? gmailRecipient.trim() : null,
    dispatch_to_assignees: dispatchToAssignees,
  };
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("sync_connectors", { bundle, request });
    return z.array(SyncOutcomeSchema).parse(raw);
  }
  const res = await httpJson(
    "/sync",
    {
      method: "POST",
      body: JSON.stringify({ bundle, request }),
    },
    z.object({ outcomes: z.array(SyncOutcomeSchema) })
  );
  return res.outcomes;
}

export async function exportPackToDisk(
  bundle: AnalysisBundle
): Promise<ExportSummary> {
  if (!isTauriRuntime()) {
    throw new Error("L'export direct sur disque nécessite l'application Desktop Tauri.");
  }
  const raw: unknown = await invoke("export_artifacts_to_disk", { bundle });
  return ExportSummarySchema.parse(raw);
}

export async function fetchReadyToCodePack(
  bundle: AnalysisBundle
): Promise<ReadyToCodePack> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("build_ready_to_code_pack", { bundle });
    return ReadyToCodePackSchema.parse(raw);
  }
  return httpJson(
    `/projects/${encodeURIComponent(bundle.project_id)}/ready-to-code`,
    { method: "GET" },
    ReadyToCodePackSchema
  );
}

export async function exportReadyToCodePack(
  bundle: AnalysisBundle
): Promise<ExportSummary> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("export_ready_to_code_pack", { bundle });
    return ExportSummarySchema.parse(raw);
  }
  return httpJson(
    `/projects/${encodeURIComponent(bundle.project_id)}/ready-to-code/export`,
    { method: "POST" },
    ExportSummarySchema
  );
}

export async function transcribeVoiceBase64(
  audioBase64: string,
  filename: string
): Promise<string> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("transcribe_voice", {
      audioBase64,
      filename,
    });
    return z.string().parse(raw);
  }
  const res = await httpJson(
    "/transcribe",
    {
      method: "POST",
      body: JSON.stringify({ audio_base64: audioBase64, filename }),
    },
    z.object({ text: z.string() })
  );
  return res.text;
}

export async function fetchApiSettings(): Promise<SettingsSnapshot> {
  if (!isTauriRuntime()) {
    throw new Error(
      "La gestion intégrée des clés API est disponible dans l'application Desktop Tauri."
    );
  }
  const raw: unknown = await invoke("get_api_settings");
  return SettingsSnapshotSchema.parse(raw);
}

export async function saveApiSettings(
  updates: Record<string, string>,
  clearKeys: string[]
): Promise<SettingsSnapshot> {
  if (!isTauriRuntime()) {
    throw new Error(
      "La sauvegarde des clés API nécessite l'application Desktop Tauri."
    );
  }
  const raw: unknown = await invoke("save_api_settings", {
    updates,
    clearKeys,
  });
  return SettingsSnapshotSchema.parse(raw);
}

export async function refineProject(
  projectId: string,
  instruction: string,
  preferredProvider: ProviderKind | null
): Promise<AnalysisBundle> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("refine_project", {
      projectId,
      instruction,
      preferredProvider,
    });
    return AnalysisBundleSchema.parse(raw);
  }
  return httpJson(
    `/projects/${encodeURIComponent(projectId)}/refine`,
    {
      method: "POST",
      body: JSON.stringify({
        instruction,
        preferred_provider: preferredProvider,
      }),
    },
    AnalysisBundleSchema
  );
}

export async function renameProject(
  projectId: string,
  newName: string
): Promise<ProjectRecord> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("rename_project", { projectId, newName });
    return ProjectRecordSchema.parse(raw);
  }
  const res = await httpJson(
    `/projects/${encodeURIComponent(projectId)}`,
    {
      method: "PATCH",
      body: JSON.stringify({ name: newName }),
    },
    z.object({ project: ProjectRecordSchema })
  );
  return res.project;
}

export async function deleteProject(projectId: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("delete_project", { projectId });
    return;
  }
  const resp = await fetch(
    `${FALLBACK_API_BASE}/projects/${encodeURIComponent(projectId)}`,
    { method: "DELETE" }
  );
  if (!resp.ok && resp.status !== 204) {
    throw new Error(`Suppression impossible (HTTP ${resp.status})`);
  }
}

export async function testLlmProvider(
  kind: ProviderKind
): Promise<ProviderTestResult> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("test_llm_provider", { kind });
    return ProviderTestResultSchema.parse(raw);
  }
  return httpJson(
    "/providers/test",
    { method: "POST", body: JSON.stringify({ kind }) },
    ProviderTestResultSchema
  );
}

export async function checkOllamaLocal(): Promise<OllamaStatus> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("check_ollama_local");
    return OllamaStatusSchema.parse(raw);
  }
  return httpJson("/ollama/status", { method: "GET" }, OllamaStatusSchema);
}

export async function startGitHubDeviceFlow(
  clientIdOverride?: string
): Promise<GitHubDeviceFlowStart> {
  if (!isTauriRuntime()) {
    throw new Error("OAuth GitHub 1-clic nécessite l'application Desktop.");
  }
  const raw: unknown = await invoke("start_github_device_flow", {
    clientIdOverride: clientIdOverride?.trim() || null,
  });
  return GitHubDeviceFlowStartSchema.parse(raw);
}

export async function pollGitHubDeviceFlow(
  deviceCode: string,
  clientIdOverride?: string
): Promise<GitHubDevicePollResult> {
  if (!isTauriRuntime()) {
    throw new Error("OAuth GitHub 1-clic nécessite l'application Desktop.");
  }
  const raw: unknown = await invoke("poll_github_device_flow", {
    deviceCode,
    clientIdOverride: clientIdOverride?.trim() || null,
  });
  return GitHubDevicePollResultSchema.parse(raw);
}

export async function listGitHubRepos(): Promise<GitHubRepoChoice[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  const raw: unknown = await invoke("list_github_repos");
  return z.array(GitHubRepoChoiceSchema).parse(raw);
}

export async function startTrelloLocalOAuth(
  apiKeyOverride?: string
): Promise<TrelloLocalOAuthSession> {
  if (!isTauriRuntime()) {
    throw new Error("OAuth Trello 1-clic nécessite l'application Desktop.");
  }
  const raw: unknown = await invoke("start_trello_local_oauth", {
    apiKeyOverride: apiKeyOverride?.trim() || null,
  });
  return TrelloLocalOAuthSessionSchema.parse(raw);
}

export async function getRemoteStatus(): Promise<RemoteStatus> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("get_remote_status");
    return RemoteStatusSchema.parse(raw);
  }
  return httpJson("/remote/status", { method: "GET" }, RemoteStatusSchema);
}

export async function startRemoteServer(port = 8787): Promise<RemoteStatus> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("start_remote_server", { port });
    return RemoteStatusSchema.parse(raw);
  }
  return httpJson("/remote/start", { method: "POST" }, RemoteStatusSchema);
}

export async function stopRemoteServer(): Promise<RemoteStatus> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("stop_remote_server");
    return RemoteStatusSchema.parse(raw);
  }
  return httpJson("/remote/stop", { method: "POST" }, RemoteStatusSchema);
}

export async function revokeRemoteSessions(): Promise<RemoteStatus> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("revoke_remote_sessions");
    return RemoteStatusSchema.parse(raw);
  }
  return httpJson("/remote/revoke", { method: "POST" }, RemoteStatusSchema);
}

export async function startRemoteTunnel(): Promise<RemoteStatus> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("start_remote_tunnel");
    return RemoteStatusSchema.parse(raw);
  }
  return httpJson(
    "/remote/tunnel/start",
    { method: "POST" },
    RemoteStatusSchema
  );
}

export async function stopRemoteTunnel(): Promise<RemoteStatus> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("stop_remote_tunnel");
    return RemoteStatusSchema.parse(raw);
  }
  return httpJson("/remote/tunnel/stop", { method: "POST" }, RemoteStatusSchema);
}

export async function browsePcDirectories(
  path?: string | null
): Promise<BrowseDirectoryResult> {
  const cleaned = path?.trim() || null;
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("browse_pc_directories", {
      path: cleaned,
    });
    return BrowseDirectoryResultSchema.parse(raw);
  }
  const qs = cleaned ? `?path=${encodeURIComponent(cleaned)}` : "";
  return httpJson(`/fs/browse${qs}`, { method: "GET" }, BrowseDirectoryResultSchema);
}

export async function createPcWorkspaceFolder(
  parentDir: string,
  folderName: string
): Promise<string> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("create_pc_workspace_folder", {
      parentDir,
      folderName,
    });
    return z.string().parse(raw);
  }
  const res = await httpJson(
    "/fs/mkdir",
    {
      method: "POST",
      body: JSON.stringify({ parent_dir: parentDir, folder_name: folderName }),
    },
    z.object({ path: z.string() })
  );
  return res.path;
}

export async function createProjectContainer(
  name: string,
  workspaceDir?: string | null,
  summary = "",
  domain = "Génie Logiciel"
): Promise<ProjectRecord> {
  const cleanedWs = workspaceDir?.trim() || null;
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("create_project_container", {
      name,
      summary,
      domain,
      workspaceDir: cleanedWs,
    });
    return ProjectRecordSchema.parse(raw);
  }
  const res = await httpJson(
    "/projects",
    {
      method: "POST",
      body: JSON.stringify({
        name,
        summary,
        domain,
        workspace_dir: cleanedWs,
      }),
    },
    z.object({ project: ProjectRecordSchema })
  );
  return res.project;
}

export async function setProjectWorkspace(
  projectId: string,
  workspaceDir: string | null
): Promise<ProjectRecord> {
  const cleanedWs = workspaceDir?.trim() || null;
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("set_project_workspace", {
      projectId,
      workspaceDir: cleanedWs,
    });
    return ProjectRecordSchema.parse(raw);
  }
  const res = await httpJson(
    `/projects/${encodeURIComponent(projectId)}/workspace`,
    {
      method: "PATCH",
      body: JSON.stringify({ workspace_dir: cleanedWs }),
    },
    z.object({ project: ProjectRecordSchema })
  );
  return res.project;
}

export async function listProjectConversations(
  projectId: string
): Promise<SessionRecord[]> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("list_project_conversations", {
      projectId,
    });
    return z.array(SessionRecordSchema).parse(raw);
  }
  const res = await httpJson(
    `/projects/${encodeURIComponent(projectId)}/conversations`,
    { method: "GET" },
    z.object({ conversations: z.array(SessionRecordSchema) })
  );
  return res.conversations;
}

export async function materializeProjectWorkspace(
  projectId: string,
  targetDir?: string | null
): Promise<MaterializeWorkspaceResult> {
  const cleaned = targetDir?.trim() || null;
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("materialize_project_workspace", {
      projectId,
      targetDir: cleaned,
    });
    return MaterializeWorkspaceResultSchema.parse(raw);
  }
  return httpJson(
    `/projects/${encodeURIComponent(projectId)}/materialize`,
    {
      method: "POST",
      body: JSON.stringify({ target_dir: cleaned }),
    },
    MaterializeWorkspaceResultSchema
  );
}

export async function generateNativePdf(
  html: string,
  filename: string,
  workspaceDir?: string | null,
  openAfter = true
): Promise<NativePdfResult> {
  const cleanedWs = workspaceDir?.trim() || null;
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("generate_native_pdf", {
      html,
      filename,
      workspaceDir: cleanedWs,
      openAfter,
    });
    return NativePdfResultSchema.parse(raw);
  }
  return httpJson(
    "/pdf/generate",
    {
      method: "POST",
      body: JSON.stringify({
        html,
        filename,
        workspace_dir: cleanedWs,
        open_after: openAfter,
      }),
    },
    NativePdfResultSchema
  );
}

export async function openPathInExplorer(path: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("open_path_in_explorer", { path });
  }
}

/**
 * S'abonne au flux temps réel des 4 agents (événements Tauri natifs en Desktop
 * ou EventSource SSE sur `sunuarchi-server` en mode navigateur).
 */
export function subscribeStreamEvents(
  onEvent: (event: StreamEvent) => void
): () => void {
  if (isTauriRuntime()) {
    let active = true;
    let unlistenFn: (() => void) | null = null;
    void listen<unknown>("sunuarchi://stream", (msg) => {
      if (!active) return;
      const parsed = StreamEventSchema.safeParse(msg.payload);
      if (parsed.success) {
        onEvent(parsed.data);
      }
    }).then((fn) => {
      if (active) {
        unlistenFn = fn;
      } else {
        fn();
      }
    });
    return () => {
      active = false;
      if (unlistenFn) unlistenFn();
    };
  }

  const es = new EventSource(`${FALLBACK_API_BASE}/events`);
  es.addEventListener("stream", (ev: MessageEvent<string>) => {
    try {
      const raw: unknown = JSON.parse(ev.data);
      const parsed = StreamEventSchema.safeParse(raw);
      if (parsed.success) {
        onEvent(parsed.data);
      }
    } catch {
      // Ignore malformed SSE payload
    }
  });
  return () => es.close();
}

import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";

import {
  AnalysisBundleSchema,
  ArtifactRecordSchema,
  ConnectorStatusSchema,
  ExportSummarySchema,
  ProjectRecordSchema,
  ProviderInfoSchema,
  SettingsSnapshotSchema,
  SyncOutcomeSchema,
  type AnalysisBundle,
  type ArtifactRecord,
  type ConnectorStatus,
  type ExportSummary,
  type ProjectRecord,
  type ProviderInfo,
  type ProviderKind,
  type SettingsSnapshot,
  type SyncOutcome,
  type SyncTarget,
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

export async function runAgentAnalysis(
  need: string,
  preferredProvider: ProviderKind | null
): Promise<AnalysisBundle> {
  if (isTauriRuntime()) {
    const raw: unknown = await invoke("analyze_need", {
      need,
      preferredProvider,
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
      }),
    },
    AnalysisBundleSchema
  );
}

export async function syncExternalConnectors(
  bundle: AnalysisBundle,
  targets: SyncTarget[],
  gmailRecipient: string | null
): Promise<SyncOutcome[]> {
  const request = {
    targets,
    confirmed: true,
    gmail_recipient: gmailRecipient?.trim() ? gmailRecipient.trim() : null,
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

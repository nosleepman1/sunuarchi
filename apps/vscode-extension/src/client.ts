export type SyncTarget =
  | "trello"
  | "click_up"
  | "git_hub_issues"
  | "slack"
  | "gmail";

export interface ProviderInfo {
  kind: string;
  label: string;
  configured: boolean;
  offline: boolean;
}

export interface ConnectorStatus {
  target: SyncTarget;
  label: string;
  configured: boolean;
  required_env: string[];
}

export interface HealthResponse {
  status: string;
  service: string;
  providers: ProviderInfo[];
  connectors: ConnectorStatus[];
}

export interface AnalysisBundle {
  project_id: string;
  session_id: string;
  provider_used: string;
  model: {
    name: string;
    summary: string;
    domain: string;
    sprints: Array<{
      number: number;
      goal: string;
      tasks: Array<{
        title: string;
        user_story: string;
        priority: string;
        hours: number;
        role: string;
        acceptance_criteria: string[];
      }>;
    }>;
  };
  artifacts: {
    sql_ddl: string;
    sql_seed: string;
    merise_mcd_svg: string;
    mermaid_class: string;
    mermaid_er: string;
    mermaid_sequence: string;
    mermaid_activity: string;
    plantuml: string;
    staruml_mdj: string;
  };
  sql_report: {
    valid: boolean;
    attempts: number;
    tables_created: string[];
    rows_inserted: number;
    errors: string[];
  };
  estimate: {
    total_hours: number;
    total_days: number;
    min_fcfa: number;
    max_fcfa: number;
  };
}

export interface SyncOutcome {
  target: SyncTarget;
  mode: string;
  url: string | null;
  exported_file: string | null;
  detail: string;
}

async function requestJson<T>(
  baseUrl: string,
  path: string,
  init?: RequestInit
): Promise<T> {
  const url = `${baseUrl.replace(/\/+$/, "")}${path}`;
  const resp = await fetch(url, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...(init?.headers ?? {}),
    },
  });
  const data = (await resp.json()) as { error?: string } & T;
  if (!resp.ok) {
    throw new Error(data.error ?? `Erreur serveur SunuArchi (HTTP ${resp.status})`);
  }
  return data;
}

export function checkHealth(baseUrl: string): Promise<HealthResponse> {
  return requestJson<HealthResponse>(baseUrl, "/health", { method: "GET" });
}

export function analyzeNeed(
  baseUrl: string,
  need: string
): Promise<AnalysisBundle> {
  return requestJson<AnalysisBundle>(baseUrl, "/analyze", {
    method: "POST",
    body: JSON.stringify({ need, preferred_provider: null }),
  });
}

export async function syncConnectors(
  baseUrl: string,
  bundle: AnalysisBundle,
  targets: SyncTarget[],
  gmailRecipient: string | null
): Promise<SyncOutcome[]> {
  const res = await requestJson<{ outcomes: SyncOutcome[] }>(baseUrl, "/sync", {
    method: "POST",
    body: JSON.stringify({
      bundle,
      request: {
        targets,
        confirmed: true,
        gmail_recipient: gmailRecipient,
      },
    }),
  });
  return res.outcomes;
}

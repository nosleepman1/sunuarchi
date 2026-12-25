import { z } from "zod";

export const SyncTargetSchema = z.enum([
  "trello",
  "click_up",
  "git_hub_issues",
  "slack",
  "gmail",
]);

export type SyncTarget = z.infer<typeof SyncTargetSchema>;

export const ProviderInfoSchema = z.object({
  kind: z.string(),
  label: z.string(),
  configured: z.boolean(),
  offline: z.boolean(),
});

export type ProviderInfo = z.infer<typeof ProviderInfoSchema>;

export const ConnectorStatusSchema = z.object({
  target: SyncTargetSchema,
  label: z.string(),
  configured: z.boolean(),
  required_env: z.array(z.string()),
});

export type ConnectorStatus = z.infer<typeof ConnectorStatusSchema>;

export const HealthResponseSchema = z.object({
  status: z.string(),
  service: z.string(),
  providers: z.array(ProviderInfoSchema),
  connectors: z.array(ConnectorStatusSchema),
});

export type HealthResponse = z.infer<typeof HealthResponseSchema>;

export const AnalysisBundleSchema = z.object({
  project_id: z.string(),
  session_id: z.string(),
  provider_used: z.string(),
  model: z.object({
    name: z.string(),
    summary: z.string(),
    domain: z.string().default(""),
    sprints: z
      .array(
        z.object({
          number: z.number(),
          goal: z.string(),
          tasks: z.array(
            z.object({
              title: z.string(),
              user_story: z.string(),
              priority: z.string(),
              hours: z.number(),
              role: z.string(),
              acceptance_criteria: z.array(z.string()).default([]),
            })
          ),
        })
      )
      .default([]),
  }),
  artifacts: z.object({
    sql_ddl: z.string(),
    sql_seed: z.string(),
    merise_mcd_svg: z.string(),
    mermaid_class: z.string(),
    mermaid_er: z.string(),
    mermaid_sequence: z.string(),
    mermaid_activity: z.string(),
    plantuml: z.string(),
    staruml_mdj: z.string(),
  }),
  sql_report: z.object({
    valid: z.boolean(),
    attempts: z.number(),
    tables_created: z.array(z.string()),
    rows_inserted: z.number(),
    errors: z.array(z.string()),
  }),
  estimate: z.object({
    total_hours: z.number(),
    total_days: z.number(),
    min_fcfa: z.number(),
    max_fcfa: z.number(),
  }),
});

export type AnalysisBundle = z.infer<typeof AnalysisBundleSchema>;

export const SyncOutcomeSchema = z.object({
  target: SyncTargetSchema,
  mode: z.string(),
  url: z.string().nullable(),
  exported_file: z.string().nullable(),
  detail: z.string(),
});

export type SyncOutcome = z.infer<typeof SyncOutcomeSchema>;

const ErrorPayloadSchema = z.object({
  error: z.string(),
});

async function requestJson<T>(
  baseUrl: string,
  path: string,
  schema: z.ZodType<T>,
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
  const payload: unknown = await resp.json();
  if (!resp.ok) {
    const parsedErr = ErrorPayloadSchema.safeParse(payload);
    throw new Error(
      parsedErr.success
        ? parsedErr.data.error
        : `Erreur serveur SunuArchi (HTTP ${resp.status})`
    );
  }
  return schema.parse(payload);
}

export function checkHealth(baseUrl: string): Promise<HealthResponse> {
  return requestJson(baseUrl, "/health", HealthResponseSchema, {
    method: "GET",
  });
}

export function analyzeNeed(
  baseUrl: string,
  need: string
): Promise<AnalysisBundle> {
  return requestJson(baseUrl, "/analyze", AnalysisBundleSchema, {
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
  const res = await requestJson(
    baseUrl,
    "/sync",
    z.object({ outcomes: z.array(SyncOutcomeSchema) }),
    {
      method: "POST",
      body: JSON.stringify({
        bundle,
        request: {
          targets,
          confirmed: true,
          gmail_recipient: gmailRecipient,
        },
      }),
    }
  );
  return res.outcomes;
}

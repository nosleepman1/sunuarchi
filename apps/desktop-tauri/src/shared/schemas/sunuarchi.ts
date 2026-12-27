import { z } from "zod";

export const ProviderKindSchema = z.enum([
  "groq",
  "deepseek",
  "gemini",
  "claude",
  "openai",
  "ollama",
]);

export type ProviderKind = z.infer<typeof ProviderKindSchema>;

export const ProviderInfoSchema = z.object({
  kind: ProviderKindSchema,
  label: z.string(),
  configured: z.boolean(),
  offline: z.boolean(),
});

export type ProviderInfo = z.infer<typeof ProviderInfoSchema>;

export const ProjectRecordSchema = z.object({
  id: z.string(),
  name: z.string(),
  summary: z.string(),
  domain: z.string(),
  budget_min_fcfa: z.number(),
  budget_max_fcfa: z.number(),
  workspace_dir: z.string().nullable().optional().default(null),
  created_at: z.string(),
  updated_at: z.string(),
});

export type ProjectRecord = z.infer<typeof ProjectRecordSchema>;

export const SessionRecordSchema = z.object({
  id: z.string(),
  project_id: z.string(),
  provider: z.string(),
  status: z.string(),
  created_at: z.string(),
});

export type SessionRecord = z.infer<typeof SessionRecordSchema>;

export const DirectoryEntrySchema = z.object({
  name: z.string(),
  path: z.string(),
  is_dir: z.boolean(),
});

export type DirectoryEntry = z.infer<typeof DirectoryEntrySchema>;

export const BrowseDirectoryResultSchema = z.object({
  current_path: z.string(),
  parent_path: z.string().nullable(),
  entries: z.array(DirectoryEntrySchema),
  quick_roots: z.array(DirectoryEntrySchema),
});

export type BrowseDirectoryResult = z.infer<typeof BrowseDirectoryResultSchema>;

export const MaterializeWorkspaceResultSchema = z.object({
  workspace_dir: z.string(),
  files_written: z.array(z.string()),
  total_bytes: z.number(),
});

export type MaterializeWorkspaceResult = z.infer<
  typeof MaterializeWorkspaceResultSchema
>;

export const NativePdfResultSchema = z.object({
  pdf_path: z.string(),
  html_path: z.string(),
  engine: z.string(),
  size_bytes: z.number(),
  opened: z.boolean(),
});

export type NativePdfResult = z.infer<typeof NativePdfResultSchema>;

export const ArtifactRecordSchema = z.object({
  id: z.string(),
  project_id: z.string(),
  version: z.number(),
  kind: z.string(),
  content: z.string(),
  sql_valid: z.boolean(),
  created_at: z.string(),
});

export type ArtifactRecord = z.infer<typeof ArtifactRecordSchema>;

export const TechLayerChoiceSchema = z.object({
  layer: z.string(),
  technology: z.string(),
  purpose: z.string().default(""),
  justification: z.string().default(""),
  rejected_alternative: z.string().default(""),
  optional: z.boolean().default(false),
});

export type TechLayerChoice = z.infer<typeof TechLayerChoiceSchema>;

export const ArchitectureDecisionRecordSchema = z.object({
  id: z.string(),
  title: z.string(),
  decision: z.string().default(""),
  rationale: z.string().default(""),
  trade_off: z.string().default(""),
});

export type ArchitectureDecisionRecord = z.infer<
  typeof ArchitectureDecisionRecordSchema
>;

export const InfraHostingEstimateSchema = z.object({
  environment: z.string(),
  provider_stack: z.string(),
  monthly_usd: z.string().default(""),
  monthly_fcfa: z.string().default(""),
  notes: z.string().default(""),
});

export type InfraHostingEstimate = z.infer<typeof InfraHostingEstimateSchema>;

export const TechArchitectureSchema = z.object({
  architecture_style: z.string(),
  architecture_rationale: z.string().default(""),
  code_organization: z.string().default(""),
  folder_tree: z.string().default(""),
  layers: z.array(TechLayerChoiceSchema).default([]),
  caching_strategy: z.string().default(""),
  security_controls: z.array(z.string()).default([]),
  scalability_notes: z.array(z.string()).default([]),
  adrs: z.array(ArchitectureDecisionRecordSchema).default([]),
  hosting_estimates: z.array(InfraHostingEstimateSchema).default([]),
  architecture_mermaid: z.string().default(""),
});

export type TechArchitecture = z.infer<typeof TechArchitectureSchema>;

export const TeamMemberSchema = z.object({
  name: z.string(),
  email: z.string(),
  role: z.string().default("Fullstack"),
});

export type TeamMember = z.infer<typeof TeamMemberSchema>;

export const SprintTaskSchema = z.object({
  key: z.string().default(""),
  epic: z.string().default(""),
  task_type: z.string().default("backend"),
  title: z.string(),
  user_story: z.string(),
  priority: z.enum(["P0", "P1", "P2"]),
  hours: z.number(),
  story_points: z.number().default(0),
  role: z.string(),
  assignee_email: z.string().default(""),
  subtasks: z.array(z.string()).default([]),
  dependencies: z.array(z.string()).default([]),
  acceptance_criteria: z.array(z.string()).default([]),
});

export type SprintTask = z.infer<typeof SprintTaskSchema>;

export const SprintSchema = z.object({
  number: z.number(),
  goal: z.string(),
  tasks: z.array(SprintTaskSchema),
});

export type Sprint = z.infer<typeof SprintSchema>;

export const ProjectModelSchema = z.object({
  name: z.string(),
  summary: z.string(),
  domain: z.string().default(""),
  local_payments: z.array(z.string()).default([]),
  actors: z.array(z.object({ name: z.string(), role: z.string() })).default([]),
  use_cases: z
    .array(
      z.object({
        id: z.string(),
        actor: z.string(),
        title: z.string(),
        includes: z.array(z.string()).default([]),
      })
    )
    .default([]),
  entities: z.array(
    z.object({
      name: z.string(),
      description: z.string().default(""),
      attributes: z.array(
        z.object({
          name: z.string(),
          data_type: z.string(),
          primary_key: z.boolean().default(false),
          nullable: z.boolean().default(false),
          unique: z.boolean().default(false),
        })
      ),
      methods: z.array(z.string()).default([]),
    })
  ),
  associations: z
    .array(
      z.object({
        name: z.string(),
        from_entity: z.string(),
        from_card: z.string(),
        to_entity: z.string(),
        to_card: z.string(),
        attributes: z.array(z.string()).default([]),
      })
    )
    .default([]),
  api_endpoints: z
    .array(
      z.object({
        method: z.string(),
        path: z.string(),
        summary: z.string(),
      })
    )
    .default([]),
  sprints: z.array(SprintSchema).default([]),
  team_members: z.array(TeamMemberSchema).default([]),
  tech_architecture: TechArchitectureSchema.nullable().optional().default(null),
  clarification_questions: z.array(z.string()).default([]),
});

export const GeneratedArtifactsSchema = z.object({
  sql_ddl: z.string(),
  sql_seed: z.string(),
  merise_mcd_svg: z.string(),
  mermaid_class: z.string(),
  mermaid_er: z.string(),
  mermaid_sequence: z.string(),
  mermaid_activity: z.string(),
  plantuml: z.string(),
  staruml_mdj: z.string(),
});

export type GeneratedArtifacts = z.infer<typeof GeneratedArtifactsSchema>;

export const SqlValidationReportSchema = z.object({
  valid: z.boolean(),
  attempts: z.number(),
  tables_created: z.array(z.string()),
  rows_inserted: z.number(),
  sample_checks_passed: z.number(),
  errors: z.array(z.string()),
});

export const CostEstimateSchema = z.object({
  total_hours: z.number(),
  total_days: z.number(),
  team_size: z.number().optional().default(2),
  estimated_weeks: z.number().optional().default(2),
  min_fcfa: z.number(),
  max_fcfa: z.number(),
  breakdown: z.array(
    z.object({
      label: z.string(),
      hours: z.number(),
      amount_fcfa: z.number(),
    })
  ),
});

export const AgentStepLogSchema = z.object({
  agent: z.string(),
  tool: z.string(),
  status: z.string(),
  duration_ms: z.number(),
  detail: z.string(),
});

export type AgentStepLog = z.infer<typeof AgentStepLogSchema>;

export const AnalysisBundleSchema = z.object({
  project_id: z.string(),
  session_id: z.string(),
  provider_used: z.string(),
  model: ProjectModelSchema,
  artifacts: GeneratedArtifactsSchema,
  sql_report: SqlValidationReportSchema,
  estimate: CostEstimateSchema,
  step_logs: z.array(AgentStepLogSchema),
});

export type AnalysisBundle = z.infer<typeof AnalysisBundleSchema>;

export const SyncTargetSchema = z.enum([
  "trello",
  "click_up",
  "git_hub_issues",
  "slack",
  "gmail",
]);

export type SyncTarget = z.infer<typeof SyncTargetSchema>;

export const ConnectorStatusSchema = z.object({
  target: SyncTargetSchema,
  label: z.string(),
  configured: z.boolean(),
  required_env: z.array(z.string()),
});

export type ConnectorStatus = z.infer<typeof ConnectorStatusSchema>;

export const SyncOutcomeSchema = z.object({
  target: SyncTargetSchema,
  mode: z.string(),
  url: z.string().nullable(),
  exported_file: z.string().nullable(),
  detail: z.string(),
});

export type SyncOutcome = z.infer<typeof SyncOutcomeSchema>;

export const ExportSummarySchema = z.object({
  output_dir: z.string(),
  files: z.array(z.string()),
});

export type ExportSummary = z.infer<typeof ExportSummarySchema>;

export const ReadyToCodeFileSchema = z.object({
  path: z.string(),
  description: z.string(),
  language: z.string(),
  content: z.string(),
});

export type ReadyToCodeFile = z.infer<typeof ReadyToCodeFileSchema>;

export const ReadyToCodePackSchema = z.object({
  project_slug: z.string(),
  project_name: z.string(),
  files: z.array(ReadyToCodeFileSchema),
});

export type ReadyToCodePack = z.infer<typeof ReadyToCodePackSchema>;

export const ApiSettingItemSchema = z.object({
  key: z.string(),
  label: z.string(),
  category: z.enum(["llm", "connector"]),
  is_secret: z.boolean(),
  configured: z.boolean(),
  value_preview: z.string(),
  placeholder: z.string(),
});

export type ApiSettingItem = z.infer<typeof ApiSettingItemSchema>;

export const SettingsSnapshotSchema = z.object({
  env_path: z.string(),
  data_dir: z.string(),
  items: z.array(ApiSettingItemSchema),
});

export type SettingsSnapshot = z.infer<typeof SettingsSnapshotSchema>;

export const ProviderTestResultSchema = z.object({
  kind: ProviderKindSchema,
  label: z.string(),
  ok: z.boolean(),
  latency_ms: z.number(),
  detail: z.string(),
});

export type ProviderTestResult = z.infer<typeof ProviderTestResultSchema>;

export const OllamaStatusSchema = z.object({
  reachable: z.boolean(),
  base_url: z.string(),
  configured_model: z.string(),
  installed_models: z.array(z.string()),
  detail: z.string(),
});

export type OllamaStatus = z.infer<typeof OllamaStatusSchema>;

export const GitHubDeviceFlowStartSchema = z.object({
  device_code: z.string(),
  user_code: z.string(),
  verification_uri: z
    .string()
    .url()
    .refine((u) => u.startsWith("https://"), {
      message: "URL HTTPS requise",
    }),
  expires_in: z.number(),
  interval: z.number(),
});

export type GitHubDeviceFlowStart = z.infer<typeof GitHubDeviceFlowStartSchema>;

export const GitHubDevicePollResultSchema = z.object({
  status: z.enum(["pending", "authorized", "expired", "error"]),
  detail: z.string(),
});

export type GitHubDevicePollResult = z.infer<
  typeof GitHubDevicePollResultSchema
>;

export const GitHubRepoChoiceSchema = z.object({
  full_name: z.string(),
  private: z.boolean(),
  default_branch: z.string(),
});

export type GitHubRepoChoice = z.infer<typeof GitHubRepoChoiceSchema>;

export const TrelloLocalOAuthSessionSchema = z.object({
  authorize_url: z
    .string()
    .url()
    .refine((u) => u.startsWith("https://"), {
      message: "URL HTTPS requise",
    }),
  callback_port: z.number(),
});

export type TrelloLocalOAuthSession = z.infer<
  typeof TrelloLocalOAuthSessionSchema
>;

export const RemoteStatusSchema = z.object({
  running: z.boolean(),
  port: z.number(),
  lan_ip: z.string(),
  local_url: z.string(),
  pair_url: z.string(),
  tunnel_url: z.string().nullable(),
  tunnel_active: z.boolean(),
  cloudflared_available: z.boolean(),
  qr_svg: z.string(),
});

export type RemoteStatus = z.infer<typeof RemoteStatusSchema>;

export const StreamEventSchema = z.discriminatedUnion("type", [
  z.object({
    type: z.literal("run_started"),
    run_id: z.string(),
    mode: z.enum(["analyze", "refine"]),
    project_id: z.string().nullable().optional(),
    prompt: z.string(),
    source: z.string(),
    started_at: z.string(),
  }),
  z.object({
    type: z.literal("stage_started"),
    run_id: z.string(),
    agent: z.string(),
    tool: z.string(),
    label: z.string(),
  }),
  z.object({
    type: z.literal("stage_completed"),
    run_id: z.string(),
    step: AgentStepLogSchema,
  }),
  z.object({
    type: z.literal("run_completed"),
    run_id: z.string(),
    bundle: AnalysisBundleSchema,
  }),
  z.object({
    type: z.literal("run_failed"),
    run_id: z.string(),
    message: z.string(),
  }),
]);

export const DiscoveryOptionSchema = z.object({
  label: z.string(),
  recommended: z.boolean().default(false),
  impact: z.string().default(""),
});

export type DiscoveryOption = z.infer<typeof DiscoveryOptionSchema>;

export const DiscoveryQuestionSchema = z.object({
  id: z.string(),
  category: z.string().default("Architecture"),
  question: z.string(),
  multi_select: z.boolean().default(false),
  options: z.array(DiscoveryOptionSchema).default([]),
  allow_custom: z.boolean().default(true),
});

export type DiscoveryQuestion = z.infer<typeof DiscoveryQuestionSchema>;

export const DiscoveryAnswerSchema = z.object({
  question_id: z.string(),
  question: z.string(),
  selected_options: z.array(z.string()).default([]),
  custom_answer: z.string().default(""),
});

export type DiscoveryAnswer = z.infer<typeof DiscoveryAnswerSchema>;

export const DiscoveryRoundSchema = z.object({
  ready_to_build: z.boolean().default(false),
  summary: z.string().default(""),
  detected_complexity: z.string().default("Standard"),
  questions: z.array(DiscoveryQuestionSchema).default([]),
  assumptions: z.array(z.string()).default([]),
});

export type DiscoveryRound = z.infer<typeof DiscoveryRoundSchema>;

export type StreamEvent = z.infer<typeof StreamEventSchema>;

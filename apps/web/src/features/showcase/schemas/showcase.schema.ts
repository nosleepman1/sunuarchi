import { z } from "zod";

export const ShowcaseTabIdSchema = z.enum(["mcd", "sql", "uml", "sprints"]);
export type ShowcaseTabId = z.infer<typeof ShowcaseTabIdSchema>;

export const ShowcaseTaskSchema = z.object({
  code: z.string(),
  title: z.string(),
  priority: z.enum(["P0", "P1", "P2"]),
  hours: z.number().positive(),
});

export const ShowcaseSprintSchema = z.object({
  number: z.number().int().positive(),
  title: z.string(),
  goal: z.string(),
  durationDays: z.number().int().positive(),
  tasks: z.array(ShowcaseTaskSchema).min(1),
});

export const ShowcaseDossierSchema = z.object({
  projectName: z.string(),
  brief: z.string(),
  providerLabel: z.string(),
  latencyMs: z.number().int().positive(),
  entitiesCount: z.number().int().positive(),
  tablesValidated: z.number().int().positive(),
  totalDays: z.number().int().positive(),
  estimateMinFcfa: z.number().int().positive(),
  estimateMaxFcfa: z.number().int().positive(),
  sqlDdl: z.string(),
  umlMermaid: z.string(),
  sprints: z.array(ShowcaseSprintSchema).min(1),
});

export type ShowcaseDossier = z.infer<typeof ShowcaseDossierSchema>;

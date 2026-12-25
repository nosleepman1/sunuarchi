import { z } from "zod";

export const GitHubAssetSchema = z.object({
  name: z.string(),
  browser_download_url: z.string().url(),
  size: z.number().int().nonnegative(),
  download_count: z.number().int().nonnegative().default(0),
});

export const GitHubReleaseSchema = z.object({
  tag_name: z.string(),
  name: z.string().nullable().optional(),
  html_url: z.string().url(),
  published_at: z.string().nullable().optional(),
  body: z.string().nullable().optional(),
  assets: z.array(GitHubAssetSchema).default([]),
});

export const ReleaseSummarySchema = z.object({
  version: z.string(),
  releaseUrl: z.string().url(),
  publishedDate: z.string(),
  windowsInstaller: z
    .object({
      fileName: z.string(),
      downloadUrl: z.string().url(),
      sizeLabel: z.string(),
    })
    .nullable(),
  vscodeExtension: z
    .object({
      fileName: z.string(),
      downloadUrl: z.string().url(),
      sizeLabel: z.string(),
    })
    .nullable(),
  source: z.enum(["github_live", "fallback"]),
});

export type ReleaseSummary = z.infer<typeof ReleaseSummarySchema>;

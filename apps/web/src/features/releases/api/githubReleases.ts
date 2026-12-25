import "server-only";

import {
  GitHubReleaseSchema,
  ReleaseSummarySchema,
  type ReleaseSummary,
} from "@/features/releases/schemas/release.schema";

const GITHUB_RELEASE_API =
  "https://api.github.com/repos/nosleepman1/sunuarchi/releases/latest";

const FALLBACK_RELEASE: ReleaseSummary = {
  version: "v1.0.0",
  releaseUrl: "https://github.com/nosleepman1/sunuarchi/releases/tag/v1.0.0",
  publishedDate: "2026-12-25",
  windowsInstaller: {
    fileName: "SunuArchi_1.0.0_x64-setup.exe",
    downloadUrl:
      "https://github.com/nosleepman1/sunuarchi/releases/download/v1.0.0/SunuArchi_1.0.0_x64-setup.exe",
    sizeLabel: "7,6 Mo",
  },
  vscodeExtension: {
    fileName: "sunuarchi-vscode-1.0.0.vsix",
    downloadUrl:
      "https://github.com/nosleepman1/sunuarchi/releases/download/v1.0.0/sunuarchi-vscode-1.0.0.vsix",
    sizeLabel: "1,5 Mo",
  },
  source: "fallback",
};

function formatMegabytes(bytes: number): string {
  const mb = bytes / (1024 * 1024);
  return `${mb.toFixed(1).replace(".", ",")} Mo`;
}

function formatDate(isoDate: string | null | undefined): string {
  if (!isoDate) return FALLBACK_RELEASE.publishedDate;
  return isoDate.slice(0, 10);
}

export async function getLatestRelease(): Promise<ReleaseSummary> {
  try {
    const response = await fetch(GITHUB_RELEASE_API, {
      headers: {
        Accept: "application/vnd.github+json",
        "User-Agent": "sunuarchi-web-portal",
      },
      cache: "force-cache",
      signal: AbortSignal.timeout(8000),
    });

    if (!response.ok) {
      return FALLBACK_RELEASE;
    }

    const raw: unknown = await response.json();
    const parsed = GitHubReleaseSchema.safeParse(raw);
    if (!parsed.success) {
      return FALLBACK_RELEASE;
    }

    const release = parsed.data;
    const exeAsset = release.assets.find((a) =>
      a.name.toLowerCase().endsWith(".exe")
    );
    const vsixAsset = release.assets.find((a) =>
      a.name.toLowerCase().endsWith(".vsix")
    );

    const summary = ReleaseSummarySchema.safeParse({
      version: release.tag_name,
      releaseUrl: release.html_url,
      publishedDate: formatDate(release.published_at),
      windowsInstaller: exeAsset
        ? {
            fileName: exeAsset.name,
            downloadUrl: exeAsset.browser_download_url,
            sizeLabel: formatMegabytes(exeAsset.size),
          }
        : FALLBACK_RELEASE.windowsInstaller,
      vscodeExtension: vsixAsset
        ? {
            fileName: vsixAsset.name,
            downloadUrl: vsixAsset.browser_download_url,
            sizeLabel: formatMegabytes(vsixAsset.size),
          }
        : FALLBACK_RELEASE.vscodeExtension,
      source: "github_live",
    });

    return summary.success ? summary.data : FALLBACK_RELEASE;
  } catch {
    return FALLBACK_RELEASE;
  }
}

import { ArrowDownToLine, Code2, Cpu, ExternalLink, Terminal } from "lucide-react";

import type { ReleaseSummary } from "@/features/releases/schemas/release.schema";
import { CopyButton } from "@/shared/components/CopyButton";

interface DownloadMatrixProps {
  readonly release: ReleaseSummary;
}

const MCP_SNIPPET = `{
  "mcpServers": {
    "sunuarchi": {
      "command": "sunuarchi-mcp.exe",
      "args": []
    }
  }
}`;

export function DownloadMatrix({ release }: DownloadMatrixProps) {
  const installerUrl =
    release.windowsInstaller?.downloadUrl ?? release.releaseUrl;
  const vsixUrl = release.vscodeExtension?.downloadUrl ?? release.releaseUrl;

  return (
    <div className="space-y-4">
      <article className="flex flex-col justify-between gap-6 rounded-2xl border border-[var(--border)] bg-[var(--bg-subtle)]/70 p-6 sm:p-8 md:flex-row md:items-center">
        <div className="max-w-2xl">
          <div className="flex items-center gap-2.5">
            <Cpu className="h-5 w-5 text-[var(--ink)]" strokeWidth={1.6} />
            <h2 className="font-display text-xl font-semibold tracking-[-0.02em] text-[var(--ink)]">
              SunuArchi Desktop pour Windows (x64)
            </h2>
          </div>
          <p className="mt-2 text-sm leading-relaxed text-[var(--ink-secondary)]">
            Installateur NSIS autonome embarquant le moteur Rust, SQLite
            in-process, l&apos;assistant de configuration guidé et les connecteurs
            OAuth 1-clic. Zéro dépendance externe requise.
          </p>
          <p className="mt-2.5 font-mono text-xs text-[var(--ink-muted)] tabular-nums">
            {release.windowsInstaller?.fileName ?? "SunuArchi-setup.exe"} ·{" "}
            {release.windowsInstaller?.sizeLabel ?? "7,3 Mo"} · Windows 10/11
          </p>
        </div>

        <a
          href={installerUrl}
          className="inline-flex h-11 shrink-0 items-center justify-center gap-2 rounded-full bg-[var(--btn-primary-bg)] px-6 text-sm font-medium text-[var(--btn-primary-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--btn-primary-hover)] active:scale-[0.97]"
        >
          <ArrowDownToLine className="h-4 w-4" strokeWidth={1.75} />
          <span>Télécharger .exe ({release.version})</span>
        </a>
      </article>

      <article className="flex flex-col justify-between gap-6 rounded-2xl border border-[var(--border)] bg-[var(--bg-elevated)] p-6 sm:p-8 md:flex-row md:items-center">
        <div className="max-w-2xl">
          <div className="flex items-center gap-2.5">
            <Code2 className="h-5 w-5 text-[var(--ink)]" strokeWidth={1.6} />
            <h2 className="font-display text-xl font-semibold tracking-[-0.02em] text-[var(--ink)]">
              Extension VS Code (.vsix)
            </h2>
          </div>
          <p className="mt-2 text-sm leading-relaxed text-[var(--ink-secondary)]">
            Générez votre dossier d&apos;architecture et écrivez directement{" "}
            <code className="font-mono text-xs">schema.sql</code>,{" "}
            <code className="font-mono text-xs">mcd.svg</code> et{" "}
            <code className="font-mono text-xs">sprints.md</code> dans votre
            workspace actif.
          </p>
          <p className="mt-2.5 font-mono text-xs text-[var(--ink-muted)] tabular-nums">
            {release.vscodeExtension?.fileName ?? "sunuarchi-vscode.vsix"} ·{" "}
            {release.vscodeExtension?.sizeLabel ?? "1,5 Mo"} · VS Code &ge; 1.90
          </p>
        </div>

        <a
          href={vsixUrl}
          className="inline-flex h-11 shrink-0 items-center justify-center gap-2 rounded-full bg-[var(--bg-pill)] px-5 text-sm font-medium text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-pill-hover)] active:scale-[0.97]"
        >
          <ArrowDownToLine className="h-4 w-4" strokeWidth={1.6} />
          <span>Télécharger .vsix</span>
        </a>
      </article>

      <article className="rounded-2xl border border-[var(--border)] bg-[var(--bg-elevated)] p-6 sm:p-8">
        <div className="flex flex-col justify-between gap-4 md:flex-row md:items-start">
          <div className="max-w-2xl">
            <div className="flex items-center gap-2.5">
              <Terminal className="h-5 w-5 text-[var(--ink)]" strokeWidth={1.6} />
              <h2 className="font-display text-xl font-semibold tracking-[-0.02em] text-[var(--ink)]">
                Serveur MCP natif (Claude Code, Cursor, Antigravity)
              </h2>
            </div>
            <p className="mt-2 text-sm leading-relaxed text-[var(--ink-secondary)]">
              Expose les outils d&apos;architecture et la validation SQLite en
              JSON-RPC 2.0 sur <code className="font-mono text-xs">stdio</code>{" "}
              avec lecture automatique de votre configuration locale.
            </p>
          </div>

          <a
            href={release.releaseUrl}
            target="_blank"
            rel="noreferrer"
            className="inline-flex h-10 shrink-0 items-center gap-2 rounded-full border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-4 text-xs font-medium text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-pill)] active:scale-[0.97]"
          >
            <span>Notes de version</span>
            <ExternalLink className="h-3.5 w-3.5" strokeWidth={1.6} />
          </a>
        </div>

        <div className="mt-5 overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-code)] text-[var(--ink-code)]">
          <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg-chrome)] px-4 py-2.5">
            <span className="font-mono text-[11px] text-[var(--ink-muted)]">
              mcp_config.json
            </span>
            <CopyButton value={MCP_SNIPPET} />
          </div>
          <pre className="overflow-x-auto p-4 font-mono text-xs leading-relaxed text-[var(--ink-code)]">
            {MCP_SNIPPET}
          </pre>
        </div>
      </article>
    </div>
  );
}

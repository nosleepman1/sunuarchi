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
    <div className="divide-y divide-[var(--border)] border-y border-[var(--border)]">
      {/* 01 — Desktop App Windows */}
      <article className="grid grid-cols-1 gap-6 py-8 md:grid-cols-12 md:items-center">
        <div className="md:col-span-2">
          <span className="font-mono text-xs text-[var(--ink-muted)] tabular-nums">
            01 · DESKTOP
          </span>
        </div>
        <div className="md:col-span-6">
          <div className="flex items-center gap-2.5">
            <Cpu className="h-4 w-4 text-[var(--ink)]" strokeWidth={1.5} />
            <h2 className="text-lg font-semibold tracking-tight text-[var(--ink)]">
              SunuArchi Desktop pour Windows (x64)
            </h2>
          </div>
          <p className="mt-1.5 text-sm leading-relaxed text-[var(--ink-secondary)]">
            Installateur NSIS autonome embarquant le moteur Rust, SQLite
            in-process, l&apos;assistant de configuration guidé et les connecteurs
            OAuth 1-clic. Zéro dépendance externe requise.
          </p>
          <p className="mt-2 font-mono text-[11px] text-[var(--ink-muted)] tabular-nums">
            {release.windowsInstaller?.fileName ?? "SunuArchi-setup.exe"} ·{" "}
            {release.windowsInstaller?.sizeLabel ?? "7,3 Mo"} · Windows 10/11
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-3 md:col-span-4 md:justify-end">
          <a
            href={installerUrl}
            className="inline-flex h-10 items-center gap-2 rounded-[3px] bg-[var(--accent)] px-4 text-xs font-semibold text-[var(--accent-ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--accent-hover)] active:scale-[0.97]"
          >
            <ArrowDownToLine className="h-4 w-4" strokeWidth={1.75} />
            <span>Télécharger .exe ({release.version})</span>
          </a>
        </div>
      </article>

      {/* 02 — Extension VS Code */}
      <article className="grid grid-cols-1 gap-6 py-8 md:grid-cols-12 md:items-center">
        <div className="md:col-span-2">
          <span className="font-mono text-xs text-[var(--ink-muted)] tabular-nums">
            02 · ÉDITEUR
          </span>
        </div>
        <div className="md:col-span-6">
          <div className="flex items-center gap-2.5">
            <Code2 className="h-4 w-4 text-[var(--ink)]" strokeWidth={1.5} />
            <h2 className="text-lg font-semibold tracking-tight text-[var(--ink)]">
              Extension VS Code (.vsix)
            </h2>
          </div>
          <p className="mt-1.5 text-sm leading-relaxed text-[var(--ink-secondary)]">
            Générez votre dossier d&apos;architecture et écrivez directement les
            fichiers <code className="font-mono text-xs">schema.sql</code>,{" "}
            <code className="font-mono text-xs">mcd.svg</code> et{" "}
            <code className="font-mono text-xs">sprints.md</code> dans votre
            workspace actif.
          </p>
          <p className="mt-2 font-mono text-[11px] text-[var(--ink-muted)] tabular-nums">
            {release.vscodeExtension?.fileName ?? "sunuarchi-vscode.vsix"} ·{" "}
            {release.vscodeExtension?.sizeLabel ?? "1,5 Mo"} · VS Code &ge; 1.90
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-3 md:col-span-4 md:justify-end">
          <a
            href={vsixUrl}
            className="inline-flex h-10 items-center gap-2 rounded-[3px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-4 text-xs font-semibold text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-subtle)] active:scale-[0.97]"
          >
            <ArrowDownToLine className="h-4 w-4" strokeWidth={1.5} />
            <span>Télécharger .vsix</span>
          </a>
        </div>
      </article>

      {/* 03 — Serveur MCP Stdio */}
      <article className="grid grid-cols-1 gap-6 py-8 md:grid-cols-12 md:items-start">
        <div className="md:col-span-2">
          <span className="font-mono text-xs text-[var(--ink-muted)] tabular-nums">
            03 · MCP STDIO
          </span>
        </div>
        <div className="md:col-span-6">
          <div className="flex items-center gap-2.5">
            <Terminal className="h-4 w-4 text-[var(--ink)]" strokeWidth={1.5} />
            <h2 className="text-lg font-semibold tracking-tight text-[var(--ink)]">
              Serveur MCP natif (Claude Code, Cursor, Antigravity)
            </h2>
          </div>
          <p className="mt-1.5 text-sm leading-relaxed text-[var(--ink-secondary)]">
            Expose les 4 outils d&apos;architecture et la validation SQLite en JSON-RPC
            2.0 sur <code className="font-mono text-xs">stdio</code>. Charge
            automatiquement la configuration locale depuis{" "}
            <code className="font-mono text-xs">%LOCALAPPDATA%</code>.
          </p>
          <div className="mt-4 overflow-hidden rounded-[3px] border border-[var(--border-strong)] bg-[var(--bg-ink)] text-[var(--ink-on-dark)]">
            <div className="flex items-center justify-between border-b border-[var(--border-dark)] px-3.5 py-2">
              <span className="font-mono text-[11px] text-[var(--ink-on-dark-muted)]">
                mcp_config.json
              </span>
              <CopyButton value={MCP_SNIPPET} inverted />
            </div>
            <pre className="overflow-x-auto p-3.5 font-mono text-xs leading-relaxed">
              {MCP_SNIPPET}
            </pre>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-3 md:col-span-4 md:justify-end">
          <a
            href={release.releaseUrl}
            target="_blank"
            rel="noreferrer"
            className="inline-flex h-10 items-center gap-2 rounded-[3px] border border-[var(--border-strong)] bg-[var(--bg-elevated)] px-4 text-xs font-semibold text-[var(--ink)] transition-[transform,background-color] duration-150 ease-out hover:bg-[var(--bg-subtle)] active:scale-[0.97]"
          >
            <span>Notes de version</span>
            <ExternalLink className="h-3.5 w-3.5" strokeWidth={1.5} />
          </a>
        </div>
      </article>
    </div>
  );
}

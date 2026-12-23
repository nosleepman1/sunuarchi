import * as path from "node:path";
import * as vscode from "vscode";

import {
  analyzeNeed,
  checkHealth,
  syncConnectors,
  type AnalysisBundle,
  type SyncTarget,
} from "./client";
import { writeBundleToWorkspace } from "./writer";

let lastBundle: AnalysisBundle | null = null;

function getServerUrl(): string {
  return vscode.workspace
    .getConfiguration("sunuarchi")
    .get<string>("serverUrl", "http://127.0.0.1:8000");
}

function showMcdPreview(bundle: AnalysisBundle): void {
  const panel = vscode.window.createWebviewPanel(
    "sunuarchiMcd",
    `SunuArchi MCD — ${bundle.model.name}`,
    vscode.ViewColumn.Beside,
    { enableScripts: false }
  );

  panel.webview.html = `<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8" />
  <style>
    body { font-family: Segoe UI, sans-serif; margin: 16px; background: #ffffff; color: #111827; }
    h2 { margin: 0 0 6px 0; font-size: 16px; }
    p { margin: 0 0 12px 0; font-size: 12px; color: #4b5563; }
    .svg-box { border: 1px solid #e4e0d6; padding: 12px; overflow: auto; }
  </style>
</head>
<body>
  <h2>${escapeHtml(bundle.model.name)}</h2>
  <p>${escapeHtml(bundle.model.summary)} — SQLite : ${bundle.sql_report.tables_created.length} tables validées · ${bundle.estimate.min_fcfa.toLocaleString("fr-FR")} – ${bundle.estimate.max_fcfa.toLocaleString("fr-FR")} FCFA</p>
  <div class="svg-box">${bundle.artifacts.merise_mcd_svg}</div>
</body>
</html>`;
}

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export function activate(context: vscode.ExtensionContext): void {
  const healthCmd = vscode.commands.registerCommand(
    "sunuarchi.health",
    async () => {
      try {
        const res = await checkHealth(getServerUrl());
        const activeLlms = res.providers
          .filter((p) => p.configured)
          .map((p) => p.label)
          .join(", ");
        const liveConns = res.connectors
          .filter((c) => c.configured)
          .map((c) => c.label)
          .join(", ");
        vscode.window.showInformationMessage(
          `SunuArchi actif · LLMs : ${activeLlms || "aucun"} · Connecteurs Live : ${liveConns || "Dry-Run"}`
        );
      } catch (err) {
        vscode.window.showErrorMessage(
          `Serveur SunuArchi inaccessible (${getServerUrl()}) : ${err instanceof Error ? err.message : String(err)}`
        );
      }
    }
  );

  const analyzeCmd = vscode.commands.registerCommand(
    "sunuarchi.analyze",
    async () => {
      const need = await vscode.window.showInputBox({
        title: "SunuArchi — Analyse Génie Logiciel",
        prompt:
          "Décrivez le projet à concevoir (ex. gestion boutique avec crédit client et Wave)",
        ignoreFocusOut: true,
      });
      if (!need || need.trim().length < 8) {
        return;
      }

      await vscode.window.withProgress(
        {
          location: vscode.ProgressLocation.Notification,
          title: "SunuArchi : exécution des 4 agents IA...",
          cancellable: false,
        },
        async () => {
          try {
            const bundle = await analyzeNeed(getServerUrl(), need.trim());
            lastBundle = bundle;

            const folder = vscode.workspace.workspaceFolders?.[0];
            if (folder) {
              const written = writeBundleToWorkspace(
                folder.uri.fsPath,
                bundle
              );
              const sqlDoc = await vscode.workspace.openTextDocument(
                path.join(written.outputDir, "schema.sql")
              );
              await vscode.window.showTextDocument(sqlDoc, vscode.ViewColumn.One);
              vscode.window.showInformationMessage(
                `SunuArchi : ${written.files.length} fichiers générés dans ${written.outputDir}`
              );
            } else {
              vscode.window.showInformationMessage(
                `SunuArchi : ${bundle.model.name} analysé (${bundle.sql_report.tables_created.length} tables SQLite validées).`
              );
            }
            showMcdPreview(bundle);
          } catch (err) {
            vscode.window.showErrorMessage(
              `Erreur SunuArchi : ${err instanceof Error ? err.message : String(err)}`
            );
          }
        }
      );
    }
  );

  const syncCmd = vscode.commands.registerCommand(
    "sunuarchi.sync",
    async () => {
      if (!lastBundle) {
        vscode.window.showWarningMessage(
          "Lancez d'abord « SunuArchi : Analyser un besoin GL » avant de synchroniser."
        );
        return;
      }

      const picks = await vscode.window.showQuickPick<
        vscode.QuickPickItem & { target: SyncTarget }
      >(
        [
          { label: "Trello", description: "Boards, Sprints & Cartes", target: "trello", picked: true },
          { label: "ClickUp", description: "Liste de tâches & estimations", target: "click_up", picked: true },
          { label: "GitHub Issues", description: "Milestones & Tickets", target: "git_hub_issues", picked: true },
          { label: "Slack", description: "Notification Block Kit", target: "slack", picked: true },
          { label: "Gmail", description: "Dossier HTML + 4 pièces jointes", target: "gmail", picked: true },
        ],
        {
          canPickMany: true,
          title: `Confirmer la synchronisation (Human-in-the-Loop) — ${lastBundle.model.name}`,
        }
      );

      if (!picks || picks.length === 0) {
        return;
      }

      const targets = picks.map((p) => p.target);
      let recipient: string | null = null;
      if (targets.includes("gmail")) {
        const email = await vscode.window.showInputBox({
          prompt: "Destinataire Gmail (optionnel — laisser vide pour GMAIL_USER)",
          ignoreFocusOut: true,
        });
        recipient = email?.trim() ? email.trim() : null;
      }

      try {
        const outcomes = await syncConnectors(
          getServerUrl(),
          lastBundle,
          targets,
          recipient
        );
        const summary = outcomes
          .map((o) => `${o.target}: ${o.mode}`)
          .join(" · ");
        vscode.window.showInformationMessage(`Synchronisation terminée — ${summary}`);
      } catch (err) {
        vscode.window.showErrorMessage(
          `Erreur de synchronisation : ${err instanceof Error ? err.message : String(err)}`
        );
      }
    }
  );

  context.subscriptions.push(healthCmd, analyzeCmd, syncCmd);
}

export function deactivate(): void {
  lastBundle = null;
}

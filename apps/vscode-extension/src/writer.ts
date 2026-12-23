import * as fs from "node:fs";
import * as path from "node:path";

import type { AnalysisBundle } from "./client";

function slugify(name: string): string {
  const cleaned = name
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
  return cleaned.length > 0 ? cleaned.slice(0, 64) : "projet_sunuarchi";
}

function buildProjectSummaryMarkdown(bundle: AnalysisBundle): string {
  const sprintsMd = bundle.model.sprints
    .map((s) => {
      const tasks = s.tasks
        .map(
          (t) =>
            `- **[${t.priority}] ${t.title}** (${t.hours}h · ${t.role}) — ${t.user_story}`
        )
        .join("\n");
      return `### Sprint ${s.number} — ${s.goal}\n${tasks}`;
    })
    .join("\n\n");

  return [
    `# ${bundle.model.name}`,
    "",
    bundle.model.summary,
    "",
    `- **Fournisseur LLM :** ${bundle.provider_used}`,
    `- **Validation SQLite :** ${bundle.sql_report.valid ? "Validé (0 erreur)" : "À vérifier"} (${bundle.sql_report.tables_created.length} tables)`,
    `- **Estimation Dakar :** ${bundle.estimate.total_hours} h (~${bundle.estimate.total_days} j) · ${bundle.estimate.min_fcfa.toLocaleString("fr-FR")} – ${bundle.estimate.max_fcfa.toLocaleString("fr-FR")} FCFA`,
    "",
    "## Plan de Sprints",
    "",
    sprintsMd,
    "",
  ].join("\n");
}

export function writeBundleToWorkspace(
  workspaceRoot: string,
  bundle: AnalysisBundle
): { outputDir: string; files: string[] } {
  const slug = slugify(bundle.model.name);
  const outputDir = path.join(workspaceRoot, "sunuarchi-output", slug);
  fs.mkdirSync(outputDir, { recursive: true });

  const entries: ReadonlyArray<readonly [string, string]> = [
    ["README_PROJET.md", buildProjectSummaryMarkdown(bundle)],
    ["schema.sql", bundle.artifacts.sql_ddl],
    ["seed.sql", bundle.artifacts.sql_seed],
    ["mcd_merise.svg", bundle.artifacts.merise_mcd_svg],
    ["uml_classes.mmd", bundle.artifacts.mermaid_class],
    ["mld_er.mmd", bundle.artifacts.mermaid_er],
    ["uml_sequence.mmd", bundle.artifacts.mermaid_sequence],
    ["uml_activity.mmd", bundle.artifacts.mermaid_activity],
    ["architecture.puml", bundle.artifacts.plantuml],
    ["project.mdj", bundle.artifacts.staruml_mdj],
  ];

  const files: string[] = [];
  for (const [filename, content] of entries) {
    fs.writeFileSync(path.join(outputDir, filename), content, "utf8");
    files.push(filename);
  }
  return { outputDir, files };
}

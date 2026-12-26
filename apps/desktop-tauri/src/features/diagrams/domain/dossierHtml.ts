import type { AnalysisBundle } from "../../../shared/schemas/sunuarchi";

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function sanitizeFilename(name: string): string {
  const cleaned = name
    .toLowerCase()
    .replace(/[\\/:*?"<>|]+/g, "")
    .replace(/\s+/g, "_")
    .replace(/^_+|_+$/g, "");
  return cleaned.length > 0 ? cleaned.slice(0, 64) : "sunuarchi";
}

/**
 * Construit un dossier d'architecture HTML noir & blanc prêt à imprimer ou enregistrer en PDF
 * depuis la fenêtre native (contient fiche projet, MCD Merise SVG vectoriel, SQLite validé,
 * endpoints REST, sprints Agile et chiffrage déterministe FCFA).
 */
export function buildPrintableDossierHtml(bundle: AnalysisBundle): string {
  const { model, artifacts, sql_report, estimate } = bundle;

  const entitiesRows = model.entities
    .map(
      (e) =>
        `<tr><td><strong>${escapeHtml(e.name)}</strong></td><td>${escapeHtml(
          e.attributes.map((a) => `${a.name}: ${a.data_type}`).join(", ")
        )}</td></tr>`
    )
    .join("");

  const sprintBlocks = model.sprints
    .map(
      (s) => `
      <div class="sprint">
        <h3>Sprint ${s.number} — ${escapeHtml(s.goal)}</h3>
        <table>
          <thead><tr><th>Priorité</th><th>Tâche</th><th>Rôle</th><th class="num">Charge</th></tr></thead>
          <tbody>
            ${s.tasks
              .map(
                (t) =>
                  `<tr><td><code>${escapeHtml(t.priority)}</code></td><td><strong>${escapeHtml(t.title)}</strong><div class="muted">${escapeHtml(t.user_story)}</div></td><td>${escapeHtml(t.role)}</td><td class="num">${t.hours} h</td></tr>`
              )
              .join("")}
          </tbody>
        </table>
      </div>`
    )
    .join("");

  const endpointRows = model.api_endpoints
    .map(
      (ep) =>
        `<tr><td><code>${escapeHtml(ep.method)}</code></td><td><code>${escapeHtml(ep.path)}</code></td><td>${escapeHtml(ep.summary)}</td></tr>`
    )
    .join("");

  const techSectionHtml = model.tech_architecture
    ? (() => {
        const ta = model.tech_architecture;
        const layerRows = ta.layers
          .map(
            (l) =>
              `<tr><td><strong>${escapeHtml(l.layer)}</strong></td><td><code>${escapeHtml(l.technology)}</code></td><td>${escapeHtml(l.justification || l.purpose)}</td><td>${escapeHtml(l.rejected_alternative)}</td></tr>`
          )
          .join("");
        const adrRows = ta.adrs
          .map(
            (a) =>
              `<li><strong>${escapeHtml(a.id)} — ${escapeHtml(a.title)} :</strong> ${escapeHtml(a.decision)} <span class="muted">(${escapeHtml(a.rationale)})</span></li>`
          )
          .join("");
        const hostingRows = ta.hosting_estimates
          .map(
            (h) =>
              `<tr><td><strong>${escapeHtml(h.environment)}</strong></td><td>${escapeHtml(h.provider_stack)}</td><td class="num">${escapeHtml(h.monthly_fcfa || h.monthly_usd)}</td></tr>`
          )
          .join("");
        return `
        <h2>6. Architecture Technique, Stack &amp; Infrastructure</h2>
        <p><strong>Style retenu :</strong> ${escapeHtml(ta.architecture_style)} (${escapeHtml(ta.code_organization)})</p>
        <p class="muted">${escapeHtml(ta.architecture_rationale)}</p>
        <table>
          <thead><tr><th>Couche</th><th>Technologie</th><th>Justification</th><th>Alternative écartée</th></tr></thead>
          <tbody>${layerRows}</tbody>
        </table>
        <p><strong>Stratégie de cache :</strong> ${escapeHtml(ta.caching_strategy)}</p>
        ${adrRows ? `<h3>Architecture Decision Records (ADR)</h3><ul>${adrRows}</ul>` : ""}
        ${hostingRows ? `<h3>Hébergement mensuel estimé</h3><table><thead><tr><th>Palier</th><th>Stack Cloud / VPS</th><th class="num">Coût mensuel</th></tr></thead><tbody>${hostingRows}</tbody></table>` : ""}`;
      })()
    : "";

  return `<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8" />
  <title>Dossier d'Architecture — ${escapeHtml(model.name)}</title>
  <style>
    @page { margin: 18mm; }
    * { box-sizing: border-box; }
    body { font-family: "Segoe UI", system-ui, sans-serif; color: #111; background: #fff; margin: 0 auto; max-width: 920px; padding: 24px; line-height: 1.5; font-size: 13px; }
    header { border-bottom: 1.5px solid #111; padding-bottom: 14px; margin-bottom: 20px; }
    .eyebrow { font-family: Consolas, monospace; font-size: 11px; letter-spacing: 0.08em; text-transform: uppercase; color: #555; }
    h1 { margin: 6px 0; font-size: 26px; letter-spacing: -0.02em; }
    h2 { margin: 26px 0 10px; font-size: 16px; border-bottom: 1px solid #d4d4d8; padding-bottom: 4px; page-break-after: avoid; }
    h3 { margin: 14px 0 6px; font-size: 13.5px; }
    .muted { color: #52525b; font-size: 12px; }
    .kpi-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; margin: 14px 0 20px; border-top: 1px solid #d4d4d8; border-bottom: 1px solid #d4d4d8; padding: 12px 0; }
    .kpi-label { font-size: 10px; text-transform: uppercase; letter-spacing: 0.06em; color: #555; font-family: Consolas, monospace; }
    .kpi-val { font-size: 16px; font-weight: 700; margin-top: 2px; font-variant-numeric: tabular-nums; }
    table { width: 100%; border-collapse: collapse; margin: 8px 0 14px; font-size: 12px; }
    th, td { text-align: left; padding: 6px 8px; border-bottom: 1px solid #e4e4e7; vertical-align: top; }
    th { border-top: 1px solid #111; border-bottom: 1px solid #111; font-weight: 600; }
    .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
    .svg-frame { border: 1px solid #d4d4d8; padding: 12px; overflow: hidden; }
    .svg-frame img { max-width: 100%; height: auto; display: block; margin: 0 auto; }
    pre { border: 1px solid #d4d4d8; padding: 12px; font-family: Consolas, monospace; font-size: 11px; overflow-x: auto; white-space: pre-wrap; word-break: break-word; }
    .print-bar { display: flex; justify-content: flex-end; margin-bottom: 14px; }
    .print-btn { border: 1px solid #111; background: #111; color: #fff; padding: 7px 14px; font-size: 12px; font-weight: 600; cursor: pointer; border-radius: 6px; }
    @media print { .print-bar { display: none; } body { padding: 0; } }
  </style>
</head>
<body>
  <div class="print-bar">
    <button class="print-btn" onclick="window.print()">Imprimer / Enregistrer en PDF</button>
  </div>
  <header>
    <div class="eyebrow">SunuArchi · Dossier d'Architecture Logicielle</div>
    <h1>${escapeHtml(model.name)}</h1>
    <p class="muted">${escapeHtml(model.summary)}</p>
  </header>

  <div class="kpi-grid">
    <div><div class="kpi-label">Entités</div><div class="kpi-val">${model.entities.length}</div></div>
    <div><div class="kpi-label">Sandbox SQLite</div><div class="kpi-val">${sql_report.valid ? "Validé (0 erreur)" : "À corriger"}</div></div>
    <div><div class="kpi-label">Charge estimée</div><div class="kpi-val">${estimate.total_hours} h (~${estimate.total_days} j)</div></div>
    <div><div class="kpi-label">Budget Dakar</div><div class="kpi-val">${estimate.min_fcfa.toLocaleString("fr-FR")} – ${estimate.max_fcfa.toLocaleString("fr-FR")} FCFA</div></div>
  </div>

  <h2>1. Modèle Conceptuel de Données (MCD Merise)</h2>
  <div class="svg-frame"><img src="data:image/svg+xml;charset=utf-8,${encodeURIComponent(artifacts.merise_mcd_svg)}" alt="Schéma MCD Merise — ${escapeHtml(model.name)}" /></div>

  <h2>2. Dictionnaire des Entités</h2>
  <table>
    <thead><tr><th>Entité</th><th>Attributs</th></tr></thead>
    <tbody>${entitiesRows}</tbody>
  </table>

  <h2>3. Script SQLite Validé (DDL)</h2>
  <pre>${escapeHtml(artifacts.sql_ddl)}</pre>

  ${
    model.api_endpoints.length > 0
      ? `<h2>4. Endpoints API REST</h2><table><thead><tr><th>Méthode</th><th>Route</th><th>Description</th></tr></thead><tbody>${endpointRows}</tbody></table>`
      : ""
  }

  <h2>5. Plan de Sprints Agile</h2>
  ${sprintBlocks}
  ${techSectionHtml}
</body>
</html>`;
}

export function openPrintableArchitectureDossier(bundle: AnalysisBundle): void {
  const html = buildPrintableDossierHtml(bundle);
  const blob = new Blob([html], { type: "text/html;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const win = window.open("", "_blank");
  if (win) {
    win.opener = null;
    win.location.href = url;
  } else {
    const a = document.createElement("a");
    a.href = url;
    a.download = `${sanitizeFilename(bundle.model.name)}_dossier.html`;
    a.click();
  }
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

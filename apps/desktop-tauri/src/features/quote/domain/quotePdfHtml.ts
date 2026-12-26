import type { AnalysisBundle } from "../../../shared/schemas/sunuarchi";

export type QuoteCurrency = "FCFA" | "EUR" | "USD";
export type QuoteAccentPreset = "obsidian" | "indigo" | "emerald";

export interface CommercialQuoteConfig {
  quoteNumber: string;
  issueDate: string;
  validDays: number;
  issuerName: string;
  issuerSubtitle: string;
  issuerAddress: string;
  issuerEmail: string;
  issuerPhone: string;
  issuerTaxId: string;
  clientName: string;
  clientCompany: string;
  clientEmail: string;
  clientAddress: string;
  currency: QuoteCurrency;
  hourlyRateFcfa: number;
  discountPercent: number;
  applyVat: boolean;
  vatRatePercent: number;
  paymentTerms: string;
  accent: QuoteAccentPreset;
  includeTechnicalAnnex: boolean;
}

const ACCENT_HEX: Record<QuoteAccentPreset, string> = {
  obsidian: "#111111",
  indigo: "#3730A3",
  emerald: "#0F766E",
};

const CURRENCY_RATE_FROM_FCFA: Record<QuoteCurrency, number> = {
  FCFA: 1,
  EUR: 1 / 655.957,
  USD: 1 / 605,
};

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
  return cleaned.length > 0 ? cleaned.slice(0, 64) : "devis_sunuarchi";
}

export function formatMoney(amountFcfa: number, currency: QuoteCurrency): string {
  const converted = amountFcfa * CURRENCY_RATE_FROM_FCFA[currency];
  if (currency === "FCFA") {
    return `${Math.round(converted).toLocaleString("fr-FR")} FCFA`;
  }
  const symbol = currency === "EUR" ? "€" : "$";
  return `${converted.toLocaleString("fr-FR", {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  })} ${symbol}`;
}

export function createDefaultQuoteConfig(bundle: AnalysisBundle): CommercialQuoteConfig {
  const today = new Date();
  const y = today.getFullYear();
  const m = String(today.getMonth() + 1).padStart(2, "0");
  const d = String(today.getDate()).padStart(2, "0");
  const shortId = bundle.project_id.replace(/[^a-zA-Z0-9]/g, "").slice(0, 4).toUpperCase() || "0001";

  let savedIssuer: Partial<CommercialQuoteConfig> = {};
  try {
    const raw = window.localStorage.getItem("sunuarchi_quote_issuer_v1");
    if (raw) {
      savedIssuer = JSON.parse(raw) as Partial<CommercialQuoteConfig>;
    }
  } catch {
    // Ignore storage issues
  }

  return {
    quoteNumber: `DEV-${y}${m}-${shortId}`,
    issueDate: `${d}/${m}/${y}`,
    validDays: 30,
    issuerName: savedIssuer.issuerName ?? "Studio Ingénierie Logicielle",
    issuerSubtitle: savedIssuer.issuerSubtitle ?? "Architecture & Développement Fullstack",
    issuerAddress: savedIssuer.issuerAddress ?? "Dakar, Sénégal",
    issuerEmail: savedIssuer.issuerEmail ?? "contact@studio.sn",
    issuerPhone: savedIssuer.issuerPhone ?? "+221 77 000 00 00",
    issuerTaxId: savedIssuer.issuerTaxId ?? "",
    clientName: "Direction Projet",
    clientCompany: bundle.model.name,
    clientEmail: "",
    clientAddress: "Dakar, Sénégal",
    currency: "FCFA",
    hourlyRateFcfa: 12_500,
    discountPercent: 0,
    applyVat: false,
    vatRatePercent: 18,
    paymentTerms: "40 % à la commande · 30 % à la recette intermédiaire · 30 % à la mise en production",
    accent: "obsidian",
    includeTechnicalAnnex: true,
  };
}

/**
 * Construit un **Devis Commercial & Proposition Technique** au format A4 éditorial suisse
 * (inspiration agence haut de gamme / Canva Pro minimaliste, zéro AI slop) prêt pour
 * impression vectorielle PDF native (`window.print()`).
 */
export function buildCommercialQuoteHtml(
  bundle: AnalysisBundle,
  config: CommercialQuoteConfig
): string {
  const { model, estimate } = bundle;
  const accent = ACCENT_HEX[config.accent];
  const hourly = Math.max(1000, config.hourlyRateFcfa);

  const lines = estimate.breakdown.map((line, index) => {
    const lineFcfa = line.hours * hourly;
    const days = Math.max(0.5, Math.round((line.hours / 7) * 2) / 2);
    return {
      code: `LOT-${String(index + 1).padStart(2, "0")}`,
      label: line.label,
      hours: line.hours,
      days,
      amountFcfa: lineFcfa,
    };
  });

  const subtotalFcfa = lines.reduce((sum, l) => sum + l.amountFcfa, 0);
  const discountFcfa = subtotalFcfa * (Math.min(Math.max(config.discountPercent, 0), 50) / 100);
  const netHtFcfa = subtotalFcfa - discountFcfa;
  const vatFcfa = config.applyVat ? netHtFcfa * (config.vatRatePercent / 100) : 0;
  const totalTtcFcfa = netHtFcfa + vatFcfa;
  const totalHours = lines.reduce((sum, l) => sum + l.hours, 0);
  const totalDays = Math.ceil(totalHours / 7);
  const totalTickets = model.sprints.reduce((sum, s) => sum + s.tasks.length, 0);

  const lotRowsHtml = lines
    .map(
      (l) => `
      <tr>
        <td class="mono code-col">${escapeHtml(l.code)}</td>
        <td>
          <div class="lot-title">${escapeHtml(l.label)}</div>
        </td>
        <td class="num mono">${l.hours} h <span class="muted">(${l.days} j)</span></td>
        <td class="num mono">${escapeHtml(formatMoney(hourly, config.currency))}/h</td>
        <td class="num mono strong">${escapeHtml(formatMoney(l.amountFcfa, config.currency))}</td>
      </tr>`
    )
    .join("");

  const sprintSummaryHtml = model.sprints
    .map((s) => {
      const sh = s.tasks.reduce((sum, t) => sum + t.hours, 0);
      const sd = Math.ceil(sh / 7);
      const keyDeliverables = s.tasks
        .slice(0, 4)
        .map((t) => escapeHtml(t.title))
        .join(" · ");
      return `
      <tr>
        <td class="mono strong">Sprint ${s.number}</td>
        <td>
          <div class="lot-title">${escapeHtml(s.goal)}</div>
          <div class="muted small">${keyDeliverables}${s.tasks.length > 4 ? ` (+${s.tasks.length - 4} tickets)` : ""}</div>
        </td>
        <td class="num mono">${s.tasks.length}</td>
        <td class="num mono">${sh} h (~${sd} j)</td>
      </tr>`;
    })
    .join("");

  const teamRowsHtml =
    model.team_members.length > 0
      ? (() => {
          const hoursByEmail = new Map<string, { count: number; hours: number }>();
          for (const sp of model.sprints) {
            for (const t of sp.tasks) {
              const em = t.assignee_email.trim().toLowerCase();
              if (!em) continue;
              const prev = hoursByEmail.get(em) ?? { count: 0, hours: 0 };
              hoursByEmail.set(em, { count: prev.count + 1, hours: prev.hours + t.hours });
            }
          }
          const rows = model.team_members
            .map((m) => {
              const stats = hoursByEmail.get(m.email.trim().toLowerCase()) ?? { count: 0, hours: 0 };
              return `<tr><td><strong>${escapeHtml(m.name)}</strong></td><td>${escapeHtml(m.role)}</td><td class="mono">${escapeHtml(m.email)}</td><td class="num mono">${stats.count}</td><td class="num mono">${stats.hours} h</td></tr>`;
            })
            .join("");
          return `
          <h3>Répartition de l'équipe projet</h3>
          <table>
            <thead><tr><th>Intervenant</th><th>Rôle</th><th>Email</th><th class="num">Tickets</th><th class="num">Charge</th></tr></thead>
            <tbody>${rows}</tbody>
          </table>`;
        })()
      : "";

  const annexHtml = config.includeTechnicalAnnex
    ? `
    <div class="page-break"></div>
    <section class="annex">
      <div class="top-kicker">Annexe Technique &amp; Plan de Livraison · ${escapeHtml(config.quoteNumber)}</div>
      <h2>Périmètre architectural — ${escapeHtml(model.name)}</h2>
      <p class="lead">${escapeHtml(model.summary)}</p>

      <div class="metrics-strip">
        <div><div class="m-label">Entités 3FN</div><div class="m-val">${model.entities.length}</div></div>
        <div><div class="m-label">Tables SQLite validées</div><div class="m-val">${bundle.sql_report.tables_created.length}</div></div>
        <div><div class="m-label">Endpoints API REST</div><div class="m-val">${model.api_endpoints.length}</div></div>
        <div><div class="m-label">Tickets détaillés</div><div class="m-val">${totalTickets}</div></div>
      </div>

      <h3>Feuille de route par Sprint</h3>
      <table>
        <thead>
          <tr>
            <th style="width:90px">Jalon</th>
            <th>Objectif &amp; livrables majeurs</th>
            <th class="num" style="width:70px">Tickets</th>
            <th class="num" style="width:110px">Charge</th>
          </tr>
        </thead>
        <tbody>${sprintSummaryHtml}</tbody>
      </table>

      ${teamRowsHtml}
    </section>`
    : "";

  return `<!doctype html>
<html lang="fr">
<head>
  <meta charset="utf-8" />
  <title>Devis ${escapeHtml(config.quoteNumber)} — ${escapeHtml(model.name)}</title>
  <style>
    @page { size: A4; margin: 16mm 16mm 18mm 16mm; }
    * { box-sizing: border-box; }
    body {
      font-family: "Plus Jakarta Sans", "Segoe UI", -apple-system, BlinkMacSystemFont, sans-serif;
      color: #111111;
      background: #F4F4F5;
      margin: 0;
      padding: 28px 16px 48px;
      line-height: 1.48;
      font-size: 12.5px;
      -webkit-print-color-adjust: exact;
      print-color-adjust: exact;
    }
    .toolbar {
      max-width: 820px;
      margin: 0 auto 16px;
      display: flex;
      justify-content: space-between;
      align-items: center;
      gap: 12px;
      background: #FFFFFF;
      border: 1px solid #E4E4E7;
      border-radius: 10px;
      padding: 10px 14px;
    }
    .toolbar-title { font-size: 12px; color: #52525B; font-weight: 500; }
    .toolbar-btn {
      border: 1px solid ${accent};
      background: ${accent};
      color: #FFFFFF;
      padding: 8px 16px;
      border-radius: 7px;
      font-size: 12px;
      font-weight: 600;
      cursor: pointer;
    }
    .sheet {
      max-width: 820px;
      margin: 0 auto;
      background: #FFFFFF;
      border: 1px solid #E4E4E7;
      padding: 40px 44px;
    }
    .mono { font-family: "JetBrains Mono", "Consolas", monospace; font-variant-numeric: tabular-nums; }
    .num { text-align: right; white-space: nowrap; }
    .strong { font-weight: 700; }
    .muted { color: #52525B; }
    .small { font-size: 11px; margin-top: 2px; }
    .accent-bar { height: 3px; background: ${accent}; margin-bottom: 24px; }
    .header-grid {
      display: grid;
      grid-template-columns: 1.2fr 0.8fr;
      gap: 24px;
      padding-bottom: 22px;
      border-bottom: 1px solid #E4E4E7;
    }
    .issuer-name { font-size: 19px; font-weight: 700; letter-spacing: -0.025em; margin: 0; }
    .issuer-sub { font-size: 12px; color: #52525B; margin-top: 2px; }
    .issuer-meta { margin-top: 10px; font-size: 11.5px; color: #52525B; line-height: 1.55; }
    .quote-badge { text-align: right; }
    .quote-word {
      font-size: 28px;
      font-weight: 800;
      letter-spacing: -0.03em;
      color: ${accent};
      line-height: 1;
    }
    .quote-meta-list { margin-top: 12px; font-size: 11.5px; line-height: 1.65; }
    .quote-meta-list span.lbl { color: #71717A; margin-right: 6px; }

    .parties-grid {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 24px;
      padding: 18px 0;
      border-bottom: 1px solid #E4E4E7;
    }
    .kicker {
      font-family: "JetBrains Mono", Consolas, monospace;
      font-size: 10px;
      text-transform: uppercase;
      letter-spacing: 0.08em;
      color: #71717A;
      margin-bottom: 6px;
    }
    .client-title { font-size: 14px; font-weight: 700; color: #111111; }
    .project-title { font-size: 14px; font-weight: 700; color: #111111; }
    .lead { margin: 4px 0 0; color: #3F3F46; font-size: 12px; }

    table { width: 100%; border-collapse: collapse; margin-top: 20px; font-size: 12px; }
    th {
      text-align: left;
      padding: 9px 8px;
      border-top: 1.5px solid #111111;
      border-bottom: 1px solid #111111;
      font-size: 10.5px;
      text-transform: uppercase;
      letter-spacing: 0.05em;
      color: #3F3F46;
      font-weight: 700;
    }
    td { padding: 10px 8px; border-bottom: 1px solid #E4E4E7; vertical-align: top; }
    .code-col { width: 72px; color: #52525B; font-size: 11px; }
    .lot-title { font-weight: 600; color: #111111; }

    .summary-row {
      display: grid;
      grid-template-columns: 1.15fr 0.85fr;
      gap: 28px;
      margin-top: 22px;
      align-items: start;
    }
    .terms-box {
      border-top: 1px solid #E4E4E7;
      padding-top: 12px;
      font-size: 11.5px;
      color: #3F3F46;
      line-height: 1.6;
    }
    .totals-box {
      border: 1px solid #E4E4E7;
      padding: 14px 16px;
      background: #FAFAFA;
    }
    .tot-line {
      display: flex;
      justify-content: space-between;
      padding: 4px 0;
      font-size: 12px;
    }
    .tot-grand {
      display: flex;
      justify-content: space-between;
      margin-top: 8px;
      padding-top: 10px;
      border-top: 1.5px solid #111111;
      font-size: 15px;
      font-weight: 800;
      color: ${accent};
    }

    .signature-grid {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 24px;
      margin-top: 30px;
      padding-top: 18px;
      border-top: 1px solid #E4E4E7;
    }
    .sig-box {
      border: 1px solid #D4D4D8;
      padding: 12px 14px;
      min-height: 82px;
      font-size: 11px;
      color: #52525B;
    }
    .sig-box strong { display: block; color: #111111; margin-bottom: 4px; font-size: 11.5px; }

    .page-break { page-break-before: always; margin-top: 36px; border-top: 1px dashed #D4D4D8; padding-top: 28px; }
    .top-kicker { font-family: "JetBrains Mono", Consolas, monospace; font-size: 10px; text-transform: uppercase; letter-spacing: 0.08em; color: #71717A; }
    h2 { margin: 6px 0 6px; font-size: 19px; letter-spacing: -0.02em; }
    h3 { margin: 22px 0 8px; font-size: 13.5px; font-weight: 700; }
    .metrics-strip {
      display: grid;
      grid-template-columns: repeat(4, 1fr);
      gap: 12px;
      margin: 16px 0 10px;
      padding: 12px 0;
      border-top: 1px solid #E4E4E7;
      border-bottom: 1px solid #E4E4E7;
    }
    .m-label { font-family: "JetBrains Mono", Consolas, monospace; font-size: 10px; text-transform: uppercase; color: #71717A; }
    .m-val { font-size: 18px; font-weight: 700; margin-top: 2px; font-variant-numeric: tabular-nums; }

    @media print {
      body { background: #FFFFFF; padding: 0; }
      .toolbar { display: none; }
      .sheet { border: none; padding: 0; max-width: none; }
      .page-break { border-top: none; padding-top: 0; margin-top: 0; }
    }
  </style>
</head>
<body>
  <div class="toolbar">
    <span class="toolbar-title">Devis A4 prêt à imprimer · ${escapeHtml(config.quoteNumber)} (${escapeHtml(config.currency)})</span>
    <button class="toolbar-btn" onclick="window.print()">Imprimer / Enregistrer en PDF</button>
  </div>

  <article class="sheet">
    <div class="accent-bar"></div>

    <header class="header-grid">
      <div>
        <h1 class="issuer-name">${escapeHtml(config.issuerName)}</h1>
        <div class="issuer-sub">${escapeHtml(config.issuerSubtitle)}</div>
        <div class="issuer-meta">
          ${escapeHtml(config.issuerAddress)}<br/>
          ${escapeHtml(config.issuerEmail)}${config.issuerPhone ? ` · ${escapeHtml(config.issuerPhone)}` : ""}
          ${config.issuerTaxId ? `<br/>NINEA / RC : ${escapeHtml(config.issuerTaxId)}` : ""}
        </div>
      </div>

      <div class="quote-badge">
        <div class="quote-word">DEVIS</div>
        <div class="quote-meta-list mono">
          <div><span class="lbl">N°</span><strong>${escapeHtml(config.quoteNumber)}</strong></div>
          <div><span class="lbl">Date</span>${escapeHtml(config.issueDate)}</div>
          <div><span class="lbl">Validité</span>${config.validDays} jours</div>
          <div><span class="lbl">Charge</span>${totalHours} h (~${totalDays} j)</div>
        </div>
      </div>
    </header>

    <section class="parties-grid">
      <div>
        <div class="kicker">Destinataire</div>
        <div class="client-title">${escapeHtml(config.clientCompany || config.clientName)}</div>
        <div class="muted small">
          ${config.clientName ? `${escapeHtml(config.clientName)}<br/>` : ""}
          ${config.clientAddress ? `${escapeHtml(config.clientAddress)}<br/>` : ""}
          ${config.clientEmail ? escapeHtml(config.clientEmail) : ""}
        </div>
      </div>

      <div>
        <div class="kicker">Objet de la proposition</div>
        <div class="project-title">${escapeHtml(model.name)}</div>
        <p class="lead">${escapeHtml(model.summary)}</p>
      </div>
    </section>

    <table>
      <thead>
        <tr>
          <th>Lot</th>
          <th>Désignation &amp; périmètre fonctionnel</th>
          <th class="num">Charge</th>
          <th class="num">Tarif</th>
          <th class="num">Total HT</th>
        </tr>
      </thead>
      <tbody>
        ${lotRowsHtml}
      </tbody>
    </table>

    <section class="summary-row">
      <div class="terms-box">
        <div class="kicker">Modalités de règlement &amp; garantie</div>
        <div><strong>Échéancier :</strong> ${escapeHtml(config.paymentTerms)}</div>
        <div style="margin-top:6px;">
          <strong>Livrables inclus :</strong> Code source documenté, schéma de base de données validé (${bundle.sql_report.tables_created.length} tables), diagrammes d'architecture Merise &amp; UML, documentation API (${model.api_endpoints.length} endpoints) et backlog de ${totalTickets} tickets.
        </div>
        <div style="margin-top:6px;">
          <strong>Taux journalier de référence :</strong> ${escapeHtml(formatMoney(hourly * 7, config.currency))} / jour (base 7 h/j).
        </div>
      </div>

      <div class="totals-box">
        <div class="tot-line">
          <span class="muted">Sous-total HT</span>
          <span class="mono">${escapeHtml(formatMoney(subtotalFcfa, config.currency))}</span>
        </div>
        ${
          discountFcfa > 0
            ? `<div class="tot-line">
                 <span class="muted">Remise (${config.discountPercent} %)</span>
                 <span class="mono">- ${escapeHtml(formatMoney(discountFcfa, config.currency))}</span>
               </div>`
            : ""
        }
        <div class="tot-line">
          <span class="muted">${config.applyVat ? `TVA (${config.vatRatePercent} %)` : "TVA (non applicable)"}</span>
          <span class="mono">${escapeHtml(formatMoney(vatFcfa, config.currency))}</span>
        </div>
        <div class="tot-grand">
          <span>${config.applyVat ? "TOTAL TTC" : "NET À PAYER"}</span>
          <span class="mono">${escapeHtml(formatMoney(totalTtcFcfa, config.currency))}</span>
        </div>
      </div>
    </section>

    <section class="signature-grid">
      <div class="sig-box">
        <strong>Pour le prestataire · ${escapeHtml(config.issuerName)}</strong>
        Date et signature :
      </div>
      <div class="sig-box">
        <strong>Bon pour accord · ${escapeHtml(config.clientCompany || config.clientName)}</strong>
        Mention « Lu et approuvé », date, cachet et signature :
      </div>
    </section>

    ${annexHtml}
  </article>
</body>
</html>`;
}

export function openPrintableCommercialQuote(
  bundle: AnalysisBundle,
  config: CommercialQuoteConfig
): void {
  try {
    window.localStorage.setItem(
      "sunuarchi_quote_issuer_v1",
      JSON.stringify({
        issuerName: config.issuerName,
        issuerSubtitle: config.issuerSubtitle,
        issuerAddress: config.issuerAddress,
        issuerEmail: config.issuerEmail,
        issuerPhone: config.issuerPhone,
        issuerTaxId: config.issuerTaxId,
      })
    );
  } catch {
    // Ignore storage issues
  }

  const html = buildCommercialQuoteHtml(bundle, config);
  const blob = new Blob([html], { type: "text/html;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const win = window.open("", "_blank");
  if (win) {
    win.opener = null;
    win.location.href = url;
  } else {
    const a = document.createElement("a");
    a.href = url;
    a.download = `${sanitizeFilename(bundle.model.name)}_devis_${sanitizeFilename(config.quoteNumber)}.html`;
    a.click();
  }
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

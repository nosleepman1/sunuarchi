import { useState } from "react";
import { FileText, Printer, X } from "lucide-react";

import type { AnalysisBundle } from "../../../shared/schemas/sunuarchi";
import {
  createDefaultQuoteConfig,
  formatMoney,
  openPrintableCommercialQuote,
  type CommercialQuoteConfig,
  type QuoteAccentPreset,
  type QuoteCurrency,
} from "../domain/quotePdfHtml";

interface QuoteBuilderModalProps {
  open: boolean;
  bundle: AnalysisBundle;
  onClose: () => void;
}

export function QuoteBuilderModal({
  open,
  bundle,
  onClose,
}: QuoteBuilderModalProps) {
  const [config, setConfig] = useState<CommercialQuoteConfig>(() =>
    createDefaultQuoteConfig(bundle)
  );

  if (!open) return null;

  const totalHours = bundle.estimate.total_hours;
  const subtotalFcfa = totalHours * Math.max(1000, config.hourlyRateFcfa);
  const discountFcfa =
    subtotalFcfa * (Math.min(Math.max(config.discountPercent, 0), 50) / 100);
  const netHtFcfa = subtotalFcfa - discountFcfa;
  const vatFcfa = config.applyVat ? netHtFcfa * (config.vatRatePercent / 100) : 0;
  const totalTtcFcfa = netHtFcfa + vatFcfa;

  function patch<K extends keyof CommercialQuoteConfig>(
    key: K,
    value: CommercialQuoteConfig[K]
  ): void {
    setConfig((prev) => ({ ...prev, [key]: value }));
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs"
      role="dialog"
      aria-modal="true"
      aria-label="Générateur de devis commercial PDF"
    >
      <div className="flex max-h-[90vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-panel)] shadow-2xl">
        {/* Header */}
        <header className="flex items-center justify-between border-b border-[var(--border)] px-5 py-3.5">
          <div className="flex items-center gap-2">
            <FileText className="h-4 w-4 text-[var(--accent)]" />
            <h2 className="text-sm font-semibold text-[var(--ink)]">
              Générateur de Devis &amp; Proposition PDF
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fermer"
            className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        {/* Form Body */}
        <div className="flex-1 space-y-5 overflow-y-auto p-5 text-xs">
          {/* Live Financial Summary Strip */}
          <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/70 px-4 py-3">
            <div>
              <div className="font-mono text-[10px] uppercase tracking-wider text-[var(--ink-faint)]">
                {config.applyVat ? "Total TTC estimé" : "Net à payer HT"} · {totalHours} h
              </div>
              <div className="mt-0.5 font-mono text-lg font-bold text-[var(--ink)] tabular-nums">
                {formatMoney(totalTtcFcfa, config.currency)}
              </div>
            </div>
            <div className="flex items-center gap-1.5">
              {(["FCFA", "EUR", "USD"] as QuoteCurrency[]).map((cur) => (
                <button
                  key={cur}
                  type="button"
                  onClick={() => patch("currency", cur)}
                  className={`rounded-full px-3 py-1 font-mono text-[11px] font-semibold transition-colors ${
                    config.currency === cur
                      ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                      : "border border-[var(--border)] bg-[var(--bg-panel)] text-[var(--ink-muted)] hover:text-[var(--ink)]"
                  }`}
                >
                  {cur}
                </button>
              ))}
            </div>
          </div>

          {/* Issuer & Client Columns */}
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <fieldset className="space-y-2">
              <legend className="font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--ink-faint)]">
                Émetteur (sauvegardé localement)
              </legend>
              <input
                type="text"
                value={config.issuerName}
                onChange={(e) => patch("issuerName", e.target.value)}
                placeholder="Nom agence / freelance"
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
              <input
                type="text"
                value={config.issuerSubtitle}
                onChange={(e) => patch("issuerSubtitle", e.target.value)}
                placeholder="Spécialité"
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
              <input
                type="email"
                value={config.issuerEmail}
                onChange={(e) => patch("issuerEmail", e.target.value)}
                placeholder="Email professionnel"
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
              <div className="grid grid-cols-2 gap-2">
                <input
                  type="text"
                  value={config.issuerPhone}
                  onChange={(e) => patch("issuerPhone", e.target.value)}
                  placeholder="Téléphone"
                  className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
                />
                <input
                  type="text"
                  value={config.issuerTaxId}
                  onChange={(e) => patch("issuerTaxId", e.target.value)}
                  placeholder="NINEA / RC (opt.)"
                  className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
                />
              </div>
            </fieldset>

            <fieldset className="space-y-2">
              <legend className="font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--ink-faint)]">
                Client &amp; Référence
              </legend>
              <input
                type="text"
                value={config.clientCompany}
                onChange={(e) => patch("clientCompany", e.target.value)}
                placeholder="Société cliente"
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
              <input
                type="text"
                value={config.clientName}
                onChange={(e) => patch("clientName", e.target.value)}
                placeholder="Contact principal"
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
              <input
                type="email"
                value={config.clientEmail}
                onChange={(e) => patch("clientEmail", e.target.value)}
                placeholder="Email client"
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
              <div className="grid grid-cols-2 gap-2">
                <input
                  type="text"
                  value={config.quoteNumber}
                  onChange={(e) => patch("quoteNumber", e.target.value)}
                  placeholder="N° Devis"
                  className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 font-mono text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
                />
                <input
                  type="number"
                  min={7}
                  max={180}
                  value={config.validDays}
                  onChange={(e) =>
                    patch("validDays", Number(e.target.value) || 30)
                  }
                  placeholder="Validité (j)"
                  className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 font-mono text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
                />
              </div>
            </fieldset>
          </div>

          {/* Pricing, VAT, Discount & Style */}
          <div className="grid grid-cols-1 gap-3 border-t border-[var(--border)] pt-4 sm:grid-cols-3">
            <label className="space-y-1">
              <span className="font-mono text-[10px] uppercase text-[var(--ink-faint)]">
                Tarif horaire (FCFA/h)
              </span>
              <input
                type="number"
                step={500}
                min={2000}
                value={config.hourlyRateFcfa}
                onChange={(e) =>
                  patch("hourlyRateFcfa", Number(e.target.value) || 12_500)
                }
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 font-mono text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
            </label>
            <label className="space-y-1">
              <span className="font-mono text-[10px] uppercase text-[var(--ink-faint)]">
                Remise commerciale (%)
              </span>
              <input
                type="number"
                min={0}
                max={50}
                value={config.discountPercent}
                onChange={(e) =>
                  patch("discountPercent", Number(e.target.value) || 0)
                }
                className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 font-mono text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
              />
            </label>
            <div className="space-y-1">
              <span className="font-mono text-[10px] uppercase text-[var(--ink-faint)]">
                Style éditorial PDF
              </span>
              <div className="flex gap-1.5 pt-0.5">
                {(
                  [
                    { id: "obsidian", label: "Noir" },
                    { id: "indigo", label: "Indigo" },
                    { id: "emerald", label: "Émeraude" },
                  ] as { id: QuoteAccentPreset; label: string }[]
                ).map((preset) => (
                  <button
                    key={preset.id}
                    type="button"
                    onClick={() => patch("accent", preset.id)}
                    className={`flex-1 rounded-md border py-1 text-[11px] font-medium ${
                      config.accent === preset.id
                        ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--ink)]"
                        : "border-[var(--border)] bg-[var(--bg-subtle)] text-[var(--ink-muted)]"
                    }`}
                  >
                    {preset.label}
                  </button>
                ))}
              </div>
            </div>
          </div>

          <div className="space-y-2.5 border-t border-[var(--border)] pt-3">
            <label className="flex items-center gap-2 text-xs text-[var(--ink)]">
              <input
                type="checkbox"
                checked={config.applyVat}
                onChange={(e) => patch("applyVat", e.target.checked)}
                className="accent-[var(--accent)]"
              />
              <span>Appliquer la TVA ({config.vatRatePercent} % · Sénégal / UEMOA)</span>
            </label>
            <label className="flex items-center gap-2 text-xs text-[var(--ink)]">
              <input
                type="checkbox"
                checked={config.includeTechnicalAnnex}
                onChange={(e) => patch("includeTechnicalAnnex", e.target.checked)}
                className="accent-[var(--accent)]"
              />
              <span>
                Inclure l&apos;annexe technique (périmètre, jalons Sprints &amp; équipe)
              </span>
            </label>
            <input
              type="text"
              value={config.paymentTerms}
              onChange={(e) => patch("paymentTerms", e.target.value)}
              placeholder="Échéancier de règlement"
              className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none"
            />
          </div>
        </div>

        {/* Footer */}
        <footer className="flex items-center justify-end gap-2 border-t border-[var(--border)] bg-[var(--bg-subtle)]/40 px-5 py-3">
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg border border-[var(--border)] px-3.5 py-2 text-xs font-medium text-[var(--ink-muted)] hover:bg-[var(--bg-hover)] hover:text-[var(--ink)]"
          >
            Fermer
          </button>
          <button
            type="button"
            onClick={() => openPrintableCommercialQuote(bundle, config)}
            className="inline-flex items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-4 py-2 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97]"
          >
            <Printer className="h-3.5 w-3.5" />
            <span>Ouvrir &amp; Exporter en PDF A4</span>
          </button>
        </footer>
      </div>
    </div>
  );
}

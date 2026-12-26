import { useState } from "react";
import {
  ArrowRight,
  Check,
  HelpCircle,
  Loader2,
  Plus,
  RefreshCw,
  Trash2,
  Users,
} from "lucide-react";

import type {
  DiscoveryAnswer,
  DiscoveryRound,
  TeamMember,
} from "../../../shared/schemas/sunuarchi";

const ROLE_CHOICES = [
  "Backend",
  "Frontend",
  "Fullstack",
  "Mobile",
  "Data / BDD",
  "QA / DevOps",
  "UI/UX",
] as const;

interface DiscoveryPanelProps {
  round: DiscoveryRound;
  roundNumber: number;
  teamMembers: TeamMember[];
  onChangeTeamMembers: (members: TeamMember[]) => void;
  isBusy: boolean;
  onContinueDiscovery: (answers: DiscoveryAnswer[]) => void;
  onConfirmAndBuild: (answers: DiscoveryAnswer[]) => void;
  onSkipAndBuild: () => void;
}

export function DiscoveryPanel({
  round,
  roundNumber,
  teamMembers,
  onChangeTeamMembers,
  isBusy,
  onContinueDiscovery,
  onConfirmAndBuild,
  onSkipAndBuild,
}: DiscoveryPanelProps) {
  // Pré-sélectionne l'option recommandée sur chaque question
  const [selectedMap, setSelectedMap] = useState<Record<string, string[]>>(() => {
    const init: Record<string, string[]> = {};
    for (const q of round.questions) {
      const rec = q.options.find((o) => o.recommended) ?? q.options[0];
      init[q.id] = rec ? [rec.label] : [];
    }
    return init;
  });
  const [customMap, setCustomMap] = useState<Record<string, string>>({});
  const [showTeamDrawer, setShowTeamDrawer] = useState(teamMembers.length > 0);
  const [newName, setNewName] = useState("");
  const [newEmail, setNewEmail] = useState("");
  const [newRole, setNewRole] = useState<string>("Backend");

  function toggleOption(qId: string, label: string, multi: boolean): void {
    setSelectedMap((prev) => {
      const current = prev[qId] ?? [];
      if (multi) {
        return {
          ...prev,
          [qId]: current.includes(label)
            ? current.filter((x) => x !== label)
            : [...current, label],
        };
      }
      return { ...prev, [qId]: [label] };
    });
  }

  function collectAnswers(): DiscoveryAnswer[] {
    return round.questions.map((q) => ({
      question_id: q.id,
      question: q.question,
      selected_options: selectedMap[q.id] ?? [],
      custom_answer: (customMap[q.id] ?? "").trim(),
    }));
  }

  function addMember(): void {
    const name = newName.trim();
    const email = newEmail.trim();
    if (!name || !email.includes("@")) return;
    if (teamMembers.some((m) => m.email.toLowerCase() === email.toLowerCase())) {
      return;
    }
    onChangeTeamMembers([...teamMembers, { name, email, role: newRole }]);
    setNewName("");
    setNewEmail("");
  }

  return (
    <section className="animate-fade-in overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-elevated)]">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border)] bg-[var(--bg-subtle)]/70 px-4 py-3">
        <div className="flex items-center gap-2">
          <HelpCircle className="h-4 w-4 text-[var(--accent)]" />
          <span className="text-xs font-semibold text-[var(--ink)]">
            Cadrage interactif · Tour {roundNumber}
          </span>
          <span className="rounded-full border border-[var(--border)] bg-[var(--bg-panel)] px-2 py-0.5 font-mono text-[10px] text-[var(--ink-muted)]">
            {round.detected_complexity}
          </span>
        </div>
        <button
          type="button"
          disabled={isBusy}
          onClick={onSkipAndBuild}
          className="text-[11px] font-medium text-[var(--ink-muted)] underline-offset-2 hover:text-[var(--ink)] hover:underline disabled:opacity-40"
        >
          Passer et générer directement
        </button>
      </div>

      <div className="space-y-4 p-4">
        {round.summary && (
          <p className="text-xs leading-relaxed text-[var(--ink-muted)]">
            {round.summary}
          </p>
        )}

        {/* Questions (Claude Code style) */}
        <div className="space-y-4">
          {round.questions.map((q, qIdx) => {
            const chosen = selectedMap[q.id] ?? [];
            const customVal = customMap[q.id] ?? "";
            return (
              <div
                key={q.id}
                className="rounded-xl border border-[var(--border)] bg-[var(--bg-panel)] p-3.5"
              >
                <div className="mb-2 flex items-center justify-between gap-2">
                  <span className="font-mono text-[10px] font-medium uppercase tracking-wider text-[var(--accent)]">
                    {qIdx + 1}. {q.category}
                  </span>
                  {q.multi_select && (
                    <span className="text-[10px] text-[var(--ink-faint)]">
                      Choix multiple
                    </span>
                  )}
                </div>
                <p className="text-[13px] font-medium text-[var(--ink)]">
                  {q.question}
                </p>

                <div className="mt-2.5 space-y-1.5">
                  {q.options.map((opt) => {
                    const isSelected = chosen.includes(opt.label);
                    return (
                      <button
                        key={opt.label}
                        type="button"
                        disabled={isBusy}
                        onClick={() => toggleOption(q.id, opt.label, q.multi_select)}
                        className={`flex w-full items-start gap-2.5 rounded-lg border px-3 py-2 text-left transition-[transform,border-color,background-color] duration-150 active:scale-[0.99] ${
                          isSelected
                            ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
                            : "border-[var(--border)] bg-[var(--bg-subtle)]/40 hover:border-[var(--border-strong)]"
                        }`}
                      >
                        <span
                          className={`mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full border ${
                            isSelected
                              ? "border-[var(--accent)] bg-[var(--accent)] text-white"
                              : "border-[var(--border-strong)] bg-transparent"
                          }`}
                        >
                          {isSelected && <Check className="h-2.5 w-2.5" />}
                        </span>
                        <div className="min-w-0 flex-1">
                          <div className="flex flex-wrap items-center gap-1.5 text-xs font-medium text-[var(--ink)]">
                            <span>{opt.label}</span>
                            {opt.recommended && (
                              <span className="rounded bg-[var(--btn-solid-bg)] px-1.5 py-0.5 font-mono text-[9.5px] font-semibold text-[var(--btn-solid-fg)]">
                                Recommandé
                              </span>
                            )}
                          </div>
                          {opt.impact && (
                            <p className="mt-0.5 text-[11px] leading-snug text-[var(--ink-muted)]">
                              {opt.impact}
                            </p>
                          )}
                        </div>
                      </button>
                    );
                  })}
                </div>

                {q.allow_custom && (
                  <div className="mt-2">
                    <input
                      type="text"
                      value={customVal}
                      disabled={isBusy}
                      onChange={(e) =>
                        setCustomMap((prev) => ({
                          ...prev,
                          [q.id]: e.target.value,
                        }))
                      }
                      placeholder="Autre précision ou réponse personnalisée (optionnel)…"
                      className="w-full rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1.5 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:border-[var(--accent)] focus:bg-[var(--bg-panel)] focus:outline-none"
                    />
                  </div>
                )}
              </div>
            );
          })}
        </div>

        {/* Optional Team Roster for Auto-Assignment by Email */}
        <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-panel)] p-3">
          <button
            type="button"
            onClick={() => setShowTeamDrawer((v) => !v)}
            className="flex w-full items-center justify-between text-xs font-medium text-[var(--ink)]"
          >
            <span className="flex items-center gap-2">
              <Users className="h-3.5 w-3.5 text-[var(--accent)]" />
              Équipe projet pour assignation automatique par email (optionnel)
            </span>
            <span className="font-mono text-[10px] text-[var(--ink-faint)]">
              {teamMembers.length} membre(s)
            </span>
          </button>

          {showTeamDrawer && (
            <div className="mt-3 space-y-2.5 border-t border-[var(--border)] pt-3">
              <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-12">
                <input
                  type="text"
                  value={newName}
                  onChange={(e) => setNewName(e.target.value)}
                  placeholder="Nom (ex. Moussa Diop)"
                  className="rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-4"
                />
                <input
                  type="email"
                  value={newEmail}
                  onChange={(e) => setNewEmail(e.target.value)}
                  placeholder="email@equipe.sn"
                  className="rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-4"
                />
                <select
                  value={newRole}
                  onChange={(e) => setNewRole(e.target.value)}
                  className="rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-3"
                >
                  {ROLE_CHOICES.map((r) => (
                    <option key={r} value={r} className="bg-[var(--bg-panel)]">
                      {r}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  onClick={addMember}
                  title="Ajouter ce membre"
                  className="flex items-center justify-center rounded-md border border-[var(--border-strong)] bg-[var(--bg-subtle)] py-1.5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)] sm:col-span-1"
                >
                  <Plus className="h-3.5 w-3.5" />
                </button>
              </div>

              {teamMembers.length > 0 && (
                <div className="flex flex-wrap gap-1.5">
                  {teamMembers.map((m) => (
                    <span
                      key={m.email}
                      className="inline-flex items-center gap-1.5 rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1 text-[11px] text-[var(--ink)]"
                    >
                      <span className="font-medium">{m.name}</span>
                      <span className="text-[var(--ink-faint)]">
                        {m.role} · {m.email}
                      </span>
                      <button
                        type="button"
                        onClick={() =>
                          onChangeTeamMembers(
                            teamMembers.filter((x) => x.email !== m.email)
                          )
                        }
                        aria-label={`Retirer ${m.name}`}
                        className="text-[var(--ink-faint)] hover:text-[var(--err)]"
                      >
                        <Trash2 className="h-3 w-3" />
                      </button>
                    </span>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>

        {/* Action Bar */}
        <div className="flex flex-wrap items-center justify-between gap-2 pt-1">
          <button
            type="button"
            disabled={isBusy}
            onClick={() => onContinueDiscovery(collectAnswers())}
            className="inline-flex items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-[var(--bg-panel)] px-3.5 py-2 text-xs font-medium text-[var(--ink)] transition-colors hover:bg-[var(--bg-hover)] active:scale-[0.97] disabled:opacity-40"
          >
            {isBusy ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <RefreshCw className="h-3.5 w-3.5" />
            )}
            <span>Approfondir encore</span>
          </button>

          <button
            type="button"
            disabled={isBusy}
            onClick={() => onConfirmAndBuild(collectAnswers())}
            className="inline-flex items-center gap-1.5 rounded-full bg-[var(--btn-solid-bg)] px-4 py-2 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
          >
            {isBusy ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <>
                <span>Valider &amp; lancer l&apos;architecture</span>
                <ArrowRight className="h-3.5 w-3.5" />
              </>
            )}
          </button>
        </div>
      </div>
    </section>
  );
}

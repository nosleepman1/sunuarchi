import { useState } from "react";
import {
  ArrowLeft,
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
  const [selectedMap, setSelectedMap] = useState<Record<string, string[]>>(() => {
    const init: Record<string, string[]> = {};
    for (const q of round.questions) {
      const rec = q.options.find((o) => o.recommended) ?? q.options[0];
      init[q.id] = rec ? [rec.label] : [];
    }
    return init;
  });
  const [customMap, setCustomMap] = useState<Record<string, string>>({});
  // Steps: 0..questions.length-1 = questions, questions.length = optional compact Team step
  const totalQuestionSteps = round.questions.length;
  const totalSteps = totalQuestionSteps + 1;
  const [stepIdx, setStepIdx] = useState(0);
  const [newName, setNewName] = useState("");
  const [newEmail, setNewEmail] = useState("");
  const [newRole, setNewRole] = useState<string>("Backend");

  const isTeamStep = stepIdx >= totalQuestionSteps;
  const currentQuestion = !isTeamStep ? round.questions[stepIdx] : null;
  const progressPct = Math.round(((stepIdx + 1) / Math.max(1, totalSteps)) * 100);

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

    if (!multi && stepIdx < totalSteps - 1) {
      window.setTimeout(() => {
        setStepIdx((prev) => Math.min(totalSteps - 1, prev + 1));
      }, 180);
    }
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
    <section
      aria-label="Cadrage interactif multi-étapes"
      className="animate-fade-in overflow-hidden rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-elevated)] shadow-lg"
    >
      {/* Compact Sheet Header + Slim Progress Bar */}
      <div className="border-b border-[var(--border)] bg-[var(--bg-subtle)]/70 px-4 py-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <HelpCircle className="h-3.5 w-3.5 text-[var(--accent)]" />
            <span className="text-xs font-semibold text-[var(--ink)]">
              {isTeamStep
                ? "Équipe & validation finale"
                : `Question ${stepIdx + 1} / ${totalQuestionSteps}`}
            </span>
            <span className="rounded-full border border-[var(--border)] bg-[var(--bg-panel)] px-2 py-0.5 font-mono text-[10px] text-[var(--ink-faint)]">
              Tour {roundNumber} · {round.detected_complexity}
            </span>
          </div>

          <button
            type="button"
            disabled={isBusy}
            onClick={onSkipAndBuild}
            className="text-[11px] font-medium text-[var(--ink-faint)] underline-offset-2 transition-colors hover:text-[var(--ink)] hover:underline disabled:opacity-40"
          >
            Passer tout
          </button>
        </div>

        {/* Progress track */}
        <div className="mt-2 h-1 w-full overflow-hidden rounded-full bg-[var(--border)]">
          <div
            style={{ width: `${progressPct}%` }}
            className="h-full rounded-full bg-[var(--accent)] transition-[width] duration-200 ease-out"
          />
        </div>
      </div>

      {/* Focused Single-Step Body (Zero Vertical Wall) */}
      <div className="p-4">
        {currentQuestion ? (
          <div key={currentQuestion.id} className="animate-fade-in space-y-3">
            {stepIdx === 0 && round.summary && (
              <p className="text-[11.5px] leading-relaxed text-[var(--ink-muted)]">
                {round.summary}
              </p>
            )}

            <div className="flex items-center justify-between gap-2">
              <span className="font-mono text-[10px] font-semibold uppercase tracking-wider text-[var(--accent)]">
                {currentQuestion.category}
              </span>
              {currentQuestion.multi_select && (
                <span className="font-mono text-[10px] text-[var(--ink-faint)]">
                  Plusieurs choix possibles
                </span>
              )}
            </div>

            <h3 className="text-[14px] font-semibold leading-snug text-[var(--ink)]">
              {currentQuestion.question}
            </h3>

            <div className="space-y-1.5">
              {currentQuestion.options.map((opt) => {
                const chosen = selectedMap[currentQuestion.id] ?? [];
                const isSelected = chosen.includes(opt.label);
                return (
                  <button
                    key={opt.label}
                    type="button"
                    disabled={isBusy}
                    onClick={() =>
                      toggleOption(
                        currentQuestion.id,
                        opt.label,
                        currentQuestion.multi_select
                      )
                    }
                    className={`flex w-full items-start gap-2.5 rounded-xl border px-3 py-2.5 text-left transition-[transform,border-color,background-color] duration-150 ease-out active:scale-[0.99] ${
                      isSelected
                        ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
                        : "border-[var(--border)] bg-[var(--bg-panel)] hover:border-[var(--border-strong)] hover:bg-[var(--bg-subtle)]/60"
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

            {currentQuestion.allow_custom && (
              <input
                type="text"
                value={customMap[currentQuestion.id] ?? ""}
                disabled={isBusy}
                onChange={(e) =>
                  setCustomMap((prev) => ({
                    ...prev,
                    [currentQuestion.id]: e.target.value,
                  }))
                }
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    setStepIdx((prev) => Math.min(totalSteps - 1, prev + 1));
                  }
                }}
                placeholder="Autre précision personnalisée (optionnel)…"
                className="w-full rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)] px-3 py-2 text-xs text-[var(--ink)] placeholder:text-[var(--ink-faint)] focus:border-[var(--accent)] focus:bg-[var(--bg-panel)] focus:outline-none"
              />
            )}
          </div>
        ) : (
          /* Final Compact Team Roster Step */
          <div className="animate-fade-in space-y-3">
            <div className="flex items-center justify-between gap-2">
              <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-[var(--ink)]">
                <Users className="h-3.5 w-3.5 text-[var(--accent)]" />
                Équipe projet (optionnel · calcule la durée en semaines &amp; assigne les tickets)
              </span>
              <span className="font-mono text-[10px] text-[var(--ink-faint)]">
                {teamMembers.length} membre(s)
              </span>
            </div>

            <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-12">
              <input
                type="text"
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
                placeholder="Nom (ex. Moussa Diop)"
                className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-4"
              />
              <input
                type="email"
                value={newEmail}
                onChange={(e) => setNewEmail(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    addMember();
                  }
                }}
                placeholder="email@equipe.sn"
                className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-2.5 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-4"
              />
              <select
                value={newRole}
                onChange={(e) => setNewRole(e.target.value)}
                className="rounded-lg border border-[var(--border)] bg-[var(--bg-subtle)] px-2 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-3"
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
                className="flex items-center justify-center rounded-lg border border-[var(--border-strong)] bg-[var(--bg-subtle)] py-1.5 text-xs font-medium text-[var(--ink)] hover:bg-[var(--bg-hover)] sm:col-span-1"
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

            {/* Quick Summary of Selected Decisions */}
            <div className="rounded-xl border border-[var(--border)] bg-[var(--bg-panel)] px-3 py-2 text-[11px] text-[var(--ink-muted)]">
              <div className="font-mono text-[10px] uppercase tracking-wider text-[var(--ink-faint)]">
                Arbitrages prêts ({totalQuestionSteps})
              </div>
              <ul className="mt-1 space-y-0.5">
                {round.questions.map((q, idx) => {
                  const sel = (selectedMap[q.id] ?? []).join(", ");
                  const custom = (customMap[q.id] ?? "").trim();
                  return (
                    <li key={q.id} className="truncate">
                      <span className="font-mono text-[var(--accent)]">
                        {idx + 1}.
                      </span>{" "}
                      <span className="text-[var(--ink)]">
                        {sel || custom || "Standard recommandé"}
                      </span>
                    </li>
                  );
                })}
              </ul>
            </div>
          </div>
        )}
      </div>

      {/* Bottom Stepper Navigation Bar */}
      <footer className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border)] bg-[var(--bg-subtle)]/40 px-4 py-2.5">
        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={stepIdx === 0 || isBusy}
            onClick={() => setStepIdx((i) => Math.max(0, i - 1))}
            className="inline-flex items-center gap-1 rounded-full border border-[var(--border)] bg-[var(--bg-panel)] px-3 py-1.5 text-xs font-medium text-[var(--ink-muted)] transition-colors hover:text-[var(--ink)] disabled:opacity-35"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            <span>Précédent</span>
          </button>

          {/* Clickable step dots */}
          <div className="hidden items-center gap-1 sm:flex" aria-hidden="true">
            {Array.from({ length: totalSteps }).map((_, i) => (
              <button
                key={i}
                type="button"
                onClick={() => setStepIdx(i)}
                className={`h-1.5 rounded-full transition-[width,background-color] duration-150 ${
                  i === stepIdx
                    ? "w-4 bg-[var(--accent)]"
                    : i < stepIdx
                      ? "w-1.5 bg-[var(--accent)]/50"
                      : "w-1.5 bg-[var(--border-strong)]"
                }`}
              />
            ))}
          </div>
        </div>

        <div className="flex items-center gap-2">
          {!isTeamStep ? (
            <button
              type="button"
              disabled={isBusy}
              onClick={() =>
                setStepIdx((i) => Math.min(totalSteps - 1, i + 1))
              }
              className="inline-flex items-center gap-1.5 rounded-full bg-[var(--btn-solid-bg)] px-4 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
            >
              <span>Suivant</span>
              <ArrowRight className="h-3.5 w-3.5" />
            </button>
          ) : (
            <>
              <button
                type="button"
                disabled={isBusy}
                onClick={() => onContinueDiscovery(collectAnswers())}
                className="inline-flex items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-[var(--bg-panel)] px-3 py-1.5 text-xs font-medium text-[var(--ink)] transition-colors hover:bg-[var(--bg-hover)] active:scale-[0.97] disabled:opacity-40"
              >
                {isBusy ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <RefreshCw className="h-3.5 w-3.5" />
                )}
                <span>Approfondir</span>
              </button>

              <button
                type="button"
                disabled={isBusy}
                onClick={() => onConfirmAndBuild(collectAnswers())}
                className="inline-flex items-center gap-1.5 rounded-full bg-[var(--btn-solid-bg)] px-4 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
              >
                {isBusy ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <>
                    <span>Valider &amp; lancer</span>
                    <ArrowRight className="h-3.5 w-3.5" />
                  </>
                )}
              </button>
            </>
          )}
        </div>
      </footer>
    </section>
  );
}

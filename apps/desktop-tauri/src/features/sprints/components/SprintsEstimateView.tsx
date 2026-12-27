import { useMemo, useState } from "react";
import {
  Banknote,
  CalendarRange,
  CheckSquare,
  FileText,
  Filter,
  Globe,
  Link2,
  Loader2,
  Mail,
  Plus,
  Trash2,
  Users,
  Wand2,
} from "lucide-react";

import { assignTeamToProject } from "../../../shared/api/bridge";
import { extractErrorMessage } from "../../../shared/utils/errors";
import type {
  AnalysisBundle,
  TeamMember,
} from "../../../shared/schemas/sunuarchi";
import { QuoteBuilderModal } from "../../quote/components/QuoteBuilderModal";

const ROLE_OPTIONS = [
  "Backend",
  "Frontend",
  "Fullstack",
  "Mobile",
  "Data / BDD",
  "QA / DevOps",
  "UI/UX",
] as const;

interface SprintsEstimateViewProps {
  bundle: AnalysisBundle;
  workspaceDir?: string | null;
  onPreviewPdf?: (html: string, title: string) => void;
  onBundleUpdated?: (updated: AnalysisBundle) => void;
}

export function SprintsEstimateView({
  bundle,
  workspaceDir = null,
  onPreviewPdf,
  onBundleUpdated,
}: SprintsEstimateViewProps) {
  const { estimate, model } = bundle;
  const [quoteOpen, setQuoteOpen] = useState(false);
  const [rosterOpen, setRosterOpen] = useState(false);
  const [team, setTeam] = useState<TeamMember[]>(model.team_members ?? []);
  const [newName, setNewName] = useState("");
  const [newEmail, setNewEmail] = useState("");
  const [newRole, setNewRole] = useState<string>("Backend");
  const [isAssigning, setIsAssigning] = useState(false);
  const [assignError, setAssignError] = useState<string | null>(null);
  const [epicFilter, setEpicFilter] = useState<string>("all");
  const [assigneeFilter, setAssigneeFilter] = useState<string>("all");

  const allTasks = useMemo(
    () => model.sprints.flatMap((s) => s.tasks),
    [model.sprints]
  );
  const totalTickets = allTasks.length;
  const assignedCount = useMemo(
    () => allTasks.filter((t) => t.assignee_email.trim().length > 0).length,
    [allTasks]
  );

  const epics = useMemo(() => {
    const set = new Set<string>();
    for (const t of allTasks) {
      if (t.epic.trim()) set.add(t.epic.trim());
    }
    return Array.from(set);
  }, [allTasks]);

  const assignees = useMemo(() => {
    const set = new Set<string>();
    for (const t of allTasks) {
      if (t.assignee_email.trim()) set.add(t.assignee_email.trim());
    }
    return Array.from(set);
  }, [allTasks]);

  function handleAddMember(): void {
    const name = newName.trim();
    const email = newEmail.trim();
    if (!name || !email.includes("@")) return;
    if (team.some((m) => m.email.toLowerCase() === email.toLowerCase())) return;
    setTeam((prev) => [...prev, { name, email, role: newRole }]);
    setNewName("");
    setNewEmail("");
  }

  async function handleAutoAssign(): Promise<void> {
    if (team.length === 0) return;
    setIsAssigning(true);
    setAssignError(null);
    try {
      const updated = await assignTeamToProject(
        bundle.project_id,
        team,
        {},
        true
      );
      onBundleUpdated?.(updated);
    } catch (err) {
      setAssignError(
        extractErrorMessage(err, "Impossible d'assigner l'équipe aux tickets.")
      );
    } finally {
      setIsAssigning(false);
    }
  }

  async function handleSingleTicketReassign(
    ticketKey: string,
    email: string
  ): Promise<void> {
    if (!ticketKey) return;
    setIsAssigning(true);
    setAssignError(null);
    try {
      const updated = await assignTeamToProject(
        bundle.project_id,
        team.length > 0 ? team : model.team_members,
        { [ticketKey]: email },
        false
      );
      onBundleUpdated?.(updated);
    } catch (err) {
      setAssignError(
        extractErrorMessage(err, "Réassignation du ticket impossible.")
      );
    } finally {
      setIsAssigning(false);
    }
  }

  return (
    <div className="space-y-5">
      {/* Deterministic Budget Strip + Commercial PDF Quote CTA */}
      <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-subtle)]/40">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--bg-panel)] px-4 py-3.5">
          <div>
            <span className="flex items-center gap-1.5 text-[10px] font-semibold tracking-wider text-[var(--accent)] uppercase">
              <Banknote className="h-3.5 w-3.5" /> Estimation alignée backlog ·{" "}
              {totalTickets} tickets
            </span>
            <div className="mt-1 text-xl font-bold tracking-tight text-[var(--ink)] tabular-nums">
              {estimate.min_fcfa.toLocaleString("fr-FR")} –{" "}
              {estimate.max_fcfa.toLocaleString("fr-FR")} FCFA
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-4">
            <div className="flex gap-5 text-right tabular-nums">
              <div>
                <div className="text-[10px] tracking-wider text-[var(--ink-faint)] uppercase">
                  Charge totale
                </div>
                <div className="mt-0.5 font-mono text-sm font-bold text-[var(--ink)]">
                  {estimate.total_hours} h
                </div>
              </div>
              <div>
                <div className="text-[10px] tracking-wider text-[var(--ink-faint)] uppercase">
                  Durée ({estimate.team_size ?? 2} devs)
                </div>
                <div className="mt-0.5 font-mono text-sm font-bold text-[var(--ink)]">
                  ~{estimate.estimated_weeks ?? Math.max(1, Math.ceil(estimate.total_days / 5))} sem. ({estimate.total_days} j/h)
                </div>
              </div>
            </div>

            <button
              type="button"
              onClick={() => setQuoteOpen(true)}
              className="inline-flex items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-3.5 py-2 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97]"
            >
              <FileText className="h-3.5 w-3.5" />
              <span>Devis PDF Pro</span>
            </button>
          </div>
        </div>

        <div className="divide-y divide-[var(--border)] px-4 text-xs">
          {estimate.breakdown.map((line) => (
            <div
              key={line.label}
              className="flex items-center justify-between py-2"
            >
              <span className="text-[var(--ink-muted)]">{line.label}</span>
              <span className="font-mono font-medium text-[var(--ink)] tabular-nums">
                {line.hours} h · {line.amount_fcfa.toLocaleString("fr-FR")} FCFA
              </span>
            </div>
          ))}
        </div>
      </section>

      {/* Team Roster & Auto-Assignment by Email + Filters */}
      <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
        <div className="flex flex-wrap items-center justify-between gap-2 px-4 py-2.5">
          <button
            type="button"
            onClick={() => setRosterOpen((v) => !v)}
            className="inline-flex items-center gap-2 text-xs font-semibold text-[var(--ink)]"
          >
            <Users className="h-3.5 w-3.5 text-[var(--accent)]" />
            <span>Équipe &amp; Assignation par email</span>
            <span className="rounded-full border border-[var(--border)] bg-[var(--bg-subtle)] px-2 py-0.5 font-mono text-[10px] text-[var(--ink-muted)]">
              {assignedCount}/{totalTickets} assignés
            </span>
          </button>

          <div className="flex flex-wrap items-center gap-2">
            {epics.length > 1 && (
              <div className="flex items-center gap-1 text-[11px]">
                <Filter className="h-3 w-3 text-[var(--ink-faint)]" />
                <select
                  aria-label="Filtrer par Epic"
                  value={epicFilter}
                  onChange={(e) => setEpicFilter(e.target.value)}
                  className="rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2 py-1 text-[11px] text-[var(--ink)] focus:outline-none"
                >
                  <option value="all" className="bg-[var(--bg-panel)]">
                    Tous les Epics ({epics.length})
                  </option>
                  {epics.map((ep) => (
                    <option key={ep} value={ep} className="bg-[var(--bg-panel)]">
                      {ep}
                    </option>
                  ))}
                </select>
              </div>
            )}

            {assignees.length > 0 && (
              <select
                aria-label="Filtrer par membre assigné"
                value={assigneeFilter}
                onChange={(e) => setAssigneeFilter(e.target.value)}
                className="rounded-md border border-[var(--border)] bg-[var(--bg-subtle)] px-2 py-1 text-[11px] text-[var(--ink)] focus:outline-none"
              >
                <option value="all" className="bg-[var(--bg-panel)]">
                  Tous les assignés
                </option>
                {assignees.map((em) => (
                  <option key={em} value={em} className="bg-[var(--bg-panel)]">
                    {em}
                  </option>
                ))}
              </select>
            )}
          </div>
        </div>

        {rosterOpen && (
          <div className="space-y-3 border-t border-[var(--border)] bg-[var(--bg-subtle)]/35 p-4 text-xs">
            <div className="grid grid-cols-1 gap-2 sm:grid-cols-12">
              <input
                type="text"
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
                placeholder="Nom complet (ex. Moussa Diop)"
                className="rounded-md border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-4"
              />
              <input
                type="email"
                value={newEmail}
                onChange={(e) => setNewEmail(e.target.value)}
                placeholder="email@equipe.sn"
                className="rounded-md border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-4"
              />
              <select
                value={newRole}
                onChange={(e) => setNewRole(e.target.value)}
                className="rounded-md border border-[var(--border)] bg-[var(--bg-panel)] px-2 py-1.5 text-xs text-[var(--ink)] focus:border-[var(--accent)] focus:outline-none sm:col-span-3"
              >
                {ROLE_OPTIONS.map((r) => (
                  <option key={r} value={r} className="bg-[var(--bg-panel)]">
                    {r}
                  </option>
                ))}
              </select>
              <button
                type="button"
                onClick={handleAddMember}
                title="Ajouter membre"
                className="flex items-center justify-center rounded-md border border-[var(--border-strong)] bg-[var(--bg-panel)] py-1.5 text-[var(--ink)] hover:bg-[var(--bg-hover)] sm:col-span-1"
              >
                <Plus className="h-3.5 w-3.5" />
              </button>
            </div>

            {team.length > 0 && (
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex flex-wrap gap-1.5">
                  {team.map((m) => (
                    <span
                      key={m.email}
                      className="inline-flex items-center gap-1.5 rounded-full border border-[var(--border)] bg-[var(--bg-panel)] px-2.5 py-1 text-[11px]"
                    >
                      <strong className="text-[var(--ink)]">{m.name}</strong>
                      <span className="text-[var(--ink-faint)]">
                        {m.role} · {m.email}
                      </span>
                      <button
                        type="button"
                        onClick={() =>
                          setTeam((prev) =>
                            prev.filter((x) => x.email !== m.email)
                          )
                        }
                        aria-label={`Supprimer ${m.name}`}
                        className="text-[var(--ink-faint)] hover:text-[var(--err)]"
                      >
                        <Trash2 className="h-3 w-3" />
                      </button>
                    </span>
                  ))}
                </div>

                <button
                  type="button"
                  disabled={isAssigning}
                  onClick={() => void handleAutoAssign()}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-[var(--btn-solid-bg)] px-3 py-1.5 text-xs font-semibold text-[var(--btn-solid-fg)] transition-transform hover:bg-[var(--btn-solid-hover)] active:scale-[0.97] disabled:opacity-40"
                >
                  {isAssigning ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <Wand2 className="h-3.5 w-3.5" />
                  )}
                  <span>Auto-assigner par rôle</span>
                </button>
              </div>
            )}

            {assignError && (
              <p className="text-[11px] text-[var(--err)]">{assignError}</p>
            )}
          </div>
        )}
      </section>

      {/* Agile Sprints Pro Cards */}
      <section className="space-y-4">
        {model.sprints.map((sprint) => {
          const filteredTasks = sprint.tasks.filter((t) => {
            if (epicFilter !== "all" && t.epic.trim() !== epicFilter) {
              return false;
            }
            if (
              assigneeFilter !== "all" &&
              t.assignee_email.trim() !== assigneeFilter
            ) {
              return false;
            }
            return true;
          });
          if (filteredTasks.length === 0) return null;

          const sprintHours = filteredTasks.reduce((sum, t) => sum + t.hours, 0);
          const sprintPoints = filteredTasks.reduce(
            (sum, t) => sum + t.story_points,
            0
          );

          return (
            <div
              key={sprint.number}
              className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]"
            >
              <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border)] bg-[var(--bg-subtle)]/60 px-4 py-2.5">
                <div>
                  <span className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
                    <CalendarRange className="h-3.5 w-3.5 text-[var(--accent)]" />
                    Sprint {sprint.number} — {sprint.goal}
                  </span>
                </div>
                <span className="font-mono text-[11px] text-[var(--ink-faint)] tabular-nums">
                  {filteredTasks.length} tickets · {sprintHours} h
                  {sprintPoints > 0 ? ` · ${sprintPoints} pts` : ""}
                </span>
              </div>

              <div className="grid grid-cols-1 divide-y divide-[var(--border)] xl:grid-cols-2 xl:divide-x xl:divide-y">
                {filteredTasks.map((task) => (
                  <article
                    key={`${sprint.number}-${task.key || task.title}`}
                    className="flex flex-col justify-between p-3.5 transition-colors hover:bg-[var(--bg-subtle)]/40"
                  >
                    <div>
                      <div className="flex items-start justify-between gap-2">
                        <div className="flex flex-wrap items-center gap-1.5">
                          {task.key && (
                            <code className="rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 font-mono text-[10px] font-semibold text-[var(--ink)]">
                              {task.key}
                            </code>
                          )}
                          {task.task_type && (
                            <span className="rounded bg-[var(--accent-soft)] px-1.5 py-0.5 font-mono text-[9.5px] font-medium text-[var(--accent)] uppercase">
                              {task.task_type}
                            </span>
                          )}
                          {task.epic && (
                            <span className="truncate text-[10.5px] text-[var(--ink-faint)]">
                              {task.epic}
                            </span>
                          )}
                        </div>
                        <span
                          className={`shrink-0 rounded px-1.5 py-0.5 font-mono text-[10px] font-semibold ${
                            task.priority === "P0"
                              ? "bg-[var(--btn-solid-bg)] text-[var(--btn-solid-fg)]"
                              : "border border-[var(--border)] bg-[var(--bg-subtle)] text-[var(--ink-muted)]"
                          }`}
                        >
                          {task.priority}
                        </span>
                      </div>

                      <h4 className="mt-1.5 text-xs font-semibold text-[var(--ink)]">
                        {task.title}
                      </h4>
                      {task.user_story && (
                        <p className="mt-1 text-[11px] leading-relaxed text-[var(--ink-muted)]">
                          {task.user_story}
                        </p>
                      )}

                      {task.subtasks.length > 0 && (
                        <ul className="mt-2 space-y-1 border-t border-[var(--border)] pt-2 text-[10.5px] text-[var(--ink-muted)]">
                          {task.subtasks.map((sub) => (
                            <li key={sub} className="flex items-start gap-1.5">
                              <CheckSquare className="mt-0.5 h-3 w-3 shrink-0 text-[var(--ok)]" />
                              <span>{sub}</span>
                            </li>
                          ))}
                        </ul>
                      )}
                    </div>

                    <div className="mt-2.5 flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border)] pt-2 font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
                      <div className="flex items-center gap-2">
                        <span>{task.role}</span>
                        <span>· {task.hours} h</span>
                        {task.story_points > 0 && (
                          <span>· {task.story_points} pts</span>
                        )}
                        {task.dependencies.length > 0 && (
                          <span className="inline-flex items-center gap-0.5 text-[var(--ink-muted)]">
                            <Link2 className="h-2.5 w-2.5" />
                            {task.dependencies.join(",")}
                          </span>
                        )}
                      </div>

                      {team.length > 0 ? (
                        <select
                          aria-label={`Assigné pour ${task.key || task.title}`}
                          value={task.assignee_email}
                          disabled={isAssigning}
                          onChange={(e) =>
                            void handleSingleTicketReassign(
                              task.key,
                              e.target.value
                            )
                          }
                          className="max-w-[165px] truncate rounded border border-[var(--border)] bg-[var(--bg-subtle)] px-1.5 py-0.5 text-[10px] text-[var(--ink)] focus:outline-none"
                        >
                          <option value="" className="bg-[var(--bg-panel)]">
                            Non assigné
                          </option>
                          {team.map((m) => (
                            <option
                              key={m.email}
                              value={m.email}
                              className="bg-[var(--bg-panel)]"
                            >
                              {m.name} ({m.email})
                            </option>
                          ))}
                        </select>
                      ) : task.assignee_email ? (
                        <span className="inline-flex items-center gap-1 text-[var(--accent)]">
                          <Mail className="h-2.5 w-2.5" />
                          {task.assignee_email}
                        </span>
                      ) : null}
                    </div>
                  </article>
                ))}
              </div>
            </div>
          );
        })}
      </section>

      {/* REST API Endpoints Table */}
      {model.api_endpoints.length > 0 && (
        <section className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--bg-panel)]">
          <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--bg-subtle)]/60 px-3.5 py-2">
            <span className="flex items-center gap-1.5 text-xs font-bold text-[var(--ink)]">
              <Globe className="h-3.5 w-3.5 text-[var(--accent)]" /> Endpoints
              REST suggérés
            </span>
            <span className="font-mono text-[10px] text-[var(--ink-faint)] tabular-nums">
              {model.api_endpoints.length} routes
            </span>
          </div>
          <div className="divide-y divide-[var(--border)] text-xs">
            {model.api_endpoints.map((ep) => (
              <div
                key={`${ep.method}-${ep.path}`}
                className="flex flex-wrap items-center gap-2.5 px-3.5 py-2"
              >
                <code className="w-14 shrink-0 rounded border border-[var(--accent-border)] bg-[var(--accent-soft)] py-0.5 text-center text-[10px] font-bold text-[var(--accent)]">
                  {ep.method}
                </code>
                <code className="font-mono text-[11px] font-medium text-[var(--ink)]">
                  {ep.path}
                </code>
                <span className="text-[11px] text-[var(--ink-muted)]">
                  {ep.summary}
                </span>
              </div>
            ))}
          </div>
        </section>
      )}

      <QuoteBuilderModal
        open={quoteOpen}
        bundle={bundle}
        workspaceDir={workspaceDir}
        onPreviewInPane={onPreviewPdf}
        onClose={() => setQuoteOpen(false)}
      />
    </div>
  );
}

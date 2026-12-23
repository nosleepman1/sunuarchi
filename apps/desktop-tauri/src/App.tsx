import { useEffect, useState } from "react";
import {
  AlertCircle,
  GitBranch,
  Layers,
  ListTodo,
  Share2,
} from "lucide-react";

import {
  fetchConnectorsStatus,
  fetchProjectArtifacts,
  fetchProjects,
  fetchProviders,
  loadProjectBundle,
  runAgentAnalysis,
} from "./shared/api/bridge";
import type {
  AnalysisBundle,
  ArtifactRecord,
  ConnectorStatus,
  ProjectRecord,
  ProviderInfo,
  ProviderKind,
} from "./shared/schemas/sunuarchi";
import { ProjectSidebar } from "./features/sessions/components/ProjectSidebar";
import { PromptComposer } from "./features/workspace/components/PromptComposer";
import { AgentTracePanel } from "./features/workspace/components/AgentTracePanel";
import { DiagramsView } from "./features/diagrams/components/DiagramsView";
import { SprintsEstimateView } from "./features/sprints/components/SprintsEstimateView";
import { SyncPanel } from "./features/sync/components/SyncPanel";
import { SettingsModal } from "./features/settings/components/SettingsModal";

type WorkbenchTab = "diagrams" | "sprints" | "sync";

export function App() {
  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [connectorsStatus, setConnectorsStatus] = useState<ConnectorStatus[]>(
    []
  );
  const [selectedProvider, setSelectedProvider] = useState<ProviderKind | null>(
    null
  );
  const [projects, setProjects] = useState<ProjectRecord[]>([]);
  const [activeProjectId, setActiveProjectId] = useState<string | null>(null);
  const [archivedArtifacts, setArchivedArtifacts] = useState<ArtifactRecord[]>(
    []
  );

  const [need, setNeed] = useState("");
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [bundle, setBundle] = useState<AnalysisBundle | null>(null);
  const [activeTab, setActiveTab] = useState<WorkbenchTab>("diagrams");
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);

  useEffect(() => {
    void refreshMeta();
  }, []);

  async function refreshMeta(): Promise<void> {
    try {
      const [provList, projList, connList] = await Promise.all([
        fetchProviders(),
        fetchProjects(),
        fetchConnectorsStatus(),
      ]);
      setProviders(provList);
      setProjects(projList);
      setConnectorsStatus(connList);
    } catch {
      // Fallback silencieux si lancé hors Tauri et serveur Axum arrêté
    }
  }

  async function handleRunAnalysis(): Promise<void> {
    setIsLoading(true);
    setError(null);
    setArchivedArtifacts([]);
    try {
      const result = await runAgentAnalysis(need, selectedProvider);
      setBundle(result);
      setActiveProjectId(result.project_id);
      setActiveTab("diagrams");
      await refreshMeta();
    } catch (err) {
      setError(
        err instanceof Error
          ? err.message
          : "Erreur inattendue lors de l'analyse"
      );
    } finally {
      setIsLoading(false);
    }
  }

  async function handleSelectProject(project: ProjectRecord): Promise<void> {
    setActiveProjectId(project.id);
    setError(null);
    try {
      const reloaded = await loadProjectBundle(project.id);
      setBundle(reloaded);
      setArchivedArtifacts([]);
      setActiveTab("diagrams");
    } catch {
      try {
        const items = await fetchProjectArtifacts(project.id);
        setArchivedArtifacts(items);
      } catch {
        setArchivedArtifacts([]);
      }
    }
  }

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-[#F7F5F0] text-[#111827]">
      <ProjectSidebar
        providers={providers}
        selectedProvider={selectedProvider}
        onSelectProvider={setSelectedProvider}
        projects={projects}
        activeProjectId={activeProjectId}
        onSelectProject={(p) => void handleSelectProject(p)}
        onOpenSettings={() => setIsSettingsOpen(true)}
      />

      <main className="grid flex-1 grid-cols-1 gap-4 overflow-hidden p-4 xl:grid-cols-12">
        <div className="flex flex-col gap-4 overflow-y-auto xl:col-span-5">
          <PromptComposer
            need={need}
            onChangeNeed={setNeed}
            onSubmit={() => void handleRunAnalysis()}
            isLoading={isLoading}
          />

          {error && (
            <div className="flex items-start gap-2 rounded-lg border border-[#FECACA] bg-[#FEF2F2] p-3 text-xs text-[#991B1B]">
              <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
              <div>
                <div className="font-semibold">Analyse interrompue</div>
                <p className="mt-0.5">{error}</p>
              </div>
            </div>
          )}

          <AgentTracePanel
            logs={bundle?.step_logs ?? []}
            providerUsed={bundle?.provider_used ?? null}
            clarifications={bundle?.model.clarification_questions ?? []}
            isLoading={isLoading}
          />
        </div>

        <section className="flex flex-col overflow-hidden rounded-lg border border-[#E4E0D6] bg-white xl:col-span-7">
          <header className="flex flex-wrap items-center justify-between gap-2 border-b border-[#E4E0D6] px-4 py-3">
            <div>
              <h2 className="text-sm font-bold text-[#111827]">
                {bundle
                  ? bundle.model.name
                  : "Espace d'architecture & livrables"}
              </h2>
              <p className="text-xs text-[#4B5563]">
                {bundle
                  ? bundle.model.summary
                  : "MCD Merise SVG · UML Mermaid · SQLite validé · PlantUML · StarUML · Sprints"}
              </p>
            </div>

            {bundle && (
              <nav className="flex gap-1" aria-label="Vues projet">
                <TabButton
                  active={activeTab === "diagrams"}
                  onClick={() => setActiveTab("diagrams")}
                  icon={<Layers className="h-3.5 w-3.5" />}
                  label="Diagrammes & SQL"
                />
                <TabButton
                  active={activeTab === "sprints"}
                  onClick={() => setActiveTab("sprints")}
                  icon={<ListTodo className="h-3.5 w-3.5" />}
                  label="Sprints & FCFA"
                />
                <TabButton
                  active={activeTab === "sync"}
                  onClick={() => setActiveTab("sync")}
                  icon={<Share2 className="h-3.5 w-3.5" />}
                  label="Synchroniser"
                />
              </nav>
            )}
          </header>

          <div className="flex-1 overflow-y-auto p-4">
            {bundle ? (
              <>
                {activeTab === "diagrams" && <DiagramsView bundle={bundle} />}
                {activeTab === "sprints" && (
                  <SprintsEstimateView bundle={bundle} />
                )}
                {activeTab === "sync" && (
                  <SyncPanel
                    bundle={bundle}
                    connectorsStatus={connectorsStatus}
                  />
                )}
              </>
            ) : archivedArtifacts.length > 0 ? (
              <div className="space-y-3">
                <div className="text-xs font-semibold text-[#111827]">
                  Artefacts sauvegardés en local ({archivedArtifacts.length})
                </div>
                {archivedArtifacts
                  .filter((a) => a.kind === "merise_mcd_svg")
                  .slice(0, 1)
                  .map((svg) => (
                    <div
                      key={svg.id}
                      className="overflow-auto rounded border border-[#E4E0D6] p-3"
                      dangerouslySetInnerHTML={{ __html: svg.content }}
                    />
                  ))}
                {archivedArtifacts
                  .filter((a) => a.kind === "sql_ddl")
                  .slice(0, 1)
                  .map((sql) => (
                    <pre
                      key={sql.id}
                      className="overflow-auto rounded border border-[#E4E0D6] bg-[#FAF9F6] p-3 text-xs"
                    >
                      {sql.content}
                    </pre>
                  ))}
              </div>
            ) : (
              <div className="flex h-full flex-col items-center justify-center text-center">
                <GitBranch className="h-8 w-8 text-[#D8D3C8]" />
                <h3 className="mt-3 text-sm font-bold text-[#111827]">
                  Prêt à modéliser votre projet Génie Logiciel
                </h3>
                <p className="mt-1 max-w-md text-xs text-[#6B7280]">
                  Saisissez un besoin à gauche (ou choisissez un exemple
                  sénégalais) : nos 4 agents Rust vont concevoir le MCD Merise,
                  les vues UML, valider le SQL dans SQLite, estimer le budget en
                  FCFA et préparer vos sprints Trello / GitHub.
                </p>
              </div>
            )}
          </div>
        </section>
      </main>

      <SettingsModal
        open={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
        onSaved={() => void refreshMeta()}
      />
    </div>
  );
}

interface TabButtonProps {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  label: string;
}

function TabButton({ active, onClick, icon, label }: TabButtonProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`inline-flex items-center gap-1.5 rounded-md border px-2.5 py-1.5 text-xs font-semibold transition-colors ${
        active
          ? "border-[#111827] bg-[#111827] text-white"
          : "border-[#E4E0D6] bg-white text-[#374151] hover:border-[#111827]"
      }`}
    >
      {icon}
      {label}
    </button>
  );
}

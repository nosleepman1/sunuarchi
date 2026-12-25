import { CopyButton } from "@/shared/components/CopyButton";

const OLLAMA_CMD = "ollama pull llama3.1:8b";
const MCP_JSON = `{
  "mcpServers": {
    "sunuarchi": {
      "command": "sunuarchi-mcp.exe",
      "args": []
    }
  }
}`;

export function QuickstartGuide() {
  return (
    <div className="divide-y divide-[var(--border)] border-y border-[var(--border)]">
      <section className="grid grid-cols-1 gap-6 py-9 md:grid-cols-12">
        <div className="md:col-span-3">
          <span className="font-mono text-xs font-medium text-[var(--accent)] tabular-nums">
            ÉTAPE 01
          </span>
          <h2 className="mt-1 text-base font-semibold text-[var(--ink)]">
            Installer et choisir son moteur IA
          </h2>
        </div>
        <div className="space-y-3 text-sm leading-relaxed text-[var(--ink-secondary)] md:col-span-9">
          <p>
            Exécutez l&apos;installateur Windows <code className="font-mono text-xs">SunuArchi_x64-setup.exe</code>.
            Au premier lancement, l&apos;assistant d&apos;accueil propose trois chemins
            immédiats :
          </p>
          <ul className="space-y-1.5 pl-4 text-[13px] list-disc">
            <li>
              <strong className="font-semibold text-[var(--ink)]">Groq (Gratuit)</strong> :
              recommandé pour débuter en 60 secondes avec une clé gratuite sur{" "}
              <code className="font-mono text-xs">console.groq.com</code>.
            </li>
            <li>
              <strong className="font-semibold text-[var(--ink)]">DeepSeek / Gemini / Claude / OpenAI</strong> :
              pour les architectures complexes multi-modules.
            </li>
            <li>
              <strong className="font-semibold text-[var(--ink)]">Ollama (100 % hors-ligne)</strong> :
              détecté automatiquement sur <code className="font-mono text-xs">localhost:11434</code>.
            </li>
          </ul>
        </div>
      </section>

      <section className="grid grid-cols-1 gap-6 py-9 md:grid-cols-12">
        <div className="md:col-span-3">
          <span className="font-mono text-xs font-medium text-[var(--accent)] tabular-nums">
            ÉTAPE 02
          </span>
          <h2 className="mt-1 text-base font-semibold text-[var(--ink)]">
            Connecter GitHub &amp; Trello en 1 clic
          </h2>
        </div>
        <div className="space-y-3 text-sm leading-relaxed text-[var(--ink-secondary)] md:col-span-9">
          <p>
            Dans <strong>Paramètres &rarr; Connexions 1-clic</strong>, cliquez sur{" "}
            <strong>Connecter GitHub</strong> : SunuArchi affiche un code à 8
            caractères, ouvre <code className="font-mono text-xs">github.com/login/device</code> et
            récupère votre liste de dépôts automatiquement.
          </p>
          <p>
            Pour Trello, cliquez sur <strong>Connecter Trello</strong> : une
            redirection locale temporaire (<code className="font-mono text-xs">127.0.0.1</code>)
            enregistre votre jeton localement sans jamais quitter votre poste.
          </p>
        </div>
      </section>

      <section id="ollama" className="grid grid-cols-1 gap-6 py-9 md:grid-cols-12">
        <div className="md:col-span-3">
          <span className="font-mono text-xs font-medium text-[var(--accent)] tabular-nums">
            ÉTAPE 03
          </span>
          <h2 className="mt-1 text-base font-semibold text-[var(--ink)]">
            Travailler sans Internet (Ollama)
          </h2>
        </div>
        <div className="space-y-3 text-sm leading-relaxed text-[var(--ink-secondary)] md:col-span-9">
          <p>
            Installez Ollama puis téléchargez un modèle local. SunuArchi détecte
            automatiquement vos modèles disponibles et exécute l&apos;ensemble du
            pipeline (Merise, SQLite sandbox, sprints) sans connexion réseau.
          </p>
          <div className="flex items-center justify-between gap-3 rounded-[3px] border border-[var(--border-dark)] bg-[var(--bg-ink)] px-4 py-3 text-[var(--ink-on-dark)]">
            <code className="font-mono text-xs">{OLLAMA_CMD}</code>
            <CopyButton value={OLLAMA_CMD} inverted />
          </div>
        </div>
      </section>

      <section id="mcp" className="grid grid-cols-1 gap-6 py-9 md:grid-cols-12">
        <div className="md:col-span-3">
          <span className="font-mono text-xs font-medium text-[var(--accent)] tabular-nums">
            MCP STDIO
          </span>
          <h2 className="mt-1 text-base font-semibold text-[var(--ink)]">
            Intégration Claude Code, Cursor &amp; Antigravity
          </h2>
        </div>
        <div className="space-y-3 text-sm leading-relaxed text-[var(--ink-secondary)] md:col-span-9">
          <p>
            Ajoutez l&apos;entrée suivante dans la configuration MCP de votre IDE
            pour exposer les outils <code className="font-mono text-xs">analyze_need</code>,{" "}
            <code className="font-mono text-xs">validate_sql</code> et{" "}
            <code className="font-mono text-xs">sync_connectors</code> :
          </p>
          <div className="overflow-hidden rounded-[3px] border border-[var(--border-dark)] bg-[var(--bg-ink)] text-[var(--ink-on-dark)]">
            <div className="flex items-center justify-between border-b border-[var(--border-dark)] px-4 py-2">
              <span className="font-mono text-[11px] text-[var(--ink-on-dark-muted)]">
                mcp_config.json
              </span>
              <CopyButton value={MCP_JSON} inverted />
            </div>
            <pre className="overflow-x-auto p-4 font-mono text-xs leading-relaxed">
              {MCP_JSON}
            </pre>
          </div>
        </div>
      </section>
    </div>
  );
}

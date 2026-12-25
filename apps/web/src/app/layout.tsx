import type { Metadata } from "next";
import {
  DM_Sans,
  JetBrains_Mono,
  Plus_Jakarta_Sans,
} from "next/font/google";

import { SiteFooter } from "@/shared/components/SiteFooter";
import { SiteHeader } from "@/shared/components/SiteHeader";
import "./globals.css";

const displaySans = Plus_Jakarta_Sans({
  subsets: ["latin"],
  weight: ["500", "600", "700"],
  variable: "--font-jakarta",
  display: "swap",
});

const bodySans = DM_Sans({
  subsets: ["latin"],
  weight: ["400", "500", "600"],
  variable: "--font-dm-sans",
  display: "swap",
});

const codeMono = JetBrains_Mono({
  subsets: ["latin"],
  weight: ["400", "500"],
  variable: "--font-jetbrains",
  display: "swap",
});

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem("sunuarchi_web_theme");if(t==="dark"||t==="light"){document.documentElement.dataset.theme=t;}else if(window.matchMedia("(prefers-color-scheme: dark)").matches){document.documentElement.dataset.theme="dark";}else{document.documentElement.dataset.theme="light";}}catch(e){document.documentElement.dataset.theme="light";}})();`;

export const metadata: Metadata = {
  title: {
    default: "SunuArchi — L'atelier multi-agents d'architecture logicielle",
    template: "%s · SunuArchi",
  },
  description:
    "Transformez un besoin métier en MCD Merise vectoriel, diagrammes UML, schéma SQLite vérifié en sandbox et sprints synchronisés sur GitHub, Trello, ClickUp et Slack.",
  keywords: [
    "SunuArchi",
    "Merise",
    "MCD",
    "UML",
    "SQLite",
    "MCP",
    "Rust",
    "Tauri",
    "Génie logiciel",
    "Architecture logicielle",
  ],
  openGraph: {
    title: "SunuArchi — L'architecture logicielle vérifiée, du brief au schéma SQL",
    description:
      "Application Desktop Rust, serveur MCP natif et extension VS Code. 4 agents spécialisés, validation SQLite réelle et exécution locale-first.",
    type: "website",
    locale: "fr_FR",
  },
};

interface RootLayoutProps {
  readonly children: React.ReactNode;
}

export default function RootLayout({ children }: RootLayoutProps) {
  return (
    <html
      lang="fr"
      suppressHydrationWarning
      className={`${displaySans.variable} ${bodySans.variable} ${codeMono.variable}`}
    >
      <head>
        <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      </head>
      <body className="min-h-screen bg-[var(--bg)] text-[var(--ink)] antialiased selection:bg-[var(--btn-primary-bg)] selection:text-[var(--btn-primary-ink)]">
        <a
          href="#contenu-principal"
          className="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-50 focus:rounded-full focus:bg-[var(--btn-primary-bg)] focus:px-4 focus:py-2 focus:text-xs focus:font-medium focus:text-[var(--btn-primary-ink)]"
        >
          Aller au contenu principal
        </a>
        <SiteHeader />
        <main id="contenu-principal">{children}</main>
        <SiteFooter />
      </body>
    </html>
  );
}

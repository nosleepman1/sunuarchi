import type { Metadata } from "next";
import {
  IBM_Plex_Mono,
  Instrument_Serif,
  Plus_Jakarta_Sans,
} from "next/font/google";

import { SiteFooter } from "@/shared/components/SiteFooter";
import { SiteHeader } from "@/shared/components/SiteHeader";
import "./globals.css";

const displaySerif = Instrument_Serif({
  subsets: ["latin"],
  weight: ["400"],
  style: ["normal", "italic"],
  variable: "--font-display",
  display: "swap",
});

const bodySans = Plus_Jakarta_Sans({
  subsets: ["latin"],
  weight: ["400", "500", "600", "700"],
  variable: "--font-body",
  display: "swap",
});

const codeMono = IBM_Plex_Mono({
  subsets: ["latin"],
  weight: ["400", "500", "600"],
  variable: "--font-code",
  display: "swap",
});

export const metadata: Metadata = {
  title: {
    default: "SunuArchi — Atelier d'ingénierie logicielle multi-agents",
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
      className={`${displaySerif.variable} ${bodySans.variable} ${codeMono.variable}`}
    >
      <body className="min-h-screen bg-[var(--bg)] text-[var(--ink)] antialiased selection:bg-[var(--accent)] selection:text-[var(--accent-ink)]">
        <a
          href="#contenu-principal"
          className="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-50 focus:rounded-[3px] focus:bg-[var(--bg-ink)] focus:px-3 focus:py-2 focus:text-xs focus:font-medium focus:text-[var(--ink-on-dark)]"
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

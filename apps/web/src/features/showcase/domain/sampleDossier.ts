import {
  ShowcaseDossierSchema,
  type ShowcaseDossier,
} from "@/features/showcase/schemas/showcase.schema";

const RAW_DOSSIER = {
  projectName: "MedLink — Gestion de Clinique & Rendez-vous",
  brief:
    "Conçois une application de gestion de clinique : patients, médecins par spécialité, prise de rendez-vous sans chevauchement, dossiers médicaux, facturation et paiements Mobile Money.",
  providerLabel: "DeepSeek-V3 · Validation SQLite PRAGMA foreign_keys = ON",
  latencyMs: 3840,
  entitiesCount: 5,
  tablesValidated: 5,
  totalDays: 28,
  estimateMinFcfa: 2_450_000,
  estimateMaxFcfa: 3_600_000,
  architectureStyle: "Monolithe Modulaire Hexagonale (Clean Architecture)",
  cachingStrategy:
    "Redis 7 pour créneaux disponibles (TTL 60 s, invalidation à la réservation), sessions RBAC et rate-limiting OTP. Paiements Mobile Money et dossiers médicaux exclus du cache (ACID PostgreSQL strict).",
  techLayers: [
    {
      layer: "Frontend Web",
      technology: "Next.js 15 + TypeScript + Tailwind",
      rationale: "SSR rapide pour le portail patient et back-office clinique réactif.",
      rejectedAlternative: "SPA React seule (SEO & temps de chargement initial moindres)",
    },
    {
      layer: "Backend API",
      technology: "NestJS (Modulaire) + OpenAPI 3.1",
      rationale: "Guards RBAC stricts par spécialité, webhooks Wave/OM idempotents et contrats typés.",
      rejectedAlternative: "Microservices distribués (sur-ingénierie pour 1 clinique)",
    },
    {
      layer: "Base de données",
      technology: "PostgreSQL 16 + Prisma ORM",
      rationale: "Intégrité référentielle forte et contrainte UNIQUE anti-chevauchement sur l'agenda.",
      rejectedAlternative: "MongoDB (relations médicales & facturation fortement transactionnelles)",
    },
    {
      layer: "Cache & Files",
      technology: "Redis 7 + BullMQ",
      rationale: "Verrous courts sur créneaux, rappels SMS/WhatsApp asynchrones et rate-limiting.",
      rejectedAlternative: "Cache en mémoire Node.js (perdu au redémarrage / non partagé)",
    },
  ],
  readyToCodeSnippet: `# AGENTS.md — MedLink (généré par SunuArchi)

## 1. Architecture & Règles non négociables
- Style : Monolithe Modulaire · PostgreSQL 16 + Prisma · Redis 7
- Anti-conflit : UNIQUE(id_medecin, date_heure) appliqué en base ET verrou court Redis
- Paiements Wave / Orange Money : idempotency_key obligatoire, zéro cache sur transactions

## 2. Fichiers générés dans le pack Ready-to-Code
- AGENTS.md & CLAUDE.md     → Garde-fous pour Antigravity, Claude Code & Codex
- ARCHITECTURE.md           → Stack, stratégie Redis, 5 ADR & budget Cloud FCFA
- prisma/schema.prisma      → 5 modèles 3FN + relations prêts pour prisma migrate
- openapi.yaml              → Contrat REST OpenAPI 3.1.0 typé
- BACKLOG.md                → 3 sprints, tickets chiffrés & critères d'acceptation`,
  sqlDdl: `PRAGMA foreign_keys = ON;

CREATE TABLE patient (
  id_patient      TEXT PRIMARY KEY,
  nom_complet     TEXT NOT NULL,
  telephone       TEXT NOT NULL UNIQUE,
  date_naissance  TEXT NOT NULL,
  groupe_sanguin  TEXT
);

CREATE TABLE medecin (
  id_medecin      TEXT PRIMARY KEY,
  nom_complet     TEXT NOT NULL,
  specialite      TEXT NOT NULL,
  tarif_fcfa      INTEGER NOT NULL CHECK (tarif_fcfa > 0)
);

CREATE TABLE rendez_vous (
  id_rdv          TEXT PRIMARY KEY,
  id_patient      TEXT NOT NULL REFERENCES patient(id_patient) ON DELETE RESTRICT,
  id_medecin      TEXT NOT NULL REFERENCES medecin(id_medecin) ON DELETE RESTRICT,
  date_heure      TEXT NOT NULL,
  statut          TEXT NOT NULL CHECK (statut IN ('PLANIFIE','HONORE','ANNULE')),
  UNIQUE (id_medecin, date_heure)
);

CREATE TABLE consultation (
  id_consultation TEXT PRIMARY KEY,
  id_rdv          TEXT NOT NULL UNIQUE REFERENCES rendez_vous(id_rdv) ON DELETE CASCADE,
  diagnostic      TEXT NOT NULL,
  ordonnance      TEXT,
  cree_le         TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE paiement (
  id_paiement     TEXT PRIMARY KEY,
  id_consultation TEXT NOT NULL REFERENCES consultation(id_consultation) ON DELETE RESTRICT,
  montant_fcfa    INTEGER NOT NULL CHECK (montant_fcfa > 0),
  canal           TEXT NOT NULL CHECK (canal IN ('WAVE','ORANGE_MONEY','ESPECES','CARTE')),
  statut          TEXT NOT NULL CHECK (statut IN ('EN_ATTENTE','CONFIRME','ECHOUE'))
);`,
  umlMermaid: `classDiagram
  class Patient {
    +UUID id_patient
    +String nom_complet
    +String telephone
    +Date date_naissance
  }
  class Medecin {
    +UUID id_medecin
    +String nom_complet
    +String specialite
    +Integer tarif_fcfa
  }
  class RendezVous {
    +UUID id_rdv
    +DateTime date_heure
    +StatutRdv statut
  }
  class Consultation {
    +UUID id_consultation
    +Text diagnostic
    +Text ordonnance
  }
  class Paiement {
    +UUID id_paiement
    +Integer montant_fcfa
    +CanalPaiement canal
  }

  Patient "1" --> "0..*" RendezVous : sollicite
  Medecin "1" --> "0..*" RendezVous : assure
  RendezVous "1" --> "0..1" Consultation : produit
  Consultation "1" --> "1..*" Paiement : declenche`,
  sprints: [
    {
      number: 1,
      title: "Sprint 1 — Socle données, Auth & Patients",
      goal: "Initialiser le schéma SQLite/PostgreSQL validé, les rôles RBAC et le registre patients.",
      durationDays: 10,
      tasks: [
        { code: "GL-01", title: "Migrations DDL & contraintes d'unicité", priority: "P0", hours: 10 },
        { code: "GL-02", title: "Authentification sécurisée médecins & secrétariat", priority: "P0", hours: 14 },
        { code: "GL-03", title: "Fiche patient & recherche par téléphone", priority: "P1", hours: 12 },
      ],
    },
    {
      number: 2,
      title: "Sprint 2 — Agenda anti-conflit & Consultations",
      goal: "Empêcher les doubles réservations et tracer les diagnostics cliniques.",
      durationDays: 10,
      tasks: [
        { code: "GL-04", title: "Moteur de créneaux UNIQUE(id_medecin, date_heure)", priority: "P0", hours: 16 },
        { code: "GL-05", title: "Saisie consultation & édition d'ordonnance PDF", priority: "P1", hours: 14 },
      ],
    },
    {
      number: 3,
      title: "Sprint 3 — Paiements Mobile Money & Reporting",
      goal: "Intégrer Wave / Orange Money avec rapprochement comptable et journal d'audit.",
      durationDays: 8,
      tasks: [
        { code: "GL-06", title: "Webhooks Wave / Orange Money & idempotence", priority: "P0", hours: 16 },
        { code: "GL-07", title: "Tableau journalier des recettes & tests E2E", priority: "P2", hours: 12 },
      ],
    },
  ],
};

export const SAMPLE_DOSSIER: ShowcaseDossier =
  ShowcaseDossierSchema.parse(RAW_DOSSIER);

/**
 * Nyelvfüggetlen alapadatok és közös típusok.
 * A magyar és angol szövegek a `lib/i18n/` mappában vannak (hu.ts, en.ts).
 */

export const build = {
  id: "13.40",
  chapter: 2,
  season: 3,
  seasonName: "Chapter 2 Season 3",
  cl: "14113327",
  unreal: "4.25",
  platforms: ["Windows", "macOS"],
} as const;

/* ---------- Közös típusok ---------- */

export type PillarIcon = "terminal" | "server" | "globe";
export type StatusTone = "active" | "next" | "planned";
export type StepStatus = "done" | "current" | "next" | "planned";

export type Pillar = {
  step: string;
  phase: string;
  title: string;
  description: string;
  status: string;
  tone: StatusTone;
  icon: PillarIcon;
  tags: string[];
};

export type RoadmapStep = {
  title: string;
  detail: string;
  status: StepStatus;
};

export type RoadmapPhase = {
  phase: "A" | "B" | "C";
  title: string;
  summary: string;
  status: string;
  tone: StatusTone;
  steps: RoadmapStep[];
};

export type FaqItem = {
  question: string;
  answer: string;
};

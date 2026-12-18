import type { FaqItem, Pillar, RoadmapPhase, StepStatus } from "@/lib/content";

export type HeroCopy = {
  badge: string;
  titleLead: string;
  titleAccent: string;
  titleTail: string;
  bodyBefore: string;
  bodyBrand: string;
  bodyMid: string;
  bodyAccent: string;
  bodyAfter: string;
  primaryCta: string;
  secondaryCta: string;
  legal: string;
  launcherStatus: string;
  previewLabel: string;
  previewTitle: string;
  targetLabel: string;
  seasonName: string;
  supported: string;
  engineLabel: string;
  platformLabel: string;
  progressPhase: string;
  progressCount: string;
  checklist: string[];
  nextStep: string;
  launchButton: string;
  launchTag: string;
};

export type NewsCopy = {
  eyebrow: string;
  titleLead: string;
  titleAccent: string;
  lead: string;
  allLink: string;
  readMore: string;
  back: string;
  team: string;
  phase: string;
  sourceLabel: string;
  sourceApi: string;
  sourceLocal: string;
  updatedLabel: string;
  moreTitle: string;
};

export type DownloadStep = {
  text: string;
  code?: string;
};

export type DownloadCopy = {
  eyebrow: string;
  title: string;
  lead: string;
  sourceTitle: string;
  sourceBadge: string;
  sourceDescription: string;
  requirementsTitle: string;
  requirements: string[];
  stepsTitle: string;
  steps: DownloadStep[];
  bundleNote: string;
  sourceNote: string;
  installerTitle: string;
  installerBadge: string;
  installerVersion: string;
  installerDescription: string;
  installerDownload: string;
  installerMsi: string;
  installerChecksums: string;
  installerReleaseNotes: string;
  installerNote: string;
  featuresTitle: string;
  features: string[];
  limitsTitle: string;
  limits: string[];
  helpTitle: string;
  helpText: string;
  helpFaq: string;
  helpNews: string;
};

export type Dictionary = {
  meta: {
    title: string;
    description: string;
    ogDescription: string;
    ogLocale: string;
    keywords: string[];
  };
  nav: {
    home: string;
    path: string;
    why: string;
    status: string;
    news: string;
    download: string;
    faq: string;
    mainLabel: string;
    mobileLabel: string;
    footerLabel: string;
    openMenu: string;
    closeMenu: string;
    languageLabel: string;
    switchTo: string;
    launcherBadge: string;
  };
  hero: HeroCopy;
  pillars: {
    eyebrow: string;
    titleLead: string;
    titleAccent: string;
    lead: string;
    note: string;
    items: Pillar[];
  };
  why: {
    eyebrow: string;
    titleLead: string;
    titleAccent: string;
    lead: string;
    targetLabel: string;
    specs: { build: string; cl: string; engine: string; platform: string };
    reasons: { title: string; text: string }[];
    note: string;
  };
  roadmap: {
    eyebrow: string;
    titleLead: string;
    titleAccent: string;
    lead: string;
    statusLabels: Record<StepStatus, string>;
    phases: RoadmapPhase[];
  };
  news: NewsCopy;
  faq: {
    eyebrow: string;
    titleLead: string;
    titleAccent: string;
    lead: string;
    allLink: string;
    items: FaqItem[];
  };
  cta: {
    badge: string;
    titleLead: string;
    titleAccent: string;
    titleTail: string;
    text: string;
    primary: string;
    secondary: string;
  };
  footer: {
    description: string;
    legalLabel: string;
    legalText: string;
    copyright: string;
    github: string;
    built: string;
  };
  newsPage: {
    eyebrow: string;
    title: string;
    lead: string;
  };
  faqPage: {
    eyebrow: string;
    title: string;
    lead: string;
  };
  downloadPage: DownloadCopy;
  notFound: {
    eyebrow: string;
    title: string;
    lead: string;
    home: string;
    news: string;
  };
};

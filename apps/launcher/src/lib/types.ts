/**
 * A Rust oldal (starless-core / src-tauri) által küldött adatok típusai.
 * A `BuildInfo` a starless-core szerializációját tükrözi (snake_case),
 * a launcher-specifikus struktúrák camelCase mezőket használnak.
 */

export type BuildInfo = {
  id: string;
  chapter: number;
  season: number;
  season_name: string;
  cl: number;
  unreal: string;
  platforms: string[];
  is_target: boolean;
};

export type Profile = {
  id: string;
  name: string;
  path: string;
  executable: string | null;
  extraArgs: string;
  buildId: string | null;
  isTarget: boolean;
};

export type AppSettings = {
  profiles: Profile[];
  selectedProfileId: string | null;
};

export type LauncherSnapshot = {
  target: BuildInfo;
  settings: AppSettings;
  running: string[];
  settingsPath: string;
  appVersion: string;
};

export type ScannedBuild = {
  path: string;
  executable: string | null;
  buildId: string | null;
  isTarget: boolean;
};

export type LaunchResult = {
  snapshot: LauncherSnapshot;
  pid: number;
  executable: string;
  args: string[];
};

export type LogLevel = "info" | "success" | "warn" | "error";

export type LogEntry = {
  id: number;
  time: string;
  level: LogLevel;
  message: string;
};

/* ---------- Hírek (Starless API / beépített tartalom) ---------- */

export type LocalizedText = {
  hu: string;
  en: string;
};

export type LocalizedParagraphs = {
  hu: string[];
  en: string[];
};

export type NewsItem = {
  id: string;
  date: string;
  tag: LocalizedText;
  slug: LocalizedText;
  title: LocalizedText;
  excerpt: LocalizedText;
  body: LocalizedParagraphs;
};

export type NewsCatalog = {
  updated: string;
  items: NewsItem[];
};

export type NewsSource = "api" | "local";

export type NewsFeed = NewsCatalog & {
  source: NewsSource;
  apiUrl: string;
  /** Az API-ból érkező célverzió-metaadatok (`/api/v1/meta`), ha az API elérhető. */
  meta?: BuildInfo;
  /** Csak akkor van kitöltve, ha az API nem érhető el és a helyi tartalomra estünk vissza. */
  apiError?: string;
};

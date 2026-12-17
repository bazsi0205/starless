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

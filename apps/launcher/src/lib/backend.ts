import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

import type {
  BuildInfo,
  LaunchResult,
  LauncherSnapshot,
  LocalActionReport,
  LocalStatus,
  NewsCatalog,
  NewsFeed,
  NewsItem,
  Profile,
  ScannedBuild,
} from "./types";

/**
 * Minden backend-hívás egy helyen.
 *
 * Ha valódi Tauri ablakban futunk, a Rust parancsokat hívja (`invoke`).
 * Böngészős előnézetben (`npm run dev`, Tauri nélkül) egy egyszerű demó
 * implementációt használ, hogy a felület kipróbálható legyen. Élesben
 * soha nem a demó ág fut, mert a Tauri mindig injektálja a
 * `__TAURI_INTERNALS__` objektumot.
 */
export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/* ------------------------------------------------------------------ */
/* Demó mód (csak böngészős előnézethez)                               */
/* ------------------------------------------------------------------ */

const DEMO_TARGET: BuildInfo = {
  id: "13.40",
  chapter: 2,
  season: 3,
  season_name: "Chapter 2 Season 3",
  cl: 14113327,
  unreal: "4.25",
  platforms: ["Windows", "macOS"],
  is_target: true,
};

const DEMO_ROOT = "C:\\Games\\Fortnite-13.40";
const DEMO_EXE = `${DEMO_ROOT}\\FortniteGame\\Binaries\\Win64\\FortniteClient-Win64-Shipping.exe`;

const demoState: LauncherSnapshot = {
  target: DEMO_TARGET,
  settings: {
    profiles: [
      {
        id: "demo-1",
        name: "Fortnite 13.40",
        path: DEMO_ROOT,
        executable: DEMO_EXE,
        extraArgs: "",
        buildId: "13.40",
        isTarget: true,
      },
    ],
    selectedProfileId: "demo-1",
    local: {
      enabled: false,
      kitPath: null,
      withClient: false,
    },
  },
  running: [],
  settingsPath: "C:\\Users\\Demo\\AppData\\Roaming\\hu.starless.launcher\\settings.json",
  appVersion: "0.1.0 · böngészős előnézet",
};

const DEMO_KIT_ROOT = "C:\\Users\\Demo\\starless-b1";
let demoLocalServices = false;

function demoLocalStatus(): LocalStatus {
  const kitPath = demoState.settings.local.kitPath ?? DEMO_KIT_ROOT;
  return {
    kitPath,
    kitExists: true,
    ready: true,
    backendReady: true,
    missing: [],
    mongodbRunning: demoLocalServices,
    backendPortOpen: demoLocalServices,
    backendHealthy: demoLocalServices,
    xmppPortOpen: demoLocalServices,
    servicesRunning: demoLocalServices,
    mongodPid: demoLocalServices ? 5200 : null,
    backendPid: demoLocalServices ? 6100 : null,
  };
}

function demoDelay(ms = 220): Promise<void> {
  return new Promise((resolve) => {
    window.setTimeout(resolve, ms);
  });
}

function cloneSnapshot(): LauncherSnapshot {
  return structuredClone(demoState);
}

function demoScan(path: string): ScannedBuild {
  const trimmed = path.trim();
  if (!trimmed) {
    throw "Add meg a Fortnite mappájának útvonalát.";
  }
  const normalized = trimmed.replace(/\//g, "\\");
  const lower = normalized.toLowerCase();
  // Böngészőben nem tudjuk fájlrendszert olvasni: a "fortnite" szóból és a
  // verziószámból következtetünk, hogy a felület minden állapota kipróbálható legyen.
  const looksLikeFortnite =
    lower.includes("fortnite") || lower.endsWith("fortniteclient-win64-shipping.exe");
  const root = lower.endsWith(".exe")
    ? normalized.slice(0, normalized.lastIndexOf("\\"))
    : normalized;
  const match = normalized.match(/(?:^|[^0-9a-z])(\d{1,2}\.\d{1,2})(?:[^0-9a-z]|$)/i);
  const buildId = match ? match[1] : null;

  return {
    path: root,
    executable: looksLikeFortnite
      ? `${root}\\FortniteGame\\Binaries\\Win64\\FortniteClient-Win64-Shipping.exe`
      : null,
    buildId,
    isTarget: buildId === "13.40",
  };
}

/* ------------------------------------------------------------------ */
/* Publikus API                                                        */
/* ------------------------------------------------------------------ */

export async function loadSnapshot(): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay(150);
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("get_snapshot");
}

export async function scanPath(path: string): Promise<ScannedBuild> {
  if (!isTauri) {
    await demoDelay(260);
    return demoScan(path);
  }
  return invoke<ScannedBuild>("scan_path", { path });
}

export async function addProfile(
  name: string,
  path: string,
): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay();
    const scan = demoScan(path);
    if (!scan.executable) {
      throw "Ebben a mappában nem található FortniteClient-Win64-Shipping.exe. Válaszd ki a Fortnite telepítési mappáját, vagy közvetlenül a játék exe-jét.";
    }
    const duplicate = demoState.settings.profiles.some(
      (profile) => profile.path.toLowerCase() === scan.path.toLowerCase(),
    );
    if (duplicate) {
      throw "Ez a mappa már szerepel a profilok között.";
    }
    const fallbackName =
      scan.path.split("\\").filter(Boolean).pop() ?? "Fortnite";
    const profile: Profile = {
      id: `demo-${Date.now()}`,
      name: name.trim() || (scan.buildId ? `Fortnite ${scan.buildId}` : fallbackName),
      path: scan.path,
      executable: scan.executable,
      extraArgs: "",
      buildId: scan.buildId,
      isTarget: scan.isTarget,
    };
    demoState.settings.profiles.push(profile);
    demoState.settings.selectedProfileId = profile.id;
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("add_profile", { name, path });
}

export async function updateProfile(
  id: string,
  name: string,
  extraArgs: string,
): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay(120);
    const profile = demoState.settings.profiles.find((item) => item.id === id);
    if (!profile) throw "A profil nem található.";
    if (!name.trim()) throw "A profil neve nem lehet üres.";
    profile.name = name.trim();
    profile.extraArgs = extraArgs.trim();
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("update_profile", { id, name, extraArgs });
}

export async function rescanProfile(id: string): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay(180);
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("rescan_profile", { id });
}

export async function removeProfile(id: string): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay(120);
    if (demoState.running.includes(id)) {
      throw "A profil fut, előbb állítsd le a játékot.";
    }
    demoState.settings.profiles = demoState.settings.profiles.filter(
      (profile) => profile.id !== id,
    );
    if (demoState.settings.selectedProfileId === id) {
      demoState.settings.selectedProfileId =
        demoState.settings.profiles[0]?.id ?? null;
    }
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("remove_profile", { id });
}

export async function selectProfile(id: string): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay(60);
    if (!demoState.settings.profiles.some((profile) => profile.id === id)) {
      throw "A profil nem található.";
    }
    demoState.settings.selectedProfileId = id;
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("select_profile", { id });
}

export async function launchProfile(id: string): Promise<LaunchResult> {
  if (!isTauri) {
    await demoDelay(900);
    const profile = demoState.settings.profiles.find((item) => item.id === id);
    if (!profile) throw "A profil nem található.";
    if (!profile.executable) {
      throw "Nem található a játék futtatható fájlja (FortniteClient-Win64-Shipping.exe).";
    }
    if (demoState.running.includes(id)) throw "Ez a profil már fut.";
    demoState.running = [...demoState.running, id];
    const local = demoState.settings.local;
    let localInfo: LaunchResult["local"] = null;
    if (local.enabled) {
      const wasRunning = demoLocalServices;
      demoLocalServices = true;
      const kitPath = local.kitPath ?? DEMO_KIT_ROOT;
      const dlls = ["Tellurium.dll", "Erbium.dll"];
      if (local.withClient) dlls.push("ErbiumClient.dll");
      localInfo = {
        kitPath,
        backendSteps: wasRunning
          ? [
              "MongoDB már fut (127.0.0.1:27017).",
              "Reload Backend már fut és válaszol (127.0.0.1:3551).",
            ]
          : [
              "MongoDB elindult (PID 5200, 127.0.0.1:27017).",
              "Reload Backend elindult (PID 6100, HTTP 127.0.0.1:3551, XMPP/matchmaker 80).",
            ],
        injected: dlls.map((name) => `${kitPath}\\dist\\${name}`),
        injectError: null,
      };
    }
    return {
      snapshot: cloneSnapshot(),
      pid: 4200 + Math.floor(Math.random() * 600),
      executable: profile.executable,
      args: profile.extraArgs.split(/\s+/).filter(Boolean),
      local: localInfo,
    };
  }
  return invoke<LaunchResult>("launch_profile", { id });
}

export async function stopProfile(id: string): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay(200);
    if (!demoState.running.includes(id)) throw "Ez a profil éppen nem fut.";
    demoState.running = demoState.running.filter((item) => item !== id);
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("stop_profile", { id });
}

export async function getRunningProfiles(): Promise<string[]> {
  if (!isTauri) {
    return [...demoState.running];
  }
  return invoke<string[]>("get_running_profiles");
}

/* ------------------------------------------------------------------ */
/* Starless Local (B1 helyi szerver készlet)                          */
/* ------------------------------------------------------------------ */

export async function getLocalStatus(): Promise<LocalStatus> {
  if (!isTauri) {
    await demoDelay(40);
    return demoLocalStatus();
  }
  return invoke<LocalStatus>("get_local_status");
}

export async function setLocalSettings(
  enabled: boolean,
  kitPath: string | null,
  withClient: boolean,
): Promise<LauncherSnapshot> {
  if (!isTauri) {
    await demoDelay(80);
    demoState.settings.local = {
      enabled,
      kitPath: kitPath?.trim() ? kitPath.trim() : null,
      withClient,
    };
    return cloneSnapshot();
  }
  return invoke<LauncherSnapshot>("set_local_settings", {
    enabled,
    kitPath,
    withClient,
  });
}

export async function startLocalBackend(): Promise<LocalActionReport> {
  if (!isTauri) {
    await demoDelay(600);
    const alreadyRunning = demoLocalServices;
    demoLocalServices = true;
    return {
      status: demoLocalStatus(),
      steps: alreadyRunning
        ? ["A helyi szerver már fut (demó)."]
        : [
            "MongoDB elindult (PID 5200, 127.0.0.1:27017).",
            "Reload Backend elindult (PID 6100, HTTP 127.0.0.1:3551, XMPP/matchmaker 80).",
          ],
    };
  }
  return invoke<LocalActionReport>("start_local_backend");
}

export async function stopLocalBackend(): Promise<LocalActionReport> {
  if (!isTauri) {
    await demoDelay(300);
    const wasRunning = demoLocalServices;
    demoLocalServices = false;
    return {
      status: demoLocalStatus(),
      steps: wasRunning
        ? ["Reload Backend leállítva (PID 6100).", "MongoDB leállítva (PID 5200)."]
        : ["A helyi szerver éppen nem fut (demó)."],
    };
  }
  return invoke<LocalActionReport>("stop_local_backend");
}

/** Tallózó a Starless B1 készletmappa kiválasztásához. */
export async function pickKitDirectory(): Promise<string | null> {
  if (!isTauri) {
    await demoDelay(150);
    return DEMO_KIT_ROOT;
  }
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Válaszd ki a Starless B1 készlet mappáját (starless-b1)",
  });
  return typeof selected === "string" ? selected : null;
}

/* ------------------------------------------------------------------ */
/* Hírek – Starless API, hiba esetén beépített tartalom                */
/* ------------------------------------------------------------------ */

/** A Starless API alapcíme. Build időben a `VITE_STARLESS_API_URL`-lel átírható. */
export const API_BASE_URL = (
  (import.meta.env.VITE_STARLESS_API_URL as string | undefined)?.trim() ||
  "http://127.0.0.1:8080"
).replace(/\/+$/, "");

const NEWS_TIMEOUT_MS = 2500;

const DEMO_NEWS: NewsCatalog = {
  updated: "2026-12-16",
  items: [
    {
      id: "preview-mode",
      date: "2026-12-16",
      tag: { hu: "Launcher", en: "Launcher" },
      slug: { hu: "bongeszos-elonezet", en: "browser-preview" },
      title: {
        hu: "Böngészős előnézet – demó hír",
        en: "Browser preview – demo news",
      },
      excerpt: {
        hu: "Ez a launcher demó módja böngészőben. Valódi Tauri ablakban az API-ból vagy a beépített hírekből dolgozik.",
        en: "This is the launcher's demo mode in a browser. In the real Tauri window it uses the API or the embedded news.",
      },
      body: {
        hu: [
          "A Starless Launcher valódi futtatása: `npm run tauri dev` a launcher mappájában, vagy a telepített Starless alkalmazás.",
          "Ha a Starless API fut (http://127.0.0.1:8080), a hírek onnan érkeznek; különben a launcherbe épített tartalom jelenik meg.",
        ],
        en: [
          "Run the real Starless Launcher with `npm run tauri dev` or the installed Starless app.",
          "When the Starless API is running (http://127.0.0.1:8080), news comes from it; otherwise the embedded content is shown.",
        ],
      },
    },
  ],
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === "string");
}

function isLocalizedText(value: unknown): boolean {
  return (
    isRecord(value) &&
    typeof value.hu === "string" &&
    typeof value.en === "string"
  );
}

function isNewsItem(value: unknown): value is NewsItem {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.date === "string" &&
    isLocalizedText(value.tag) &&
    isLocalizedText(value.slug) &&
    isLocalizedText(value.title) &&
    isLocalizedText(value.excerpt) &&
    isRecord(value.body) &&
    isStringArray(value.body.hu) &&
    isStringArray(value.body.en)
  );
}

function isNewsCatalog(value: unknown): value is NewsCatalog {
  return (
    isRecord(value) &&
    typeof value.updated === "string" &&
    Array.isArray(value.items) &&
    value.items.every(isNewsItem)
  );
}

function isBuildInfo(value: unknown): value is BuildInfo {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.chapter === "number" &&
    typeof value.season === "number" &&
    typeof value.season_name === "string" &&
    typeof value.cl === "number" &&
    typeof value.unreal === "string" &&
    isStringArray(value.platforms) &&
    typeof value.is_target === "boolean"
  );
}

function newsErrorMessage(error: unknown): string {
  if (error instanceof DOMException && error.name === "AbortError") {
    return "időtúllépés";
  }
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
}

async function fetchApi(): Promise<{ catalog: NewsCatalog; meta: BuildInfo }> {
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), NEWS_TIMEOUT_MS);
  try {
    const [catalogResponse, metaResponse] = await Promise.all([
      fetch(`${API_BASE_URL}/api/v1/news`, {
        signal: controller.signal,
        headers: { Accept: "application/json" },
      }),
      fetch(`${API_BASE_URL}/api/v1/meta`, {
        signal: controller.signal,
        headers: { Accept: "application/json" },
      }),
    ]);
    if (!catalogResponse.ok) {
      throw new Error(`/api/v1/news: HTTP ${catalogResponse.status}`);
    }
    if (!metaResponse.ok) {
      throw new Error(`/api/v1/meta: HTTP ${metaResponse.status}`);
    }
    const catalogData: unknown = await catalogResponse.json();
    const metaData: unknown = await metaResponse.json();
    if (!isNewsCatalog(catalogData)) {
      throw new Error("érvénytelen API-válasz (hírek)");
    }
    if (!isBuildInfo(metaData)) {
      throw new Error("érvénytelen API-válasz (meta)");
    }
    return { catalog: catalogData, meta: metaData };
  } finally {
    window.clearTimeout(timer);
  }
}

async function fetchFallbackNews(): Promise<NewsCatalog> {
  if (!isTauri) {
    return structuredClone(DEMO_NEWS);
  }
  return invoke<NewsCatalog>("get_fallback_news");
}

/**
 * Hírek és célverzió-metaadatok betöltése: először a Starless API-t próbálja
 * (`/api/v1/news` és `/api/v1/meta`), ha az nem érhető el vagy hibás választ
 * ad, a launcherbe épített hírkatalógusra esik vissza.
 */
export async function loadNewsFeed(): Promise<NewsFeed> {
  try {
    const { catalog, meta } = await fetchApi();
    return { ...catalog, source: "api", apiUrl: API_BASE_URL, meta };
  } catch (error) {
    const catalog = await fetchFallbackNews();
    return {
      ...catalog,
      source: "local",
      apiUrl: API_BASE_URL,
      apiError: newsErrorMessage(error),
    };
  }
}

export async function pickDirectory(): Promise<string | null> {
  if (!isTauri) {
    await demoDelay(150);
    return DEMO_ROOT;
  }
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Válaszd ki a Fortnite mappáját",
  });
  return typeof selected === "string" ? selected : null;
}

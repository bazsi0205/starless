import { useCallback, useEffect, useRef, useState } from "react";

import { AddProfileDialog } from "./components/AddProfileDialog";
import {
  IconAlert,
  IconCheck,
  IconFolder,
  IconGamepad,
  IconNews,
  IconPlus,
  IconWaves,
  LogoMark,
} from "./components/icons";
import { LogPanel } from "./components/LogPanel";
import { NewsPanel } from "./components/NewsPanel";
import { ProfileView } from "./components/ProfileView";
import * as backend from "./lib/backend";
import { describeError } from "./lib/errors";
import type {
  LauncherSnapshot,
  LogEntry,
  LogLevel,
  NewsFeed,
  Profile,
} from "./lib/types";

const MAX_LOGS = 300;
const POLL_INTERVAL_MS = 2000;

function formatTime(date: Date): string {
  return date.toLocaleTimeString("hu-HU", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hour12: false,
  });
}

export default function App() {
  const [snapshot, setSnapshot] = useState<LauncherSnapshot | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [dialogOpen, setDialogOpen] = useState(false);
  const [newsOpen, setNewsOpen] = useState(false);
  const [launchingId, setLaunchingId] = useState<string | null>(null);
  const [stoppingId, setStoppingId] = useState<string | null>(null);
  const [pids, setPids] = useState<Record<string, number>>({});

  const logIdRef = useRef(0);
  const startedRef = useRef(false);
  const snapshotRef = useRef<LauncherSnapshot | null>(null);
  snapshotRef.current = snapshot;

  const addLog = useCallback((level: LogLevel, message: string) => {
    const entry: LogEntry = {
      id: ++logIdRef.current,
      time: formatTime(new Date()),
      level,
      message,
    };
    setLogs((previous) => [...previous.slice(-(MAX_LOGS - 1)), entry]);
  }, []);

  const handleNewsFeed = useCallback(
    (feed: NewsFeed) => {
      if (feed.source === "api") {
        addLog(
          "success",
          `Starless API elérve (${feed.apiUrl})${
            feed.meta
              ? ` · célverzió ${feed.meta.id} (CL ${feed.meta.cl})`
              : ""
          } · hírek: ${feed.items.length} db`,
        );
      } else {
        addLog(
          "warn",
          `A Starless API nem érhető el (${feed.apiUrl}) – helyi hírek: ${feed.items.length} db${
            feed.apiError ? ` · ${feed.apiError}` : ""
          }`,
        );
      }
    },
    [addLog],
  );

  const closeNews = useCallback(() => setNewsOpen(false), []);

  const loadInitial = useCallback(async () => {
    // React StrictMode fejlesztésben kétszer futtatja az effekteket; az
    // indulási naplóbejegyzések csak egyszer kerüljenek be.
    if (startedRef.current) return;
    startedRef.current = true;
    setLoadError(null);
    try {
      const next = await backend.loadSnapshot();
      setSnapshot(next);
      addLog(
        "info",
        `Starless Launcher elindult · célverzió ${next.target.id} (${next.target.season_name})`,
      );
      if (!backend.isTauri) {
        addLog(
          "warn",
          "Böngészős előnézet mód – a műveletek csak szimuláltak, a Rust backend nem fut.",
        );
      }
      addLog("info", `Beállítások tallózása: ${next.settingsPath}`);
    } catch (error) {
      startedRef.current = false;
      setLoadError(describeError(error));
    }
  }, [addLog]);

  useEffect(() => {
    void loadInitial();
  }, [loadInitial]);

  // Futó folyamatok figyelése: ha a játék kilép, a felület is frissül.
  const hasSnapshot = snapshot !== null;
  useEffect(() => {
    if (!hasSnapshot) return;

    let cancelled = false;
    const timer = window.setInterval(() => {
      backend
        .getRunningProfiles()
        .then((ids) => {
          if (cancelled) return;
          const current = snapshotRef.current;
          if (!current) return;

          const previous = current.running;
          const unchanged =
            previous.length === ids.length &&
            previous.every((id) => ids.includes(id));
          if (unchanged) return;

          for (const id of previous) {
            if (!ids.includes(id)) {
              const profile = current.settings.profiles.find(
                (item) => item.id === id,
              );
              addLog(
                "info",
                `A játék folyamat véget ért${profile ? `: ${profile.name}` : ""}.`,
              );
              setPids((old) => {
                const next = { ...old };
                delete next[id];
                return next;
              });
            }
          }

          setSnapshot({ ...current, running: ids });
        })
        .catch(() => {
          // Átmeneti hiba: a következő körben újra próbáljuk.
        });
    }, POLL_INTERVAL_MS);

    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [hasSnapshot, addLog]);

  const profiles = snapshot?.settings.profiles ?? [];
  const selected =
    profiles.find((profile) => profile.id === snapshot?.settings.selectedProfileId) ??
    profiles[0] ??
    null;

  const handleSelect = async (id: string) => {
    if (!snapshot || id === selected?.id) return;
    try {
      const next = await backend.selectProfile(id);
      setSnapshot(next);
      const profile = next.settings.profiles.find((item) => item.id === id);
      if (profile) addLog("info", `Profil kiválasztva: ${profile.name}`);
    } catch (error) {
      addLog("error", describeError(error));
    }
  };

  // Hibát dob, hogy a dialógus a saját területén mutathassa meg.
  const handleAdd = async (name: string, path: string) => {
    const next = await backend.addProfile(name, path);
    setSnapshot(next);
    setDialogOpen(false);

    const added = next.settings.profiles.find(
      (profile) => profile.id === next.settings.selectedProfileId,
    );
    if (added) {
      addLog(
        "success",
        `Profil hozzáadva: ${added.name} (${added.buildId ?? "ismeretlen build"})`,
      );
      if (!added.isTarget) {
        addLog(
          "warn",
          "A build nem ismert 13.40-ként – a Starless a 13.40-et célozza, de a profil indítható marad.",
        );
      }
    }
  };

  // Hibát dob, hogy az űrlap inline jelezhesse.
  const handleSave = async (
    profile: Profile,
    name: string,
    extraArgs: string,
  ) => {
    const next = await backend.updateProfile(profile.id, name, extraArgs);
    setSnapshot(next);
    addLog("success", `Profil mentve: ${name.trim()}`);
  };

  const handleRescan = async (profile: Profile) => {
    try {
      const next = await backend.rescanProfile(profile.id);
      setSnapshot(next);
      const updated = next.settings.profiles.find(
        (item) => item.id === profile.id,
      );
      if (updated?.executable) {
        addLog(
          "success",
          `Ellenőrzés kész: ${updated.name} – játék exe megtalálva${updated.isTarget ? " (13.40)" : ""}.`,
        );
      } else {
        addLog(
          "warn",
          `Ellenőrzés kész: ${profile.name} – a mappa nem érhető el, vagy nem található benne a játék exe-je.`,
        );
      }
    } catch (error) {
      addLog("error", describeError(error));
    }
  };

  const handleRemove = async (profile: Profile) => {
    try {
      const next = await backend.removeProfile(profile.id);
      setSnapshot(next);
      setPids((old) => {
        const copy = { ...old };
        delete copy[profile.id];
        return copy;
      });
      addLog("info", `Profil törölve: ${profile.name}`);
    } catch (error) {
      addLog("error", describeError(error));
      throw error;
    }
  };

  const handleLaunch = async (profile: Profile) => {
    if (launchingId) return;
    setLaunchingId(profile.id);
    try {
      addLog("info", `Indítás: ${profile.name}…`);
      const result = await backend.launchProfile(profile.id);
      setSnapshot(result.snapshot);
      setPids((old) => ({ ...old, [profile.id]: result.pid }));
      addLog("success", `Elindult: ${profile.name} · PID ${result.pid}`);
      addLog(
        "info",
        `Futtatva: ${result.executable}${
          result.args.length > 0 ? ` (${result.args.join(" ")})` : ""
        }`,
      );
      if (result.local) {
        addLog("info", `Starless Local készlet: ${result.local.kitPath}`);
        for (const step of result.local.backendSteps) {
          addLog("info", `Starless Local: ${step}`);
        }
        const names = result.local.injected.map(
          (dll) => dll.split(/[\\/]/).pop() ?? dll,
        );
        if (names.length > 0) {
          addLog(
            "success",
            `Starless Local: ${names.join(", ")} injektálva (PID ${result.pid}).`,
          );
        }
        if (result.local.injectError) {
          const done =
            names.length > 0 ? ` (eddig injektálva: ${names.join(", ")})` : "";
          addLog(
            "error",
            `Starless Local: az injektálás megszakadt${done} – ${result.local.injectError}`,
          );
        }
      }
      if (!profile.isTarget) {
        addLog(
          "warn",
          "Figyelem: a build nem ismert 13.40-ként – a Starless a 13.40-et támogatja.",
        );
      }
    } catch (error) {
      addLog("error", `Indítás sikertelen: ${describeError(error)}`);
    } finally {
      setLaunchingId(null);
    }
  };

  const handleStop = async (profile: Profile) => {
    if (stoppingId) return;
    setStoppingId(profile.id);
    try {
      const next = await backend.stopProfile(profile.id);
      setSnapshot(next);
      setPids((old) => {
        const copy = { ...old };
        delete copy[profile.id];
        return copy;
      });
      addLog("info", `Leállítva: ${profile.name}`);
    } catch (error) {
      addLog("error", describeError(error));
    } finally {
      setStoppingId(null);
    }
  };

  if (!snapshot) {
    return (
      <div className="splash">
        <LogoMark className="splash-logo" />
        <p className="splash-title">Starless Launcher</p>
        {loadError ? (
          <div className="splash-error">
            <div className="alert alert-error" role="alert">
              <IconAlert className="icon" />
              <span>{loadError}</span>
            </div>
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => void loadInitial()}
            >
              Újrapróbálás
            </button>
          </div>
        ) : (
          <p className="splash-sub">
            <span className="spinner" aria-hidden="true" />
            Betöltés…
          </p>
        )}
      </div>
    );
  }

  const isRunning = selected ? snapshot.running.includes(selected.id) : false;

  return (
    <div className="app">
      <aside className="sidebar">
        <div className="brand">
          <LogoMark className="brand-mark" />
          <div className="brand-text">
            <span className="brand-name">Starless</span>
            <span className="brand-sub">LAUNCHER · 13.40</span>
          </div>
        </div>

        <div className="sidebar-head">
          <span className="sidebar-label">Profilok</span>
          <button
            type="button"
            className="icon-btn icon-btn-accent"
            onClick={() => setDialogOpen(true)}
            aria-label="Új profil hozzáadása"
            title="Új profil hozzáadása"
          >
            <IconPlus className="icon" />
          </button>
        </div>

        <nav className="profile-list" aria-label="Profilok">
          {profiles.length === 0 ? (
            <p className="profile-list-empty">
              Még nincs profilod. Add hozzá a 13.40-es Fortnite mappádat!
            </p>
          ) : (
            profiles.map((profile) => {
              const running = snapshot.running.includes(profile.id);
              const active = profile.id === selected?.id;
              return (
                <button
                  key={profile.id}
                  type="button"
                  className={`profile-item ${active ? "is-active" : ""}`}
                  onClick={() => void handleSelect(profile.id)}
                  title={profile.path}
                >
                  <span
                    className={`profile-icon ${running ? "is-running" : ""}`}
                  >
                    {running ? (
                      <IconGamepad className="icon icon-sm" />
                    ) : (
                      <IconFolder className="icon icon-sm" />
                    )}
                  </span>
                  <span className="profile-info">
                    <span className="profile-name">{profile.name}</span>
                    <span className="profile-meta">
                      {running
                        ? "Fut"
                        : profile.isTarget
                          ? "13.40 · célverzió"
                          : profile.buildId
                            ? `Build ${profile.buildId}`
                            : "Ismeretlen build"}
                    </span>
                  </span>
                  {running ? (
                    <span className="live-dot" aria-label="Fut" />
                  ) : null}
                </button>
              );
            })
          )}
        </nav>

        <div className="sidebar-footer">
          <div className="target-card">
            <div className="target-card-top">
              <span className="sidebar-label">Célverzió</span>
              <span className="chip chip-ok chip-xs">
                <IconCheck className="icon icon-xs" />
                {snapshot.target.id}
              </span>
            </div>
            <p className="target-card-name">{snapshot.target.season_name}</p>
            <p className="target-card-meta">
              CL {snapshot.target.cl} · UE {snapshot.target.unreal}
            </p>
            <p className="target-card-meta">
              {snapshot.target.platforms.join(" · ")}
            </p>
          </div>
          <p className="sidebar-legal">
            Nem hivatalos projekt · nem áll kapcsolatban az Epic Games-szel.
          </p>
        </div>
      </aside>

      <main className="main">
        <header className="topbar">
          <div className="topbar-left">
            <span className="topbar-label">Starless Launcher</span>
            <span className="topbar-sep">/</span>
            <span className="topbar-current">
              {selected ? selected.name : "Áttekintés"}
            </span>
          </div>
          <div className="topbar-right">
            <button
              type="button"
              className="btn btn-secondary btn-sm topbar-news"
              onClick={() => setNewsOpen(true)}
              title="Starless hírek megnyitása (API vagy beépített tartalom)"
            >
              <IconNews className="icon icon-sm" />
              Hírek
            </button>
            <span className="chip chip-neutral chip-xs">
              <span className="dot-ok" aria-hidden="true" />
              Helyi launcher
            </span>
            <span className="topbar-version">v{snapshot.appVersion}</span>
          </div>
        </header>

        <div className="content">
          {selected ? (
            <ProfileView
              key={selected.id}
              profile={selected}
              target={snapshot.target}
              running={isRunning}
              pid={pids[selected.id]}
              launching={launchingId === selected.id}
              stopping={stoppingId === selected.id}
              local={snapshot.settings.local}
              onLaunch={() => void handleLaunch(selected)}
              onStop={() => void handleStop(selected)}
              onSave={(name, extraArgs) => handleSave(selected, name, extraArgs)}
              onRescan={() => handleRescan(selected)}
              onRemove={() => handleRemove(selected)}
              onSnapshot={setSnapshot}
              addLog={addLog}
            />
          ) : (
            <EmptyState onAdd={() => setDialogOpen(true)} />
          )}
        </div>

        <LogPanel logs={logs} onClear={() => setLogs([])} />
      </main>

      {dialogOpen ? (
        <AddProfileDialog
          onClose={() => setDialogOpen(false)}
          onAdd={handleAdd}
        />
      ) : null}

      {newsOpen ? <NewsPanel onClose={closeNews} onFeed={handleNewsFeed} /> : null}
    </div>
  );
}

function EmptyState({ onAdd }: { onAdd: () => void }) {
  return (
    <div className="empty-state">
      <div className="empty-card">
        <div className="empty-icon">
          <IconWaves className="icon" />
        </div>
        <p className="eyebrow">Starless Launcher · v0</p>
        <h1>Üdvözöl a Starless!</h1>
        <p className="empty-lead">
          Add hozzá a saját 13.40-es Fortnite mappádat, és a launcher egy
          kattintással elindítja a játékot. Játékfájlokat nem töltünk le – csak
          a saját, jogszerűen birtokolt telepítésedet használjuk.
        </p>

        <ol className="empty-steps">
          <li>
            <span className="step-num">1</span>
            <div>
              <strong>Válaszd ki a mappát</strong>
              <span>Tallózással, vagy írd be az útvonalat.</span>
            </div>
          </li>
          <li>
            <span className="step-num">2</span>
            <div>
              <strong>Ellenőrizzük a buildet</strong>
              <span>Felismerjük a 13.40-et és a játék exe-jét.</span>
            </div>
          </li>
          <li>
            <span className="step-num">3</span>
            <div>
              <strong>Indítás egy gombbal</strong>
              <span>A naplóban minden lépést látsz.</span>
            </div>
          </li>
        </ol>

        <button
          type="button"
          className="btn btn-primary btn-lg"
          onClick={onAdd}
        >
          <IconPlus className="icon" />
          Profil hozzáadása
        </button>

        <p className="empty-fineprint">
          A verziót a launcher a mappa nevéből próbálja felismerni (pl.{" "}
          <span className="mono">Fortnite-13.40</span>). Ha ez nem sikerül, a
          profil „ismeretlen build” jelöléssel akkor is hozzáadható.
        </p>
      </div>
    </div>
  );
}

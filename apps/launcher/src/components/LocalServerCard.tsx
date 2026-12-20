import { useCallback, useEffect, useRef, useState } from "react";

import * as backend from "../lib/backend";
import { describeError } from "../lib/errors";
import type {
  LauncherSnapshot,
  LocalSettings,
  LocalStatus,
  LogLevel,
} from "../lib/types";
import { IconAlert, IconPlay, IconRefresh, IconStop } from "./icons";

type LocalServerCardProps = {
  local: LocalSettings;
  onSnapshot: (snapshot: LauncherSnapshot) => void;
  addLog: (level: LogLevel, message: string) => void;
};

type Busy = "start" | "stop" | "settings" | null;

type ChipTone = "ok" | "warn" | "bad" | "neutral";

type StatusChip = {
  key: string;
  label: string;
  tone: ChipTone;
};

const STATUS_POLL_MS = 3000;

function buildStatusChips(status: LocalStatus | null): StatusChip[] {
  if (!status) {
    return [{ key: "loading", label: "Állapot betöltése…", tone: "neutral" }];
  }

  const chips: StatusChip[] = [];

  if (!status.kitExists) {
    chips.push({
      key: "kit",
      label: "Készletmappa hiányzik",
      tone: "bad",
    });
  } else if (status.ready) {
    chips.push({ key: "kit", label: "Készlet rendben", tone: "ok" });
  } else {
    chips.push({ key: "kit", label: "Készlet hiányos", tone: "warn" });
  }

  chips.push({
    key: "mongodb",
    label: status.mongodbRunning
      ? `MongoDB · 27017${status.mongodPid ? ` · PID ${status.mongodPid}` : ""}`
      : "MongoDB · áll",
    tone: status.mongodbRunning ? "ok" : "neutral",
  });

  if (status.backendHealthy) {
    chips.push({
      key: "backend",
      label: `Reload Backend · 3551${status.backendPid ? ` · PID ${status.backendPid}` : ""}`,
      tone: "ok",
    });
  } else if (status.backendPortOpen) {
    chips.push({
      key: "backend",
      label: "Reload Backend · nem válaszol",
      tone: "bad",
    });
  } else {
    chips.push({
      key: "backend",
      label: "Reload Backend · áll",
      tone: "neutral",
    });
  }

  chips.push({
    key: "xmpp",
    label: status.xmppPortOpen ? "XMPP + matchmaker · 80" : "XMPP · 80 · áll",
    tone: status.xmppPortOpen ? "ok" : "neutral",
  });

  return chips;
}

function overallBadge(status: LocalStatus | null): StatusChip {
  if (!status) {
    return { key: "overall", label: "Betöltés…", tone: "neutral" };
  }
  if (status.servicesRunning) {
    return { key: "overall", label: "Fut", tone: "ok" };
  }
  if (
    status.mongodbRunning ||
    status.backendPortOpen ||
    status.mongodPid !== null ||
    status.backendPid !== null
  ) {
    return { key: "overall", label: "Részben fut", tone: "warn" };
  }
  if (!status.kitExists) {
    return { key: "overall", label: "Nincs készlet", tone: "bad" };
  }
  if (!status.ready) {
    return { key: "overall", label: "Készlet hiányos", tone: "warn" };
  }
  return { key: "overall", label: "Leállítva", tone: "neutral" };
}

function hasTrackedService(status: LocalStatus | null): boolean {
  return (
    status !== null &&
    (status.mongodbRunning ||
      status.backendPortOpen ||
      status.mongodPid !== null ||
      status.backendPid !== null)
  );
}

/**
 * "Starless Local" kártya: a B1 készlet (MongoDB + Reload Backend) állapota,
 * kézi indítása/leállítása és a készlethez tartozó beállítások. A tényleges
 * indításkori használatot a felső "Helyi szerver használata indításkor"
 * kapcsoló vezérli (az `Indítás` gomb a Rust backendben indítja a szervert és
 * injektálja a DLL-eket).
 */
export function LocalServerCard({
  local,
  onSnapshot,
  addLog,
}: LocalServerCardProps) {
  const [status, setStatus] = useState<LocalStatus | null>(null);
  const [busy, setBusy] = useState<Busy>(null);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const localRef = useRef(local);
  localRef.current = local;
  const busyRef = useRef<Busy>(null);
  busyRef.current = busy;

  const refreshStatus = useCallback(async (): Promise<void> => {
    try {
      const next = await backend.getLocalStatus();
      setStatus(next);
    } catch (err) {
      // Átmeneti hiba: a következő lekérdezés újrapróbálja.
      setError(describeError(err));
    }
  }, []);

  const handleManualRefresh = useCallback(async () => {
    if (busyRef.current) return;
    setRefreshing(true);
    await refreshStatus();
    setRefreshing(false);
  }, [refreshStatus]);

  // Élő állapot: azonnali lekérdezés, majd 3 másodpercenként.
  useEffect(() => {
    let cancelled = false;
    const poll = () => {
      backend
        .getLocalStatus()
        .then((next) => {
          if (!cancelled) setStatus(next);
        })
        .catch(() => {
          // Átmeneti hiba: a következő körben újrapróbáljuk.
        });
    };
    poll();
    const timer = window.setInterval(poll, STATUS_POLL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, []);

  // Készlet-útvonal vagy opciók változásakor azonnal frissítünk.
  useEffect(() => {
    void refreshStatus();
  }, [local.kitPath, local.withClient, refreshStatus]);

  const applySettings = useCallback(
    async (patch: Partial<LocalSettings>): Promise<void> => {
      if (busyRef.current) return;
      setBusy("settings");
      setError(null);
      const nextLocal = { ...localRef.current, ...patch };
      try {
        const next = await backend.setLocalSettings(
          nextLocal.enabled,
          nextLocal.kitPath,
          nextLocal.withClient,
        );
        onSnapshot(next);
        if (patch.enabled !== undefined) {
          addLog(
            "info",
            `Starless Local ${patch.enabled ? "bekapcsolva – indításkor a helyi szerver és a DLL-injektálás is fut" : "kikapcsolva – a játék helyi szerver nélkül indul"}.`,
          );
        }
        if (patch.withClient !== undefined) {
          addLog(
            "info",
            `ErbiumClient.dll injektálása ${patch.withClient ? "bekapcsolva" : "kikapcsolva"}.`,
          );
        }
        if (patch.kitPath !== undefined) {
          addLog(
            "info",
            patch.kitPath
              ? `Starless Local készlet: ${patch.kitPath}`
              : "Starless Local: automatikus készletfelismerés.",
          );
        }
        await refreshStatus();
      } catch (err) {
        const message = describeError(err);
        setError(message);
        addLog("error", message);
      } finally {
        setBusy(null);
      }
    },
    [addLog, onSnapshot, refreshStatus],
  );

  const handleBrowse = useCallback(async () => {
    if (busyRef.current) return;
    setError(null);
    try {
      const picked = await backend.pickKitDirectory();
      if (picked) {
        await applySettings({ kitPath: picked });
      }
    } catch (err) {
      const message = describeError(err);
      setError(message);
      addLog("error", message);
    }
  }, [addLog, applySettings]);

  const handleStart = useCallback(async () => {
    if (busyRef.current) return;
    setBusy("start");
    setError(null);
    addLog("info", "Starless Local: MongoDB és Reload Backend indítása…");
    try {
      const report = await backend.startLocalBackend();
      setStatus(report.status);
      for (const step of report.steps) {
        addLog("info", step);
      }
      addLog("success", "Starless Local szerver fut.");
    } catch (err) {
      const message = describeError(err);
      setError(message);
      addLog("error", `Helyi szerver indítás sikertelen: ${message}`);
      await refreshStatus();
    } finally {
      setBusy(null);
    }
  }, [addLog, refreshStatus]);

  const handleStop = useCallback(async () => {
    if (busyRef.current) return;
    setBusy("stop");
    setError(null);
    addLog("info", "Starless Local: szolgáltatások leállítása…");
    try {
      const report = await backend.stopLocalBackend();
      setStatus(report.status);
      for (const step of report.steps) {
        addLog("info", step);
      }
      addLog("success", "Starless Local szerver leállítva.");
    } catch (err) {
      const message = describeError(err);
      setError(message);
      addLog("error", `Helyi szerver leállítás sikertelen: ${message}`);
      await refreshStatus();
    } finally {
      setBusy(null);
    }
  }, [addLog, refreshStatus]);

  const disabled = busy !== null;
  const chips = buildStatusChips(status);
  const overall = overallBadge(status);
  const canStart =
    status !== null &&
    status.backendReady &&
    !status.servicesRunning &&
    busy === null;
  const canStop = hasTrackedService(status) && busy === null;
  const kitPath = status?.kitPath ?? null;
  const autoDetected = local.kitPath === null;

  return (
    <section className="card local-card" aria-labelledby="local-card-title">
      <header className="card-header">
        <h2 id="local-card-title">Starless Local – helyi szerver</h2>
        <span className={`chip chip-sm chip-${overall.tone}`}>
          {overall.tone === "ok" ? (
            <span className="live-dot" aria-hidden="true" />
          ) : null}
          {overall.label}
        </span>
      </header>

      <p className="local-lead">
        A B1 készlet (MongoDB + Reload Backend + a <span className="mono">dist\</span>{" "}
        DLL-jei) a repón kívül, a saját mappájában él. Indításkor a
        launcher elindítja a szervert, majd a játékba injektálja a{" "}
        <span className="mono">Tellurium.dll</span> és{" "}
        <span className="mono">Erbium.dll</span> fájlokat (opcionálisan az{" "}
        <span className="mono">ErbiumClient.dll</span>-t is).
      </p>

      <div className="local-grid">
        <label className={`local-option ${disabled ? "is-disabled" : ""}`}>
          <input
            type="checkbox"
            checked={local.enabled}
            disabled={disabled}
            onChange={(event) =>
              void applySettings({ enabled: event.target.checked })
            }
          />
          <span className="local-option-text">
            <span className="local-option-title">
              Helyi szerver használata indításkor
            </span>
            <span className="local-option-desc">
              Bekapcsolva az „Indítás” előbb elindítja a MongoDB-t és a Reload
              Backendet (ha még nem futnak), majd elindítja a játékot és
              injektálja a DLL-eket. Kikapcsolva a játék önmagában indul.
            </span>
          </span>
        </label>

        <div className="field">
          <span className="field-label">
            B1 készlet mappa (starless-b1)
          </span>
          <div className="field-row">
            <input
              className="input mono"
              readOnly
              value={kitPath ?? ""}
              placeholder="Automatikus felismerés – nincs beállítva"
              title={kitPath ?? undefined}
              spellCheck={false}
              aria-label="B1 készlet mappa útvonala"
            />
            <button
              type="button"
              className="btn btn-secondary"
              onClick={() => void handleBrowse()}
              disabled={disabled}
            >
              Tallózás…
            </button>
            {!autoDetected ? (
              <button
                type="button"
                className="btn btn-ghost"
                onClick={() => void applySettings({ kitPath: null })}
                disabled={disabled}
                title="Automatikus felismerés: STARLESS_B1_ROOT vagy a repó melletti starless-b1"
              >
                Automatikus
              </button>
            ) : null}
          </div>
          <span className="field-help">
            {autoDetected
              ? "Automatikus felismerés: a STARLESS_B1_ROOT környezeti változó, vagy egy starless-b1 mappa a repó mellett."
              : "Kézzel beállított készletmappa. Az „Automatikus” gombbal visszaállítható a felismerés."}
          </span>
        </div>

        <label className={`local-option ${disabled ? "is-disabled" : ""}`}>
          <input
            type="checkbox"
            checked={local.withClient}
            disabled={disabled}
            onChange={(event) =>
              void applySettings({ withClient: event.target.checked })
            }
          />
          <span className="local-option-text">
            <span className="local-option-title">
              ErbiumClient.dll injektálása is{" "}
              <span className="field-optional">(opcionális)</span>
            </span>
            <span className="local-option-desc">
              Csak akkor kell bekapcsolni, ha a készlet{" "}
              <span className="mono">dist\ErbiumClient.dll</span> fájlját is
              használni szeretnéd; hiányában a készlet nem lesz indításra
              kész.
            </span>
          </span>
        </label>

        <div className="local-status-row" aria-label="Helyi szerver állapota">
          <span className="local-status-label">Állapot</span>
          {chips.map((chip) => (
            <span key={chip.key} className={`chip chip-sm chip-${chip.tone}`}>
              {chip.label}
            </span>
          ))}
        </div>

        {status && !status.kitExists ? (
          <div className="local-missing local-missing-bad" role="status">
            <strong>Nem található a B1 készlet mappája.</strong>
            <p>
              {kitPath ? (
                <>
                  Keresett útvonal: <span className="mono">{kitPath}</span>.{" "}
                </>
              ) : null}
              Tallózz a készletmappára, vagy a repóban futtasd a{" "}
              <span className="mono">tools\b1\b1.cmd setup</span> parancsot (a
              komponensek a repón kívül, a <span className="mono">starless-b1</span>{" "}
              mappában lesznek).
            </p>
          </div>
        ) : null}

        {status && status.kitExists && !status.ready ? (
          <div className="local-missing" role="status">
            <strong>Hiányzó elemek a készletben:</strong>
            <ul>
              {status.missing.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
            <p>
              Pótlás: <span className="mono">tools\b1\b1.cmd setup</span>, majd
              DLL-frissítéshez <span className="mono">tools\b1\b1.cmd build</span>.
            </p>
          </div>
        ) : null}

        {error ? (
          <div className="alert alert-error" role="alert">
            <IconAlert className="icon" />
            <span>{error}</span>
          </div>
        ) : null}
      </div>

      <div className="local-actions">
        <button
          type="button"
          className="btn btn-secondary btn-sm"
          onClick={() => void handleStart()}
          disabled={!canStart}
          title={
            status?.servicesRunning
              ? "A helyi szerver már fut."
              : status && !status.backendReady
                ? "A készletből hiányoznak a szerver indításához szükséges elemek."
                : "MongoDB és Reload Backend indítása a készletből"
          }
        >
          {busy === "start" ? (
            <>
              <span className="spinner" aria-hidden="true" />
              Indítás…
            </>
          ) : (
            <>
              <IconPlay className="icon icon-sm" />
              Helyi szerver indítása
            </>
          )}
        </button>
        <button
          type="button"
          className="btn btn-ghost btn-sm"
          onClick={() => void handleStop()}
          disabled={!canStop}
          title="A készlet által indított MongoDB és Reload Backend leállítása"
        >
          {busy === "stop" ? (
            <>
              <span className="spinner" aria-hidden="true" />
              Leállítás…
            </>
          ) : (
            <>
              <IconStop className="icon icon-sm" />
              Leállítás
            </>
          )}
        </button>
        <span className="local-actions-spacer" />
        <button
          type="button"
          className="btn btn-ghost btn-sm"
          onClick={() => void handleManualRefresh()}
          disabled={disabled}
          title="Állapot azonnali frissítése"
        >
          <IconRefresh
            className={`icon icon-sm ${refreshing ? "spin" : ""}`}
          />
          Állapot frissítése
        </button>
      </div>
    </section>
  );
}

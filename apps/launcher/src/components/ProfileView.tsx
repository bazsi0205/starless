import { useState, type FormEvent } from "react";

import { describeError } from "../lib/errors";
import type {
  BuildInfo,
  LauncherSnapshot,
  LocalSettings,
  LogLevel,
  Profile,
} from "../lib/types";
import {
  IconAlert,
  IconCheck,
  IconFolder,
  IconPlay,
  IconRefresh,
  IconStop,
  IconTrash,
} from "./icons";
import { LocalServerCard } from "./LocalServerCard";

type ProfileViewProps = {
  profile: Profile;
  target: BuildInfo;
  running: boolean;
  pid?: number;
  launching: boolean;
  stopping: boolean;
  local: LocalSettings;
  onLaunch: () => void;
  onStop: () => void;
  onSave: (name: string, extraArgs: string) => Promise<void>;
  onRescan: () => Promise<void>;
  onRemove: () => Promise<void>;
  onSnapshot: (snapshot: LauncherSnapshot) => void;
  addLog: (level: LogLevel, message: string) => void;
};

/**
 * Egy kiválasztott profil nézete. A szülő `key={profil.id}`-vel mountolja,
 * így profilváltáskor az űrlap helyi állapota is frissül.
 */
export function ProfileView({
  profile,
  target,
  running,
  pid,
  launching,
  stopping,
  local,
  onLaunch,
  onStop,
  onSave,
  onRescan,
  onRemove,
  onSnapshot,
  addLog,
}: ProfileViewProps) {
  const [name, setName] = useState(profile.name);
  const [extraArgs, setExtraArgs] = useState(profile.extraArgs);
  const [saving, setSaving] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [rescanning, setRescanning] = useState(false);
  const [confirmRemove, setConfirmRemove] = useState(false);
  const [removing, setRemoving] = useState(false);

  const dirty =
    name.trim() !== profile.name || extraArgs.trim() !== profile.extraArgs;

  const handleSave = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!dirty || saving) return;

    setSaving(true);
    setFormError(null);
    try {
      await onSave(name, extraArgs);
    } catch (error) {
      setFormError(describeError(error));
    } finally {
      setSaving(false);
    }
  };

  const handleRescan = async () => {
    if (rescanning) return;
    setRescanning(true);
    try {
      await onRescan();
    } finally {
      setRescanning(false);
    }
  };

  const handleRemove = async () => {
    if (removing) return;
    setRemoving(true);
    try {
      await onRemove();
    } catch {
      // Az App naplózza a hibát; itt csak visszaállítjuk a gombokat.
      setRemoving(false);
      setConfirmRemove(false);
    }
  };

  const exeMissing = profile.executable === null;

  return (
    <div className="profile-view">
      <section className="hero-card">
        <div className="hero-glow" aria-hidden="true" />

        <div className="hero-main">
          <div className="hero-text">
            <p className="eyebrow">Kiválasztott profil</p>
            <h1 className="hero-title">{profile.name}</h1>
            <p className="hero-path mono" title={profile.path}>
              <IconFolder className="icon icon-sm" />
              <span>{profile.path}</span>
            </p>

            <div className="chip-row">
              {profile.isTarget ? (
                <span className="chip chip-ok">
                  <IconCheck className="icon icon-xs" />
                  13.40 · Starless célverzió
                </span>
              ) : (
                <span className="chip chip-warn">
                  <IconAlert className="icon icon-xs" />
                  {profile.buildId
                    ? `Build ${profile.buildId} – nem a célverzió`
                    : "Ismeretlen build – a cél a 13.40"}
                </span>
              )}

              {exeMissing ? (
                <span className="chip chip-bad">
                  <IconAlert className="icon icon-xs" />
                  Játék exe hiányzik
                </span>
              ) : (
                <span className="chip chip-neutral">
                  <IconCheck className="icon icon-xs" />
                  Játék exe megvan
                </span>
              )}

              {running ? (
                <span className="chip chip-live">
                  <span className="live-dot" aria-hidden="true" />
                  Fut{pid ? ` · PID ${pid}` : ""}
                </span>
              ) : null}
            </div>
          </div>

          <div className="hero-target" aria-hidden="true">
            <span className="hero-target-label">Célverzió</span>
            <span className="hero-target-value">{target.id}</span>
            <span className="hero-target-sub">{target.season_name}</span>
          </div>
        </div>

        <div className="launch-bar">
          {running ? (
            <button
              type="button"
              className="btn btn-danger btn-launch"
              onClick={onStop}
              disabled={stopping}
            >
              {stopping ? (
                <>
                  <span className="spinner spinner-dark" aria-hidden="true" />
                  Leállítás…
                </>
              ) : (
                <>
                  <IconStop className="icon" />
                  Leállítás
                </>
              )}
            </button>
          ) : (
            <button
              type="button"
              className="btn btn-primary btn-launch"
              onClick={onLaunch}
              disabled={launching || exeMissing}
            >
              {launching ? (
                <>
                  <span className="spinner spinner-dark" aria-hidden="true" />
                  Indítás…
                </>
              ) : (
                <>
                  <IconPlay className="icon" />
                  Indítás
                </>
              )}
            </button>
          )}

          <p className="launch-hint">
            {running
              ? "A játék fut. A launcher figyeli a folyamatot – ha kilépsz a játékból, itt is frissül az állapot."
              : exeMissing
                ? "A játék exe hiányzik. Ellenőrizd a mappát az „Újraellenőrzés” gombbal, vagy töröld a profilt."
                : local.enabled
                  ? "Indításkor a Starless Local szerver elindul (ha még nem fut), és a készlet DLL-jei injektálódnak a játékba."
                  : "A játék a saját gépeden, a profil mappájából indul. A Starless nem tölt le és nem módosít játékfájlokat."}
          </p>
        </div>
      </section>

      <div className="cards-grid">
        <section className="card">
          <header className="card-header">
            <h2>Profil beállításai</h2>
            {dirty ? (
              <span className="chip chip-warn chip-xs">Nem mentett változás</span>
            ) : null}
          </header>

          <form className="settings-form" onSubmit={handleSave}>
            <label className="field">
              <span className="field-label">Profil neve</span>
              <input
                className="input"
                value={name}
                onChange={(event) => setName(event.target.value)}
                maxLength={60}
              />
            </label>

            <label className="field">
              <span className="field-label">
                Extra indítási argumentumok{" "}
                <span className="field-optional">(opcionális)</span>
              </span>
              <input
                className="input mono"
                value={extraArgs}
                onChange={(event) => setExtraArgs(event.target.value)}
                placeholder="pl. -epicapp=Fortnite -epicportal"
                spellCheck={false}
                autoComplete="off"
              />
              <span className="field-help">
                Szóközzel elválasztva; idézőjellel csoportosíthatod a szóközt
                tartalmazó értékeket.
              </span>
            </label>

            {formError ? (
              <div className="alert alert-error" role="alert">
                <IconAlert className="icon" />
                <span>{formError}</span>
              </div>
            ) : null}

            <div className="form-actions">
              <button
                type="submit"
                className="btn btn-secondary"
                disabled={!dirty || saving}
              >
                {saving ? "Mentés…" : "Változások mentése"}
              </button>
            </div>
          </form>
        </section>

        <section className="card">
          <header className="card-header">
            <h2>Állapot és műveletek</h2>
          </header>

          <dl className="info-list">
            <div className="info-row">
              <dt>Futtatható fájl</dt>
              <dd
                className={`mono ${exeMissing ? "is-bad" : ""}`}
                title={profile.executable ?? undefined}
              >
                {profile.executable ?? "Nem található"}
              </dd>
            </div>
            <div className="info-row">
              <dt>Build azonosító</dt>
              <dd>{profile.buildId ?? "Ismeretlen"}</dd>
            </div>
            <div className="info-row">
              <dt>Célverzió</dt>
              <dd>
                {target.id} · CL {target.cl} · UE {target.unreal}
              </dd>
            </div>
          </dl>

          {confirmRemove ? (
            <div className="confirm-box" role="alertdialog" aria-label="Profil törlésének megerősítése">
              <p>
                Biztosan törlöd a(z) <strong>{profile.name}</strong> profilt? A
                játékfájljaid nem sérülnek, csak ez a bejegyzés tűnik el a
                launcherből.
              </p>
              <div className="form-actions">
                <button
                  type="button"
                  className="btn btn-ghost btn-sm"
                  onClick={() => setConfirmRemove(false)}
                  disabled={removing}
                >
                  Mégse
                </button>
                <button
                  type="button"
                  className="btn btn-danger btn-sm"
                  onClick={() => void handleRemove()}
                  disabled={removing}
                >
                  {removing ? "Törlés…" : "Igen, törlöm"}
                </button>
              </div>
            </div>
          ) : (
            <div className="card-actions">
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                onClick={() => void handleRescan()}
                disabled={rescanning || running}
                title={
                  running
                    ? "Futó játék mellett nem ellenőrizhető újra."
                    : "A mappa és a játék exe újbóli ellenőrzése"
                }
              >
                <IconRefresh
                  className={`icon icon-sm ${rescanning ? "spin" : ""}`}
                />
                {rescanning ? "Ellenőrzés…" : "Újraellenőrzés"}
              </button>
              <button
                type="button"
                className="btn btn-ghost btn-sm btn-ghost-danger"
                onClick={() => setConfirmRemove(true)}
                disabled={running}
                title={
                  running
                    ? "Futó játék mellett nem törölhető a profil."
                    : "Profil törlése a launcherből"
                }
              >
                <IconTrash className="icon icon-sm" />
                Profil törlése
              </button>
            </div>
          )}
        </section>
      </div>

      <LocalServerCard local={local} onSnapshot={onSnapshot} addLog={addLog} />
    </div>
  );
}

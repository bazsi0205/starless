import { useEffect, useRef, useState, type FormEvent } from "react";

import { pickDirectory, scanPath } from "../lib/backend";
import { describeError } from "../lib/errors";
import type { ScannedBuild } from "../lib/types";
import { IconAlert, IconCheck, IconFolder, IconInfo, IconPlus, IconX } from "./icons";

type ScanState =
  | { status: "idle" }
  | { status: "scanning" }
  | { status: "error"; message: string }
  | { status: "ok"; result: ScannedBuild };

type AddProfileDialogProps = {
  onClose: () => void;
  /** Sikeres hozzáadás után a szülő bezárja a dialógust; hiba esetén dobhat. */
  onAdd: (name: string, path: string) => Promise<void>;
};

const SCAN_DELAY_MS = 420;

export function AddProfileDialog({ onClose, onAdd }: AddProfileDialogProps) {
  const [path, setPath] = useState("");
  const [name, setName] = useState("");
  const [scan, setScan] = useState<ScanState>({ status: "idle" });
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const pathInputRef = useRef<HTMLInputElement>(null);
  const scanIdRef = useRef(0);

  useEffect(() => {
    pathInputRef.current?.focus();
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !submitting) {
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose, submitting]);

  // Gépelés közben rövid késleltetéssel automatikusan ellenőrizzük az útvonalat.
  useEffect(() => {
    const value = path.trim();
    const scanId = ++scanIdRef.current;
    setSubmitError(null);

    if (!value) {
      setScan({ status: "idle" });
      return;
    }

    setScan({ status: "scanning" });
    const timer = window.setTimeout(() => {
      scanPath(value)
        .then((result) => {
          if (scanIdRef.current === scanId) {
            setScan({ status: "ok", result });
          }
        })
        .catch((error: unknown) => {
          if (scanIdRef.current === scanId) {
            setScan({ status: "error", message: describeError(error) });
          }
        });
    }, SCAN_DELAY_MS);

    return () => window.clearTimeout(timer);
  }, [path]);

  const handleBrowse = async () => {
    try {
      const directory = await pickDirectory();
      if (directory) {
        setPath(directory);
      }
    } catch (error) {
      setScan({ status: "error", message: describeError(error) });
    }
  };

  const scanResult = scan.status === "ok" ? scan.result : null;
  const canSubmit =
    !submitting &&
    path.trim().length > 0 &&
    scanResult !== null &&
    scanResult.executable !== null;

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!canSubmit) return;

    setSubmitting(true);
    setSubmitError(null);
    try {
      await onAdd(name, path.trim());
    } catch (error) {
      setSubmitError(describeError(error));
      setSubmitting(false);
    }
  };

  return (
    <div
      className="dialog-overlay"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !submitting) {
          onClose();
        }
      }}
    >
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="add-profile-title"
      >
        <header className="dialog-header">
          <div>
            <p className="eyebrow">Új profil</p>
            <h2 id="add-profile-title">Fortnite mappa hozzáadása</h2>
          </div>
          <button
            type="button"
            className="icon-btn"
            onClick={onClose}
            disabled={submitting}
            aria-label="Bezárás"
          >
            <IconX className="icon" />
          </button>
        </header>

        <form className="dialog-form" onSubmit={handleSubmit}>
          <label className="field">
            <span className="field-label">Fortnite mappa</span>
            <div className="field-row">
              <input
                ref={pathInputRef}
                className="input mono"
                value={path}
                onChange={(event) => setPath(event.target.value)}
                placeholder="pl. C:\Games\Fortnite-13.40"
                spellCheck={false}
                autoComplete="off"
              />
              <button
                type="button"
                className="btn btn-secondary"
                onClick={handleBrowse}
              >
                <IconFolder className="icon" />
                Tallózás…
              </button>
            </div>
          </label>

          <ScanResult scan={scan} />

          <label className="field">
            <span className="field-label">
              Profil neve <span className="field-optional">(opcionális)</span>
            </span>
            <input
              className="input"
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder={
                scanResult?.buildId
                  ? `Fortnite ${scanResult.buildId}`
                  : "pl. Fő profil"
              }
              maxLength={60}
            />
          </label>

          {submitError ? (
            <div className="alert alert-error" role="alert">
              <IconAlert className="icon" />
              <span>{submitError}</span>
            </div>
          ) : null}

          <footer className="dialog-footer">
            <p className="dialog-note">
              A launcher nem tölt le játékfájlokat – a saját, jogszerűen
              birtokolt 13.40-es telepítésedet használja.
            </p>
            <div className="dialog-actions">
              <button
                type="button"
                className="btn btn-ghost"
                onClick={onClose}
                disabled={submitting}
              >
                Mégse
              </button>
              <button
                type="submit"
                className="btn btn-primary"
                disabled={!canSubmit}
              >
                {submitting ? (
                  "Hozzáadás…"
                ) : (
                  <>
                    <IconPlus className="icon" />
                    Hozzáadás
                  </>
                )}
              </button>
            </div>
          </footer>
        </form>
      </div>
    </div>
  );
}

function ScanResult({ scan }: { scan: ScanState }) {
  if (scan.status === "idle") {
    return (
      <div className="scan-box scan-idle">
        <IconInfo className="icon" />
        <span>
          Add meg a mappa útvonalát vagy tallózz rá – azonnal ellenőrizzük,
          hogy megtalálható-e benne a játék és felismerhető-e a 13.40.
        </span>
      </div>
    );
  }

  if (scan.status === "scanning") {
    return (
      <div className="scan-box scan-idle">
        <span className="spinner" aria-hidden="true" />
        <span>Mappa ellenőrzése…</span>
      </div>
    );
  }

  if (scan.status === "error") {
    return (
      <div className="alert alert-error" role="alert">
        <IconAlert className="icon" />
        <span>{scan.message}</span>
      </div>
    );
  }

  const { result } = scan;

  return (
    <div className="scan-box scan-ok">
      <div className="scan-row">
        {result.isTarget ? (
          <span className="scan-good">
            <IconCheck className="icon icon-sm" />
            Starless célverzió: 13.40
          </span>
        ) : (
          <span className="scan-warn">
            <IconAlert className="icon icon-sm" />
            {result.buildId
              ? `Felismert build: ${result.buildId} – a Starless célverziója a 13.40`
              : "A build nem ismerhető fel a mappanévből – a célverzió a 13.40"}
          </span>
        )}
      </div>

      {result.executable ? (
        <>
          <div className="scan-row">
            <span className="scan-good">
              <IconCheck className="icon icon-sm" />
              Játék exe megtalálva
            </span>
          </div>
          <p className="scan-path mono" title={result.executable}>
            {result.executable}
          </p>
        </>
      ) : (
        <>
          <div className="scan-row">
            <span className="scan-bad">
              <IconAlert className="icon icon-sm" />
              Nem található FortniteClient-Win64-Shipping.exe
            </span>
          </div>
          <p className="scan-hint">
            Válaszd ki a Fortnite gyökérmappáját (pl.{" "}
            <span className="mono">...\Fortnite-13.40</span>), amelyben ott van a{" "}
            <span className="mono">
              FortniteGame\Binaries\Win64\FortniteClient-Win64-Shipping.exe
            </span>
            .
          </p>
        </>
      )}
    </div>
  );
}

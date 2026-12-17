import { useEffect, useRef } from "react";

import { IconTerminal, IconTrash } from "./icons";
import type { LogEntry, LogLevel } from "../lib/types";

const LEVEL_LABEL: Record<LogLevel, string> = {
  info: "INFO",
  success: "OK",
  warn: "WARN",
  error: "HIBA",
};

type LogPanelProps = {
  logs: LogEntry[];
  onClear: () => void;
};

export function LogPanel({ logs, onClear }: LogPanelProps) {
  const bodyRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const body = bodyRef.current;
    if (body) {
      body.scrollTop = body.scrollHeight;
    }
  }, [logs]);

  return (
    <section className="log-panel" aria-label="Napló">
      <header className="log-header">
        <div className="log-title">
          <IconTerminal className="icon" />
          <span>Napló</span>
          {logs.length > 0 ? <span className="log-count">{logs.length}</span> : null}
        </div>
        <button
          type="button"
          className="btn btn-ghost btn-sm"
          onClick={onClear}
          disabled={logs.length === 0}
        >
          <IconTrash className="icon icon-sm" />
          Törlés
        </button>
      </header>

      <div className="log-body" ref={bodyRef} role="log" aria-live="polite">
        {logs.length === 0 ? (
          <p className="log-empty">
            Még nincs naplóbejegyzés. A műveletek – profil hozzáadása, ellenőrzés,
            indítás – itt fognak megjelenni.
          </p>
        ) : (
          <ol className="log-list">
            {logs.map((entry) => (
              <li key={entry.id} className={`log-entry log-${entry.level}`}>
                <span className="log-time">{entry.time}</span>
                <span className={`log-level log-level-${entry.level}`}>
                  {LEVEL_LABEL[entry.level]}
                </span>
                <span className="log-message">{entry.message}</span>
              </li>
            ))}
          </ol>
        )}
      </div>
    </section>
  );
}

import { useCallback, useEffect, useRef, useState } from "react";

import { API_BASE_URL, loadNewsFeed } from "../lib/backend";
import { describeError } from "../lib/errors";
import type { NewsFeed, NewsItem } from "../lib/types";
import { IconInfo, IconNews, IconRefresh, IconX } from "./icons";

type NewsPanelProps = {
  onClose: () => void;
  /** Minden sikeres betöltésnél meghívódik, hogy a launcher naplózhassa. */
  onFeed: (feed: NewsFeed) => void;
};

const dateFormatter = new Intl.DateTimeFormat("hu-HU", {
  year: "numeric",
  month: "long",
  day: "numeric",
});

function formatDate(iso: string): string {
  if (!iso) return "–";
  const date = new Date(`${iso}T00:00:00`);
  return Number.isNaN(date.getTime()) ? iso : dateFormatter.format(date);
}

/**
 * Hírek ablak: a Starless API `/api/v1/news` végpontjáról tölti a híreket,
 * ha az nem érhető el, a launcherbe épített katalógust mutatja.
 */
export function NewsPanel({ onClose, onFeed }: NewsPanelProps) {
  const [feed, setFeed] = useState<NewsFeed | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const aliveRef = useRef(true);
  const requestRef = useRef(0);

  const refresh = useCallback(async () => {
    const requestId = ++requestRef.current;
    setLoading(true);
    setError(null);
    try {
      const next = await loadNewsFeed();
      if (!aliveRef.current || requestRef.current !== requestId) return;
      setFeed(next);
      onFeed(next);
    } catch (loadError) {
      if (!aliveRef.current || requestRef.current !== requestId) return;
      setError(describeError(loadError));
    } finally {
      if (aliveRef.current && requestRef.current === requestId) {
        setLoading(false);
      }
    }
  }, [onFeed]);

  useEffect(() => {
    aliveRef.current = true;
    void refresh();
    return () => {
      aliveRef.current = false;
    };
  }, [refresh]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

  return (
    <div
      className="dialog-overlay"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div
        className="dialog news-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="news-title"
      >
        <header className="dialog-header">
          <div>
            <p className="eyebrow">Starless közösség</p>
            <h2 id="news-title">Hírek</h2>
          </div>
          <button
            type="button"
            className="icon-btn"
            onClick={onClose}
            aria-label="Hírek bezárása"
            title="Bezárás (Esc)"
          >
            <IconX className="icon icon-sm" />
          </button>
        </header>

        <div className="news-toolbar">
          <div className="news-toolbar-info">
            {feed ? (
              feed.source === "api" ? (
                <span className="chip chip-ok chip-sm">
                  <span className="dot-ok" aria-hidden="true" />
                  Starless API
                </span>
              ) : (
                <span className="chip chip-neutral chip-sm">
                  <IconInfo className="icon icon-xs" />
                  Helyi tartalom
                </span>
              )
            ) : null}
            {feed ? (
              <span className="news-updated">
                {feed.source === "api"
                  ? `Élő hírek az API-ból${
                      feed.meta
                        ? ` · célverzió ${feed.meta.id} (CL ${feed.meta.cl})`
                        : ""
                    }`
                  : "Beépített tartalom"}{" "}
                · frissítve: {formatDate(feed.updated)}
              </span>
            ) : null}
          </div>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={() => void refresh()}
            disabled={loading}
          >
            <IconRefresh
              className={`icon icon-sm ${loading ? "spin" : ""}`}
            />
            {loading ? "Betöltés…" : "Frissítés"}
          </button>
        </div>

        {feed && feed.source === "local" ? (
          <p className="news-note">
            <IconInfo className="icon icon-sm" />
            <span>
              Az API ({API_BASE_URL}) most nem érhető el
              {feed.apiError ? `: ${feed.apiError}` : ""}. A launcherbe épített
              hírek látszanak – indítsd el a <span className="mono">starless-api</span>{" "}
              szervert, majd nyomj a Frissítés gombra.
            </span>
          </p>
        ) : null}

        {error ? (
          <div className="alert alert-error" role="alert">
            <IconInfo className="icon" />
            <span>{error}</span>
          </div>
        ) : null}

        {loading && !feed ? (
          <div className="news-loading">
            <span className="spinner" aria-hidden="true" />
            Hírek betöltése…
          </div>
        ) : null}

        {feed && feed.items.length === 0 ? (
          <div className="news-empty">
            <IconNews className="icon" />
            <p>Még nincs közzétett hír.</p>
          </div>
        ) : null}

        {feed && feed.items.length > 0 ? (
          <ul className="news-list">
            {feed.items.map((item) => (
              <li key={item.id}>
                <NewsCard item={item} />
              </li>
            ))}
          </ul>
        ) : null}
      </div>
    </div>
  );
}

function NewsCard({ item }: { item: NewsItem }) {
  return (
    <article className="news-card">
      <div className="news-card-top">
        <span className="chip chip-tag chip-xs">{item.tag.hu}</span>
        <time className="news-date" dateTime={item.date}>
          {formatDate(item.date)}
        </time>
      </div>
      <h3 className="news-title">{item.title.hu}</h3>
      <p className="news-excerpt">{item.excerpt.hu}</p>
      {item.body.hu.length > 0 ? (
        <details className="news-details">
          <summary>Teljes hír elolvasása</summary>
          <div className="news-body">
            {item.body.hu.map((paragraph, index) => (
              <p key={index}>{paragraph}</p>
            ))}
          </div>
        </details>
      ) : null}
    </article>
  );
}

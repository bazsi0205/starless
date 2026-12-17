-- A Starless API első adatbázis-sémája.
-- A hírek és buildek a későbbi admin felület alapját adják; egyelőre a
-- beépített (web/content/news.json) tartalomból töltjük fel őket.

CREATE TABLE IF NOT EXISTS news (
    id          TEXT PRIMARY KEY NOT NULL,
    date        TEXT NOT NULL,
    tag_hu      TEXT NOT NULL,
    tag_en      TEXT NOT NULL,
    slug_hu     TEXT NOT NULL UNIQUE,
    slug_en     TEXT NOT NULL UNIQUE,
    title_hu    TEXT NOT NULL,
    title_en    TEXT NOT NULL,
    excerpt_hu  TEXT NOT NULL,
    excerpt_en  TEXT NOT NULL,
    body_hu     TEXT NOT NULL, -- JSON tömb
    body_en     TEXT NOT NULL  -- JSON tömb
);

CREATE INDEX IF NOT EXISTS idx_news_date ON news (date DESC);

CREATE TABLE IF NOT EXISTS builds (
    id          TEXT PRIMARY KEY NOT NULL,
    chapter     INTEGER NOT NULL,
    season      INTEGER NOT NULL,
    season_name TEXT NOT NULL,
    cl          INTEGER NOT NULL,
    unreal      TEXT NOT NULL,
    platforms   TEXT NOT NULL, -- JSON tömb
    is_target   INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

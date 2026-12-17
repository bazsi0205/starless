import { cacheLife, cacheTag } from "next/cache";

import type { Lang } from "@/lib/i18n";
import {
  getBundledCatalog,
  isRawNewsCatalog,
  localizeNewsItems,
  type NewsFeed,
  type RawNewsCatalog,
} from "@/lib/news";

export const NEWS_CACHE_TAG = "news";

const DEFAULT_API_URL = "http://127.0.0.1:8080";
const API_TIMEOUT_MS = 1500;

/**
 * A híreket a saját Rust API-tól kéri (`STARLESS_API_URL`, alapból
 * http://127.0.0.1:8080). Ha az API nem érhető el vagy hibás választ ad,
 * `null`-t ad vissza, és a hívó a beépített `content/news.json`-ra esik vissza.
 */
async function fetchCatalogFromApi(): Promise<RawNewsCatalog | null> {
  const baseUrl = (
    process.env.STARLESS_API_URL ?? DEFAULT_API_URL
  ).replace(/\/+$/, "");

  try {
    const response = await fetch(`${baseUrl}/api/v1/news`, {
      headers: { Accept: "application/json" },
      signal: AbortSignal.timeout(API_TIMEOUT_MS),
    });
    if (!response.ok) return null;

    const payload: unknown = await response.json();
    return isRawNewsCatalog(payload) ? payload : null;
  } catch {
    return null;
  }
}

/**
 * Hírfolyam az adott nyelven. `"use cache"` miatt a build (illetve a
 * `cacheLife("minutes")` szerinti frissítés) idején egyszer fut le, és az
 * eredmény a statikus oldalakba kerül. A `source` mező mondja meg, hogy az
 * API-ból vagy a helyi tartalomból származnak-e a hírek.
 */
export async function getNewsFeed(lang: Lang): Promise<NewsFeed> {
  "use cache";
  cacheLife("minutes");
  cacheTag(NEWS_CACHE_TAG);

  const remote = await fetchCatalogFromApi();
  if (remote) {
    return {
      source: "api",
      updated: remote.updated,
      items: localizeNewsItems(remote, lang),
    };
  }

  const local = getBundledCatalog();
  return {
    source: "local",
    updated: local.updated,
    items: localizeNewsItems(local, lang),
  };
}

export async function findNewsItem(
  lang: Lang,
  slug: string,
): Promise<{ feed: NewsFeed; item: NewsFeed["items"][number] } | null> {
  const feed = await getNewsFeed(lang);
  const item = feed.items.find((entry) => entry.slug === slug);
  return item ? { feed, item } : null;
}

import bundledNews from "@/content/news.json";
import type { Lang } from "@/lib/i18n";

/** Szöveg magyar és angol változata. */
export type Localized<T> = { hu: T; en: T };

/** A `web/content/news.json` szerkezete (és amit az API `/api/v1/news` válaszol). */
export type RawNewsItem = {
  id: string;
  date: string;
  tag: Localized<string>;
  slug: Localized<string>;
  title: Localized<string>;
  excerpt: Localized<string>;
  body: Localized<string[]>;
};

export type RawNewsCatalog = {
  updated: string;
  items: RawNewsItem[];
};

export type NewsSource = "api" | "local";

/** Egy hír már egyetlen nyelvre lefordítva, megjelenítésre készen. */
export type NewsItem = {
  id: string;
  date: string;
  dateLabel: string;
  tag: string;
  slug: string;
  title: string;
  excerpt: string;
  body: string[];
};

export type NewsFeed = {
  source: NewsSource;
  updated: string;
  items: NewsItem[];
};

export type SlugPair = { hu: string; en: string };

const bundledCatalog: RawNewsCatalog = bundledNews;

const HU_MONTHS = [
  "január",
  "február",
  "március",
  "április",
  "május",
  "június",
  "július",
  "augusztus",
  "szeptember",
  "október",
  "november",
  "december",
] as const;

const EN_MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
] as const;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((entry) => typeof entry === "string");
}

function isLocalizedString(value: unknown): value is Localized<string> {
  return (
    isRecord(value) &&
    typeof value.hu === "string" &&
    typeof value.en === "string"
  );
}

function isLocalizedStringArray(value: unknown): value is Localized<string[]> {
  return (
    isRecord(value) && isStringArray(value.hu) && isStringArray(value.en)
  );
}

function isRawNewsItem(value: unknown): value is RawNewsItem {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.date === "string" &&
    isLocalizedString(value.tag) &&
    isLocalizedString(value.slug) &&
    isLocalizedString(value.title) &&
    isLocalizedString(value.excerpt) &&
    isLocalizedStringArray(value.body)
  );
}

/** Futásidejű ellenőrzés az API válaszára (ne bízzunk vakon a hálózatban). */
export function isRawNewsCatalog(value: unknown): value is RawNewsCatalog {
  return (
    isRecord(value) &&
    typeof value.updated === "string" &&
    Array.isArray(value.items) &&
    value.items.every(isRawNewsItem)
  );
}

/** A beépített (build idején a `content/news.json`-ból másolt) hírkatalógus. */
export function getBundledCatalog(): RawNewsCatalog {
  return bundledCatalog;
}

export function getSlugPairs(): SlugPair[] {
  return bundledCatalog.items.map((item) => ({
    hu: item.slug.hu,
    en: item.slug.en,
  }));
}

/** `2026-12-16` → „2026. december 16.” vagy „16 December 2026”. */
export function formatNewsDate(isoDate: string, lang: Lang): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(isoDate);
  if (!match) return isoDate;

  const year = match[1];
  const monthIndex = Number(match[2]) - 1;
  const day = Number(match[3]);
  if (monthIndex < 0 || monthIndex > 11) return isoDate;

  return lang === "hu"
    ? `${year}. ${HU_MONTHS[monthIndex]} ${day}.`
    : `${day} ${EN_MONTHS[monthIndex]} ${year}`;
}

/** A katalógus adott nyelvre lefordított hírei, a legújabb elöl. */
export function localizeNewsItems(
  raw: RawNewsCatalog,
  lang: Lang,
): NewsItem[] {
  return raw.items
    .map((item, index) => ({ item, index }))
    .sort((a, b) =>
      a.item.date === b.item.date
        ? a.index - b.index
        : b.item.date.localeCompare(a.item.date),
    )
    .map(({ item }) => ({
      id: item.id,
      date: item.date,
      dateLabel: formatNewsDate(item.date, lang),
      tag: item.tag[lang],
      slug: item.slug[lang],
      title: item.title[lang],
      excerpt: item.excerpt[lang],
      body: item.body[lang],
    }));
}

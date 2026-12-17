import { en } from "@/lib/i18n/en";
import { hu } from "@/lib/i18n/hu";
import type { Dictionary } from "@/lib/i18n/types";

export const LANGS = ["hu", "en"] as const;

export type Lang = (typeof LANGS)[number];

export type { Dictionary };

const dictionaries: Record<Lang, Dictionary> = { hu, en };

export function isLang(value: string): value is Lang {
  return value === "hu" || value === "en";
}

export function getDictionary(lang: Lang): Dictionary {
  return dictionaries[lang];
}

export function otherLang(lang: Lang): Lang {
  return lang === "hu" ? "en" : "hu";
}

/** Az oldalak útvonalai nyelvenként (a magyar oldalak magyar, az angolok angol slugot kapnak). */
const newsBase = (lang: Lang) => `/${lang}/${lang === "hu" ? "hirek" : "news"}`;

export const routes = {
  home: (lang: Lang) => `/${lang}`,
  news: newsBase,
  newsItem: (lang: Lang, slug: string) => `${newsBase(lang)}/${slug}`,
  download: (lang: Lang) => `/${lang}/${lang === "hu" ? "letoltes" : "download"}`,
  faq: (lang: Lang) => `/${lang}/${lang === "hu" ? "gyik" : "faq"}`,
} as const;

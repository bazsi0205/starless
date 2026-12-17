import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";
import type { SlugPair } from "@/lib/news";

export type NavKey = "path" | "why" | "status" | "news" | "download" | "faq";

export type NavItem = {
  key: NavKey;
  href: string;
  label: string;
  /** true = a főoldal egy szekciójára mutató horgony. */
  section: boolean;
};

export function getNavItems(lang: Lang, labels: Dictionary["nav"]): NavItem[] {
  const home = routes.home(lang);
  return [
    {
      key: "path",
      href: `${home}#utvonal`,
      label: labels.path,
      section: true,
    },
    { key: "why", href: `${home}#miert`, label: labels.why, section: true },
    {
      key: "status",
      href: `${home}#roadmap`,
      label: labels.status,
      section: true,
    },
    { key: "news", href: routes.news(lang), label: labels.news, section: false },
    {
      key: "download",
      href: routes.download(lang),
      label: labels.download,
      section: false,
    },
    { key: "faq", href: routes.faq(lang), label: labels.faq, section: false },
  ];
}

export function isNavItemActive(pathname: string, item: NavItem): boolean {
  if (item.section) return false;
  return pathname === item.href || pathname.startsWith(`${item.href}/`);
}

/**
 * A nyelvváltó link célja: ugyanaz az oldal a másik nyelven.
 * A híreknél a fordított slugot is lefordítja (pl. /hu/hirek/... → /en/news/...).
 */
export function switchLocaleHref(
  pathname: string,
  lang: Lang,
  slugPairs: SlugPair[],
): string {
  const other: Lang = lang === "hu" ? "en" : "hu";
  const clean =
    pathname.length > 1 ? pathname.replace(/\/+$/, "") : pathname;

  if (clean === routes.home(lang)) return routes.home(other);
  if (clean === routes.news(lang)) return routes.news(other);
  if (clean === routes.download(lang)) return routes.download(other);
  if (clean === routes.faq(lang)) return routes.faq(other);

  const newsPrefix = `${routes.news(lang)}/`;
  if (clean.startsWith(newsPrefix)) {
    const slug = clean.slice(newsPrefix.length);
    const pair = slugPairs.find((entry) => entry[lang] === slug);
    if (pair) return routes.newsItem(other, pair[other]);
  }

  return routes.home(other);
}

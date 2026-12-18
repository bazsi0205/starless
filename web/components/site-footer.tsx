import Link from "next/link";

import { IconInfo } from "@/components/icons";
import { Logo } from "@/components/logo";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";
import { getNavItems } from "@/lib/navigation";
import { GITHUB_REPO_URL } from "@/lib/site";

// A build statikus prerenderrel készül (cacheComponents), ezért itt nem
// hívhatunk new Date()-et: az évszám kézzel frissítendő, ha eljön az új év.
const year = 2026;

type SiteFooterProps = {
  lang: Lang;
  dict: Dictionary;
};

export function SiteFooter({ lang, dict }: SiteFooterProps) {
  const items = getNavItems(lang, dict.nav);
  const footer = dict.footer;

  return (
    <footer className="relative border-t border-white/[0.06] bg-abyss-950 px-6 pb-10 pt-14">
      <div className="mx-auto w-full max-w-6xl">
        <div className="flex flex-col gap-8 md:flex-row md:items-start md:justify-between">
          <div className="max-w-sm">
            <Link
              href={routes.home(lang)}
              aria-label={dict.nav.home}
              className="inline-block rounded-xl"
            >
              <Logo />
            </Link>
            <p className="mt-4 text-sm leading-relaxed text-slate-400">
              {footer.description}
            </p>
          </div>

          <nav
            aria-label={dict.nav.footerLabel}
            className="flex max-w-md flex-wrap gap-x-6 gap-y-2"
          >
            {items.map((item) => (
              <Link
                key={item.key}
                href={item.href}
                className="text-sm text-slate-400 transition hover:text-white"
              >
                {item.label}
              </Link>
            ))}
          </nav>
        </div>

        <div className="mt-10 flex gap-3 rounded-2xl border border-white/[0.07] bg-white/[0.02] p-5 text-xs leading-relaxed text-slate-500">
          <IconInfo className="mt-0.5 h-4 w-4 shrink-0 text-glow-300/80" />
          <p>
            <strong className="font-semibold text-slate-300">
              {footer.legalLabel}
            </strong>{" "}
            {footer.legalText}
          </p>
        </div>

        <div className="mt-8 flex flex-col items-start justify-between gap-3 border-t border-white/[0.06] pt-6 text-xs text-slate-500 sm:flex-row sm:items-center">
          <p>
            © {year} {footer.copyright}
          </p>
          <div className="flex flex-wrap items-center gap-4">
            <a
              href={GITHUB_REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-2 font-medium text-slate-300 transition hover:text-white"
            >
              {footer.github}
            </a>
            <p className="inline-flex items-center gap-2">
              <span
                className="h-1.5 w-1.5 rounded-full bg-emerald-400"
                aria-hidden="true"
              />
              {footer.built}
            </p>
          </div>
        </div>
      </div>
    </footer>
  );
}

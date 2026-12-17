"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { useEffect, useState } from "react";

import { IconClose, IconMenu } from "@/components/icons";
import { Logo } from "@/components/logo";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";
import type { SlugPair } from "@/lib/news";
import {
  getNavItems,
  isNavItemActive,
  switchLocaleHref,
} from "@/lib/navigation";

type SiteHeaderProps = {
  lang: Lang;
  labels: Dictionary["nav"];
  slugPairs: SlugPair[];
};

export function SiteHeader({ lang, labels, slugPairs }: SiteHeaderProps) {
  const pathname = usePathname();
  const [open, setOpen] = useState(false);
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 12);
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  useEffect(() => {
    if (!open) return;

    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);

  const solid = scrolled || open;
  const items = getNavItems(lang, labels);
  const other: Lang = lang === "hu" ? "en" : "hu";
  const altHref = switchLocaleHref(pathname, lang, slugPairs);
  const downloadHref = routes.download(lang);
  const closeMenu = () => setOpen(false);

  const languageSwitch = (
    <div
      role="group"
      aria-label={labels.languageLabel}
      className="inline-flex items-center rounded-full border border-white/10 bg-white/[0.04] p-0.5 text-[11px] font-semibold tracking-wide"
    >
      <span
        aria-current="true"
        className="rounded-full bg-glow-400/15 px-2.5 py-1 text-glow-200"
      >
        {lang.toUpperCase()}
      </span>
      <Link
        href={altHref}
        hrefLang={other}
        lang={other}
        aria-label={labels.switchTo}
        className="rounded-full px-2.5 py-1 text-slate-400 transition hover:text-white"
      >
        {other.toUpperCase()}
      </Link>
    </div>
  );

  return (
    <header
      className={`fixed inset-x-0 top-0 z-50 transition-colors duration-300 ${
        solid
          ? "border-b border-white/[0.06] bg-abyss-950/80 backdrop-blur-xl"
          : "border-b border-transparent bg-transparent"
      }`}
    >
      <div className="mx-auto flex h-16 w-full max-w-6xl items-center justify-between gap-4 px-6 sm:h-[72px]">
        <Link
          href={routes.home(lang)}
          aria-label={labels.home}
          className="shrink-0 rounded-xl"
          onClick={closeMenu}
        >
          <Logo />
        </Link>

        <nav
          aria-label={labels.mainLabel}
          className="hidden items-center gap-5 lg:flex xl:gap-6"
        >
          {items.map((item) => {
            const active = isNavItemActive(pathname, item);
            return (
              <Link
                key={item.key}
                href={item.href}
                aria-current={active ? "page" : undefined}
                className={`text-sm font-medium transition-colors hover:text-white ${
                  active ? "text-glow-200" : "text-slate-300"
                }`}
              >
                {item.label}
              </Link>
            );
          })}
        </nav>

        <div className="flex items-center gap-2.5 sm:gap-3">
          <div className="hidden sm:block">{languageSwitch}</div>

          <Link
            href={downloadHref}
            className="hidden items-center gap-2 rounded-full border border-glow-400/25 bg-glow-400/10 px-3.5 py-1.5 text-xs font-medium text-glow-200 transition hover:border-glow-400/40 hover:bg-glow-400/15 md:inline-flex"
          >
            <span
              className="h-1.5 w-1.5 rounded-full bg-glow-300 motion-pulse-soft"
              aria-hidden="true"
            />
            {labels.launcherBadge}
          </Link>

          <div className="sm:hidden">{languageSwitch}</div>

          <button
            type="button"
            className="inline-flex h-10 w-10 items-center justify-center rounded-xl border border-white/10 bg-white/5 text-slate-200 transition hover:bg-white/10 lg:hidden"
            aria-expanded={open}
            aria-controls="mobil-menu"
            aria-label={open ? labels.closeMenu : labels.openMenu}
            onClick={() => setOpen((value) => !value)}
          >
            {open ? (
              <IconClose className="h-5 w-5" />
            ) : (
              <IconMenu className="h-5 w-5" />
            )}
          </button>
        </div>
      </div>

      {open ? (
        <div
          id="mobil-menu"
          className="border-t border-white/[0.06] bg-abyss-950/95 px-6 pb-6 pt-3 backdrop-blur-xl lg:hidden"
        >
          <nav aria-label={labels.mobileLabel} className="flex flex-col">
            {items.map((item) => {
              const active = isNavItemActive(pathname, item);
              return (
                <Link
                  key={item.key}
                  href={item.href}
                  onClick={closeMenu}
                  aria-current={active ? "page" : undefined}
                  className={`rounded-lg px-2 py-3 text-base font-medium transition hover:bg-white/5 hover:text-white ${
                    active ? "text-glow-200" : "text-slate-200"
                  }`}
                >
                  {item.label}
                </Link>
              );
            })}
          </nav>
          <Link
            href={downloadHref}
            onClick={closeMenu}
            className="mt-3 inline-flex items-center gap-2 rounded-full border border-glow-400/25 bg-glow-400/10 px-3.5 py-1.5 text-xs font-medium text-glow-200 md:hidden"
          >
            <span
              className="h-1.5 w-1.5 rounded-full bg-glow-300 motion-pulse-soft"
              aria-hidden="true"
            />
            {labels.launcherBadge}
          </Link>
        </div>
      ) : null}
    </header>
  );
}

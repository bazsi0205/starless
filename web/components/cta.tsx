import Link from "next/link";

import { IconArrowRight, IconSpark } from "@/components/icons";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";

type CtaProps = {
  lang: Lang;
  dict: Dictionary;
};

export function Cta({ lang, dict }: CtaProps) {
  const copy = dict.cta;

  return (
    <section className="relative px-6 pb-24 sm:pb-28">
      <div className="relative mx-auto w-full max-w-6xl overflow-hidden rounded-[2rem] border border-glow-400/20 bg-abyss-900/70 px-6 py-14 text-center sm:px-12 sm:py-16">
        <div
          className="pointer-events-none absolute inset-0 bg-[radial-gradient(ellipse_60%_80%_at_50%_0%,rgba(56,189,248,0.22),transparent_65%)]"
          aria-hidden="true"
        />
        <div
          className="grid-overlay pointer-events-none absolute inset-0 opacity-60"
          aria-hidden="true"
        />

        <div className="relative">
          <p className="inline-flex items-center gap-2 rounded-full border border-glow-400/25 bg-glow-400/10 px-3.5 py-1.5 text-xs font-medium text-glow-200">
            <IconSpark className="h-3.5 w-3.5" />
            {copy.badge}
          </p>

          <h2 className="mx-auto mt-6 max-w-2xl font-display text-3xl font-semibold tracking-tight text-white sm:text-4xl md:text-[2.6rem] md:leading-[1.12]">
            {copy.titleLead}{" "}
            <span className="text-gradient-glow">{copy.titleAccent}</span>
            {copy.titleTail}
          </h2>

          <p className="mx-auto mt-4 max-w-xl text-base leading-relaxed text-slate-400">
            {copy.text}
          </p>

          <div className="mt-8 flex flex-col items-center justify-center gap-3 sm:flex-row">
            <Link
              href={routes.download(lang)}
              className="inline-flex items-center justify-center gap-2 rounded-xl bg-glow-400 px-6 py-3.5 text-sm font-semibold text-abyss-950 shadow-[0_10px_40px_-12px_rgba(56,189,248,0.8)] transition hover:bg-glow-300"
            >
              {copy.primary}
              <IconArrowRight className="h-4 w-4" />
            </Link>
            <Link
              href={`${routes.home(lang)}#roadmap`}
              className="inline-flex items-center justify-center rounded-xl border border-white/10 bg-white/[0.04] px-6 py-3.5 text-sm font-semibold text-slate-100 transition hover:border-white/20 hover:bg-white/[0.08]"
            >
              {copy.secondary}
            </Link>
          </div>
        </div>
      </div>
    </section>
  );
}

import Link from "next/link";

import {
  IconArrowRight,
  IconCheck,
  IconDownload,
  IconInfo,
  IconLock,
  IconTerminal,
} from "@/components/icons";
import { PageHero } from "@/components/page-hero";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";

type DownloadPageProps = {
  lang: Lang;
  dict: Dictionary;
};

export function DownloadPage({ lang, dict }: DownloadPageProps) {
  const copy = dict.downloadPage;

  return (
    <main>
      <PageHero eyebrow={copy.eyebrow} title={copy.title} lead={copy.lead} />

      <section className="px-6 py-16 sm:py-20">
        <div className="mx-auto w-full max-w-6xl">
          <div className="grid gap-5 lg:grid-cols-[1.35fr_0.65fr]">
            {/* Forrásból fordítva */}
            <article className="rounded-3xl border border-glow-400/25 bg-gradient-to-b from-glow-400/[0.08] to-abyss-900/40 p-6 sm:p-8">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-3">
                  <span className="inline-flex h-11 w-11 items-center justify-center rounded-2xl border border-glow-400/30 bg-glow-400/15 text-glow-200">
                    <IconTerminal className="h-5 w-5" />
                  </span>
                  <h2 className="font-display text-2xl font-semibold tracking-tight text-white">
                    {copy.sourceTitle}
                  </h2>
                </div>
                <span className="inline-flex items-center gap-1.5 rounded-full border border-emerald-400/25 bg-emerald-400/10 px-3 py-1 text-[11px] font-medium text-emerald-300">
                  <span
                    className="h-1.5 w-1.5 rounded-full bg-emerald-400"
                    aria-hidden="true"
                  />
                  {copy.sourceBadge}
                </span>
              </div>

              <p className="mt-4 text-sm leading-relaxed text-slate-300">
                {copy.sourceDescription}
              </p>

              <div className="mt-7 grid gap-8 md:grid-cols-2">
                <div>
                  <h3 className="text-[11px] font-semibold uppercase tracking-[0.22em] text-glow-300">
                    {copy.requirementsTitle}
                  </h3>
                  <ul className="mt-3 space-y-2.5 text-sm text-slate-300">
                    {copy.requirements.map((requirement) => (
                      <li key={requirement} className="flex gap-2.5">
                        <IconCheck className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
                        <span>{requirement}</span>
                      </li>
                    ))}
                  </ul>
                </div>

                <div>
                  <h3 className="text-[11px] font-semibold uppercase tracking-[0.22em] text-glow-300">
                    {copy.stepsTitle}
                  </h3>
                  <ol className="mt-3 space-y-4">
                    {copy.steps.map((step, index) => (
                      <li key={step.text}>
                        <p className="flex gap-2.5 text-sm text-slate-300">
                          <span className="mt-0.5 inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-full border border-glow-400/30 bg-glow-400/10 text-[11px] font-semibold text-glow-200">
                            {index + 1}
                          </span>
                          <span>{step.text}</span>
                        </p>
                        {step.code ? (
                          <pre className="mt-2.5 overflow-x-auto rounded-xl border border-white/[0.07] bg-abyss-950/80 px-4 py-3 text-xs leading-relaxed text-glow-100 sm:text-[13px]">
                            <code>{step.code}</code>
                          </pre>
                        ) : null}
                      </li>
                    ))}
                  </ol>
                </div>
              </div>

              <p className="mt-6 text-xs leading-relaxed text-slate-400">
                {copy.bundleNote}
              </p>

              <div className="mt-5 flex gap-3 rounded-2xl border border-white/[0.07] bg-abyss-950/50 p-4 text-xs leading-relaxed text-slate-400">
                <IconInfo className="mt-0.5 h-4 w-4 shrink-0 text-glow-300/80" />
                <p>{copy.sourceNote}</p>
              </div>
            </article>

            {/* Hivatalos telepítő */}
            <article className="flex flex-col rounded-3xl border border-white/[0.07] bg-white/[0.02] p-6 sm:p-8">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-3">
                  <span className="inline-flex h-11 w-11 items-center justify-center rounded-2xl border border-white/[0.08] bg-white/[0.04] text-slate-300">
                    <IconDownload className="h-5 w-5" />
                  </span>
                  <h2 className="font-display text-xl font-semibold tracking-tight text-white">
                    {copy.installerTitle}
                  </h2>
                </div>
                <span className="inline-flex items-center gap-1.5 rounded-full border border-amber-400/25 bg-amber-400/10 px-3 py-1 text-[11px] font-medium text-amber-200">
                  <span
                    className="h-1.5 w-1.5 rounded-full bg-amber-300"
                    aria-hidden="true"
                  />
                  {copy.installerBadge}
                </span>
              </div>

              <p className="mt-4 text-sm leading-relaxed text-slate-400">
                {copy.installerDescription}
              </p>

              <button
                type="button"
                disabled
                className="mt-6 inline-flex cursor-not-allowed items-center justify-center gap-2 rounded-xl border border-white/[0.07] bg-white/[0.04] px-5 py-3 text-sm font-semibold text-slate-500"
              >
                <IconDownload className="h-4 w-4" />
                {copy.installerBadge}
              </button>
              <p className="mt-3 text-xs text-slate-500">
                {copy.installerNote}
              </p>
            </article>
          </div>

          <div className="mt-5 grid gap-5 lg:grid-cols-[1.35fr_0.65fr]">
            {/* Mit tud */}
            <article className="rounded-3xl border border-white/[0.07] bg-white/[0.02] p-6 sm:p-8">
              <h2 className="font-display text-2xl font-semibold tracking-tight text-white">
                {copy.featuresTitle}
              </h2>
              <ul className="mt-5 grid gap-3 sm:grid-cols-2">
                {copy.features.map((feature) => (
                  <li
                    key={feature}
                    className="flex gap-3 rounded-2xl border border-white/[0.06] bg-abyss-950/50 p-4 text-sm leading-relaxed text-slate-300"
                  >
                    <IconCheck className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
                    <span>{feature}</span>
                  </li>
                ))}
              </ul>
            </article>

            {/* Mit nem tesz + segítség */}
            <article className="flex flex-col rounded-3xl border border-white/[0.07] bg-white/[0.02] p-6 sm:p-8">
              <h2 className="font-display text-xl font-semibold tracking-tight text-white">
                {copy.limitsTitle}
              </h2>
              <ul className="mt-5 space-y-3">
                {copy.limits.map((limit) => (
                  <li
                    key={limit}
                    className="flex gap-3 text-sm leading-relaxed text-slate-400"
                  >
                    <IconLock className="mt-0.5 h-4 w-4 shrink-0 text-slate-500" />
                    <span>{limit}</span>
                  </li>
                ))}
              </ul>

              <div className="mt-7 border-t border-white/[0.07] pt-5">
                <h3 className="font-display text-lg font-semibold text-white">
                  {copy.helpTitle}
                </h3>
                <p className="mt-1.5 text-sm leading-relaxed text-slate-400">
                  {copy.helpText}
                </p>
                <div className="mt-4 flex flex-col gap-2">
                  <Link
                    href={routes.faq(lang)}
                    className="inline-flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-white/[0.04] px-4 py-2.5 text-sm font-medium text-slate-100 transition hover:border-glow-400/30 hover:bg-white/[0.07]"
                  >
                    {copy.helpFaq}
                    <IconArrowRight className="h-4 w-4 text-glow-300" />
                  </Link>
                  <Link
                    href={routes.news(lang)}
                    className="inline-flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-white/[0.04] px-4 py-2.5 text-sm font-medium text-slate-100 transition hover:border-glow-400/30 hover:bg-white/[0.07]"
                  >
                    {copy.helpNews}
                    <IconArrowRight className="h-4 w-4 text-glow-300" />
                  </Link>
                </div>
              </div>
            </article>
          </div>
        </div>
      </section>
    </main>
  );
}

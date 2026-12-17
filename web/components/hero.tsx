import Link from "next/link";

import { IconArrowDown, IconCheck, IconDownload, IconInfo } from "@/components/icons";
import { build } from "@/lib/content";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";

const stars = [
  { x: 6, y: 18, r: 1.1, delay: 0 },
  { x: 14, y: 34, r: 0.8, delay: 0.8 },
  { x: 22, y: 12, r: 1.3, delay: 1.6 },
  { x: 31, y: 26, r: 0.7, delay: 0.3 },
  { x: 39, y: 9, r: 1, delay: 1.1 },
  { x: 47, y: 21, r: 0.8, delay: 2.1 },
  { x: 58, y: 13, r: 1.2, delay: 0.5 },
  { x: 66, y: 30, r: 0.7, delay: 1.4 },
  { x: 74, y: 8, r: 0.9, delay: 2.4 },
  { x: 83, y: 22, r: 1.1, delay: 0.9 },
  { x: 91, y: 12, r: 0.8, delay: 1.9 },
  { x: 96, y: 33, r: 1, delay: 0.2 },
  { x: 10, y: 48, r: 0.6, delay: 1.5 },
  { x: 88, y: 44, r: 0.6, delay: 2.2 },
] as const;

type HeroProps = {
  lang: Lang;
  dict: Dictionary;
};

export function Hero({ lang, dict }: HeroProps) {
  const copy = dict.hero;

  const metaRows = [
    { label: "Build", value: build.id },
    { label: "CL", value: build.cl },
    { label: copy.engineLabel, value: `Unreal Engine ${build.unreal}` },
    { label: copy.platformLabel, value: build.platforms.join(" · ") },
  ] as const;

  return (
    <section
      id="kezdolap"
      className="sky-gradient relative isolate overflow-hidden pb-28 pt-28 sm:pb-36 sm:pt-36"
    >
      {/* Dekoráció: rács, csillagok, fények */}
      <div
        className="grid-overlay pointer-events-none absolute inset-0 -z-10"
        aria-hidden="true"
      />

      <div
        className="pointer-events-none absolute -right-32 top-10 -z-10 h-[520px] w-[520px] rounded-full bg-glow-500/20 blur-[120px]"
        aria-hidden="true"
      />
      <div
        className="pointer-events-none absolute -left-40 top-1/3 -z-10 h-[420px] w-[420px] rounded-full bg-indigo-500/15 blur-[110px]"
        aria-hidden="true"
      />

      <div className="pointer-events-none absolute inset-0 -z-10" aria-hidden="true">
        {stars.map((star) => (
          <span
            key={`${star.x}-${star.y}`}
            className="motion-pulse-soft absolute rounded-full bg-glow-100"
            style={{
              left: `${star.x}%`,
              top: `${star.y}%`,
              width: `${star.r * 2}px`,
              height: `${star.r * 2}px`,
              animationDelay: `${star.delay}s`,
              animationDuration: `${3 + (star.delay % 2)}s`,
            }}
          />
        ))}
      </div>

      {/* Holdfény a láthatáron */}
      <div
        className="pointer-events-none absolute left-1/2 top-[54%] -z-10 hidden h-72 w-[900px] -translate-x-1/2 rounded-[100%] bg-glow-400/[0.07] blur-2xl md:block"
        aria-hidden="true"
      />

      <div className="mx-auto grid w-full max-w-6xl items-center gap-14 px-6 lg:grid-cols-[1.08fr_0.92fr] lg:gap-12">
        {/* Bal oldal: szöveg */}
        <div>
          <p className="inline-flex items-center gap-2.5 rounded-full border border-glow-400/25 bg-glow-400/[0.08] px-4 py-1.5 text-xs font-medium tracking-wide text-glow-200">
            <span
              className="h-1.5 w-1.5 rounded-full bg-glow-300 motion-pulse-soft"
              aria-hidden="true"
            />
            {copy.badge}
          </p>

          <h1 className="mt-6 font-display text-4xl font-semibold leading-[1.08] tracking-tight text-white sm:text-5xl md:text-6xl">
            {copy.titleLead}{" "}
            <span className="text-gradient-glow">{copy.titleAccent}</span>
            {copy.titleTail}
          </h1>

          <p className="mt-6 max-w-xl text-base leading-relaxed text-slate-300 sm:text-lg">
            {copy.bodyBefore ? <>{copy.bodyBefore} </> : null}
            <strong className="font-semibold text-white">
              {copy.bodyBrand}
            </strong>{" "}
            {copy.bodyMid}{" "}
            <span className="text-glow-200">{copy.bodyAccent}</span>
            {copy.bodyAfter}
          </p>

          <div className="mt-9 flex flex-col gap-3 sm:flex-row sm:items-center">
            <a
              href="#utvonal"
              className="group inline-flex items-center justify-center gap-2 rounded-xl bg-glow-400 px-6 py-3.5 text-sm font-semibold text-abyss-950 shadow-[0_10px_40px_-12px_rgba(56,189,248,0.8)] transition hover:bg-glow-300"
            >
              {copy.primaryCta}
              <IconArrowDown className="h-4 w-4 transition-transform group-hover:translate-y-0.5" />
            </a>

            <a
              href="#miert"
              className="inline-flex items-center justify-center gap-2 rounded-xl border border-white/10 bg-white/[0.04] px-6 py-3.5 text-sm font-semibold text-slate-100 backdrop-blur transition hover:border-white/20 hover:bg-white/[0.08]"
            >
              {copy.secondaryCta}
            </a>
          </div>

          <div className="mt-8 flex flex-wrap items-center gap-x-6 gap-y-2 text-xs text-slate-400">
            <span className="inline-flex items-center gap-2">
              <IconInfo className="h-4 w-4 text-glow-300" />
              {copy.legal}
            </span>
            <Link
              href={routes.download(lang)}
              className="inline-flex items-center gap-2 transition hover:text-slate-200"
            >
              <IconDownload className="h-4 w-4 text-glow-300" />
              {copy.launcherStatus}
            </Link>
          </div>
        </div>

        {/* Jobb oldal: launcher előnézet */}
        <div className="relative" aria-label={copy.previewLabel}>
          <div
            className="absolute -inset-6 -z-10 rounded-[2.5rem] bg-gradient-to-br from-glow-400/25 via-indigo-500/10 to-transparent blur-2xl"
            aria-hidden="true"
          />
          <div
            className="motion-float-slower glass rounded-3xl border border-white/10 p-2 shadow-2xl shadow-black/60"
            aria-hidden="true"
          >
            <div className="rounded-[1.25rem] border border-white/[0.06] bg-abyss-950/70">
              {/* Ablak fejléc */}
              <div className="flex items-center justify-between border-b border-white/[0.06] px-5 py-3.5">
                <div className="flex items-center gap-1.5">
                  <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                  <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                  <span className="h-2.5 w-2.5 rounded-full bg-glow-400/60" />
                </div>
                <span className="text-[11px] font-medium uppercase tracking-[0.2em] text-slate-500">
                  {copy.previewTitle}
                </span>
              </div>

              <div className="p-5 sm:p-6">
                <div className="flex items-start justify-between gap-4">
                  <div>
                    <p className="text-[11px] font-semibold uppercase tracking-[0.22em] text-glow-300">
                      {copy.targetLabel}
                    </p>
                    <p className="mt-1 font-display text-5xl font-semibold tracking-tight text-white">
                      {build.id}
                    </p>
                    <p className="mt-1 text-sm text-slate-400">
                      {copy.seasonName}
                    </p>
                  </div>

                  <span className="inline-flex items-center gap-1.5 rounded-full border border-emerald-400/25 bg-emerald-400/10 px-3 py-1 text-[11px] font-medium text-emerald-300">
                    <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
                    {copy.supported}
                  </span>
                </div>

                <dl className="mt-6 grid grid-cols-2 gap-px overflow-hidden rounded-2xl border border-white/[0.07] bg-white/[0.07]">
                  {metaRows.map((row) => (
                    <div key={row.label} className="bg-abyss-900/90 px-4 py-3.5">
                      <dt className="text-[11px] font-medium uppercase tracking-[0.16em] text-slate-500">
                        {row.label}
                      </dt>
                      <dd className="mt-1 truncate text-sm font-semibold text-slate-100">
                        {row.value}
                      </dd>
                    </div>
                  ))}
                </dl>

                <div className="mt-5 rounded-2xl border border-white/[0.07] bg-abyss-900/70 p-4">
                  <div className="flex items-center justify-between text-xs">
                    <span className="font-medium text-slate-300">
                      {copy.progressPhase}
                    </span>
                    <span className="font-display font-semibold text-glow-200">
                      {copy.progressCount}
                    </span>
                  </div>
                  <div className="mt-3 h-1.5 overflow-hidden rounded-full bg-white/[0.07]">
                    <div className="h-full w-[60%] rounded-full bg-gradient-to-r from-glow-500 to-glow-300" />
                  </div>
                  <ul className="mt-4 space-y-2 text-xs text-slate-400">
                    {copy.checklist.map((item) => (
                      <li key={item} className="flex items-center gap-2">
                        <IconCheck className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
                        {item}
                      </li>
                    ))}
                    <li className="flex items-center gap-2 text-slate-500">
                      <span className="flex h-3.5 w-3.5 shrink-0 items-center justify-center">
                        <span className="h-1.5 w-1.5 rounded-full bg-slate-600" />
                      </span>
                      {copy.nextStep}
                    </li>
                  </ul>
                </div>

                <div className="mt-5 flex items-center justify-between gap-3">
                  <button
                    type="button"
                    disabled
                    className="inline-flex flex-1 cursor-not-allowed items-center justify-center gap-2 rounded-xl border border-white/[0.07] bg-white/[0.04] px-4 py-3 text-sm font-semibold text-slate-400"
                    tabIndex={-1}
                  >
                    {copy.launchButton}
                    <span className="rounded-md bg-white/[0.06] px-1.5 py-0.5 text-[10px] font-medium uppercase tracking-wider text-slate-500">
                      {copy.launchTag}
                    </span>
                  </button>
                  <span className="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border border-white/[0.07] bg-white/[0.03] text-slate-600">
                    <IconDownload className="h-4.5 w-4.5" />
                  </span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* Hullámok a szekció alján */}
      <div
        className="pointer-events-none absolute inset-x-0 bottom-0 -z-10 h-24 overflow-hidden sm:h-32"
        aria-hidden="true"
      >
        <div className="motion-drift-reverse absolute bottom-0 left-0 h-full w-[200%] opacity-60">
          <svg
            viewBox="0 0 2880 160"
            preserveAspectRatio="none"
            className="h-full w-full"
          >
            <defs>
              <linearGradient id="wave-a" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor="#38bdf8" stopOpacity="0.22" />
                <stop offset="100%" stopColor="#03050c" stopOpacity="0" />
              </linearGradient>
            </defs>
            <path
              d="M0 90 C 240 50 480 130 720 90 C 960 50 1200 130 1440 90 C 1680 50 1920 130 2160 90 C 2400 50 2640 130 2880 90 L2880 160 L0 160 Z"
              fill="url(#wave-a)"
            />
          </svg>
        </div>
        <div className="motion-drift absolute bottom-0 left-0 h-full w-[200%] translate-y-4 opacity-45">
          <svg
            viewBox="0 0 2880 160"
            preserveAspectRatio="none"
            className="h-full w-full"
          >
            <defs>
              <linearGradient id="wave-b" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor="#818cf8" stopOpacity="0.18" />
                <stop offset="100%" stopColor="#03050c" stopOpacity="0" />
              </linearGradient>
            </defs>
            <path
              d="M0 100 C 180 130 540 70 720 100 C 900 130 1260 70 1440 100 C 1620 130 1980 70 2160 100 C 2340 130 2700 70 2880 100 L2880 160 L0 160 Z"
              fill="url(#wave-b)"
            />
          </svg>
        </div>
      </div>
    </section>
  );
}

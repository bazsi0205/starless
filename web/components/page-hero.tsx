import type { ReactNode } from "react";

type PageHeroProps = {
  eyebrow: string;
  title: ReactNode;
  lead?: ReactNode;
  children?: ReactNode;
};

/** Közös fejléc az aloldalaknak (Hírek, Letöltés, GYIK, 404). */
export function PageHero({ eyebrow, title, lead, children }: PageHeroProps) {
  return (
    <section className="sky-gradient relative isolate overflow-hidden border-b border-white/[0.05] px-6 pb-16 pt-32 sm:pb-20 sm:pt-40">
      <div
        className="grid-overlay pointer-events-none absolute inset-0 -z-10"
        aria-hidden="true"
      />
      <div
        className="pointer-events-none absolute -right-24 top-0 -z-10 h-80 w-80 rounded-full bg-glow-500/15 blur-[100px]"
        aria-hidden="true"
      />
      <div
        className="pointer-events-none absolute -left-24 bottom-0 -z-10 h-72 w-72 rounded-full bg-indigo-500/10 blur-[100px]"
        aria-hidden="true"
      />

      <div className="mx-auto w-full max-w-6xl">
        <p className="inline-flex items-center gap-2.5 text-xs font-semibold uppercase tracking-[0.24em] text-glow-300">
          <span className="h-px w-6 bg-glow-400/70" aria-hidden="true" />
          {eyebrow}
        </p>
        <h1 className="mt-5 max-w-3xl font-display text-4xl font-semibold leading-[1.08] tracking-tight text-white sm:text-5xl md:text-[3.25rem]">
          {title}
        </h1>
        {lead ? (
          <p className="mt-5 max-w-2xl text-base leading-relaxed text-slate-300 sm:text-lg">
            {lead}
          </p>
        ) : null}
        {children}
      </div>
    </section>
  );
}

import { IconGlobe, IconServer, IconTerminal } from "@/components/icons";
import { SectionHeading } from "@/components/section-heading";
import type { PillarIcon, StatusTone } from "@/lib/content";
import type { Dictionary } from "@/lib/i18n/types";

const iconMap: Record<PillarIcon, typeof IconTerminal> = {
  terminal: IconTerminal,
  server: IconServer,
  globe: IconGlobe,
};

const chipStyles: Record<StatusTone, string> = {
  active: "border-glow-400/30 bg-glow-400/10 text-glow-200",
  next: "border-indigo-400/30 bg-indigo-400/10 text-indigo-200",
  planned: "border-white/10 bg-white/[0.06] text-slate-400",
};

const dotStyles: Record<StatusTone, string> = {
  active: "bg-glow-300 motion-pulse-soft",
  next: "bg-indigo-300",
  planned: "bg-slate-500",
};

export function Pillars({ dict }: { dict: Dictionary }) {
  const copy = dict.pillars;

  return (
    <section id="utvonal" className="relative scroll-mt-24 px-6 py-24 sm:py-28">
      <div className="mx-auto w-full max-w-6xl">
        <SectionHeading
          eyebrow={copy.eyebrow}
          title={
            <>
              {copy.titleLead}{" "}
              <span className="text-slate-500">{copy.titleAccent}</span>
            </>
          }
          lead={copy.lead}
        />

        <ol className="mt-14 grid gap-5 md:grid-cols-3">
          {copy.items.map((pillar) => {
            const Icon = iconMap[pillar.icon];
            const isActive = pillar.tone === "active";

            return (
              <li
                key={pillar.step}
                className={`group relative flex flex-col rounded-3xl border p-6 transition duration-300 sm:p-7 ${
                  isActive
                    ? "border-glow-400/30 bg-gradient-to-b from-glow-400/[0.12] via-abyss-900/80 to-abyss-900/60 shadow-[0_20px_60px_-30px_rgba(56,189,248,0.55)]"
                    : "border-white/[0.07] bg-white/[0.02] hover:border-white/[0.14] hover:bg-white/[0.04]"
                }`}
              >
                <div className="flex items-center justify-between">
                  <span
                    className={`font-display text-sm font-semibold tracking-[0.2em] ${
                      isActive ? "text-glow-300" : "text-slate-500"
                    }`}
                  >
                    {pillar.step}
                  </span>
                  <span
                    className={`inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-[11px] font-medium ${
                      chipStyles[pillar.tone]
                    }`}
                  >
                    <span
                      className={`h-1.5 w-1.5 rounded-full ${dotStyles[pillar.tone]}`}
                      aria-hidden="true"
                    />
                    {pillar.status}
                  </span>
                </div>

                <div
                  className={`mt-7 inline-flex h-12 w-12 items-center justify-center rounded-2xl border ${
                    isActive
                      ? "border-glow-400/30 bg-glow-400/15 text-glow-200"
                      : "border-white/[0.08] bg-white/[0.04] text-slate-300"
                  }`}
                >
                  <Icon className="h-6 w-6" />
                </div>

                <p className="mt-5 text-[11px] font-semibold uppercase tracking-[0.22em] text-slate-500">
                  {pillar.phase}
                </p>
                <h3 className="mt-1.5 font-display text-2xl font-semibold tracking-tight text-white">
                  {pillar.title}
                </h3>
                <p className="mt-3 flex-1 text-sm leading-relaxed text-slate-400">
                  {pillar.description}
                </p>

                <ul className="mt-6 flex flex-wrap gap-2">
                  {pillar.tags.map((tag) => (
                    <li
                      key={tag}
                      className="rounded-lg border border-white/[0.07] bg-abyss-950/60 px-2.5 py-1 text-[11px] font-medium text-slate-400"
                    >
                      {tag}
                    </li>
                  ))}
                </ul>
              </li>
            );
          })}
        </ol>

        <p className="mt-8 text-center text-sm text-slate-500">{copy.note}</p>
      </div>
    </section>
  );
}

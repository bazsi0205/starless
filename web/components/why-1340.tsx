import {
  IconCode,
  IconDisplay,
  IconLayers,
  IconSpark,
  IconWaves,
} from "@/components/icons";
import { SectionHeading } from "@/components/section-heading";
import { build } from "@/lib/content";
import type { Dictionary } from "@/lib/i18n/types";

const reasonIcons = [
  IconWaves,
  IconDisplay,
  IconLayers,
  IconSpark,
  IconCode,
] as const;

export function Why1340({ dict }: { dict: Dictionary }) {
  const copy = dict.why;

  const specs = [
    { label: copy.specs.build, value: build.id },
    { label: copy.specs.cl, value: build.cl },
    { label: copy.specs.engine, value: build.unreal },
    { label: copy.specs.platform, value: build.platforms.join(" · ") },
  ] as const;

  return (
    <section
      id="miert"
      className="relative scroll-mt-24 border-y border-white/[0.05] bg-abyss-900/40 px-6 py-24 sm:py-28"
    >
      <div
        className="pointer-events-none absolute left-1/2 top-0 h-px w-2/3 -translate-x-1/2 bg-gradient-to-r from-transparent via-glow-400/40 to-transparent"
        aria-hidden="true"
      />

      <div className="mx-auto grid w-full max-w-6xl gap-12 lg:grid-cols-[0.85fr_1.15fr] lg:gap-16">
        <div className="lg:sticky lg:top-28 lg:self-start">
          <SectionHeading
            eyebrow={copy.eyebrow}
            title={
              <>
                {copy.titleLead}{" "}
                <span className="text-gradient-glow">{copy.titleAccent}</span>
              </>
            }
            lead={copy.lead}
          />

          <div className="glass mt-8 rounded-3xl border border-white/[0.08] p-6">
            <div className="flex items-end justify-between gap-4">
              <div>
                <p className="text-[11px] font-semibold uppercase tracking-[0.22em] text-glow-300">
                  {copy.targetLabel}
                </p>
                <p className="mt-1 font-display text-6xl font-semibold leading-none tracking-tight text-white">
                  {build.id}
                </p>
              </div>
              <span className="mb-1 rounded-full border border-white/10 bg-white/[0.04] px-3 py-1 text-xs font-medium text-slate-300">
                {build.seasonName}
              </span>
            </div>

            <dl className="mt-6 divide-y divide-white/[0.06] border-t border-white/[0.06]">
              {specs.map((spec) => (
                <div
                  key={spec.label}
                  className="flex items-center justify-between gap-4 py-3 text-sm"
                >
                  <dt className="text-slate-500">{spec.label}</dt>
                  <dd className="font-medium text-slate-100">{spec.value}</dd>
                </div>
              ))}
            </dl>
          </div>
        </div>

        <ul className="flex flex-col gap-4">
          {copy.reasons.map((reason, index) => {
            const Icon = reasonIcons[index % reasonIcons.length];
            return (
              <li
                key={reason.title}
                className="group flex gap-5 rounded-2xl border border-white/[0.06] bg-abyss-950/50 p-5 transition hover:border-glow-400/20 hover:bg-abyss-950/80 sm:p-6"
              >
                <div className="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border border-glow-400/20 bg-glow-400/[0.08] text-glow-300 transition group-hover:border-glow-400/40 group-hover:bg-glow-400/[0.14]">
                  <Icon className="h-5 w-5" />
                </div>
                <div>
                  <h3 className="font-display text-lg font-semibold tracking-tight text-white">
                    {reason.title}
                  </h3>
                  <p className="mt-1.5 text-sm leading-relaxed text-slate-400">
                    {reason.text}
                  </p>
                </div>
              </li>
            );
          })}

          <li className="mt-2 text-xs leading-relaxed text-slate-500">
            {copy.note}
          </li>
        </ul>
      </div>
    </section>
  );
}

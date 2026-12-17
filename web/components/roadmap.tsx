import { IconCheck } from "@/components/icons";
import { SectionHeading } from "@/components/section-heading";
import type { StatusTone, StepStatus } from "@/lib/content";
import type { Dictionary } from "@/lib/i18n/types";

const chipStyles: Record<StatusTone, string> = {
  active: "border-glow-400/30 bg-glow-400/10 text-glow-200",
  next: "border-indigo-400/30 bg-indigo-400/10 text-indigo-200",
  planned: "border-white/10 bg-white/[0.06] text-slate-400",
};

const phaseStyles: Record<StatusTone, string> = {
  active:
    "border-glow-400/40 bg-glow-400/15 text-glow-100 shadow-[0_0_30px_-8px_rgba(56,189,248,0.6)]",
  next: "border-indigo-400/30 bg-indigo-400/10 text-indigo-200",
  planned: "border-white/10 bg-white/[0.04] text-slate-400",
};

const stepStyles: Record<
  StepStatus,
  { dot: string; title: string; detail: string; row: string }
> = {
  done: {
    dot: "border-emerald-400/50 bg-emerald-400/20 text-emerald-300",
    title: "text-slate-200",
    detail: "text-slate-500",
    row: "",
  },
  current: {
    dot: "border-glow-300 bg-glow-400/25 text-glow-100 ring-4 ring-glow-400/15",
    title: "text-white",
    detail: "text-glow-200/80",
    row: "rounded-xl border border-glow-400/20 bg-glow-400/[0.07] px-3 py-2.5 -mx-3",
  },
  next: {
    dot: "border-indigo-300/50 bg-indigo-400/10 text-indigo-200",
    title: "text-slate-200",
    detail: "text-slate-500",
    row: "",
  },
  planned: {
    dot: "border-white/15 bg-white/[0.03] text-slate-600",
    title: "text-slate-400",
    detail: "text-slate-600",
    row: "",
  },
};

export function Roadmap({ dict }: { dict: Dictionary }) {
  const copy = dict.roadmap;

  return (
    <section id="roadmap" className="relative scroll-mt-24 px-6 py-24 sm:py-28">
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

        <div className="mt-14 grid gap-5 lg:grid-cols-3">
          {copy.phases.map((phase) => (
            <article
              key={phase.phase}
              className={`flex flex-col rounded-3xl border p-6 sm:p-7 ${
                phase.tone === "active"
                  ? "border-glow-400/25 bg-gradient-to-b from-glow-400/[0.08] to-abyss-900/40"
                  : "border-white/[0.07] bg-white/[0.02]"
              }`}
            >
              <div className="flex items-start justify-between gap-4">
                <span
                  className={`inline-flex h-12 w-12 items-center justify-center rounded-2xl border font-display text-xl font-bold ${
                    phaseStyles[phase.tone]
                  }`}
                >
                  {phase.phase}
                </span>
                <span
                  className={`inline-flex items-center rounded-full border px-3 py-1 text-[11px] font-medium ${
                    chipStyles[phase.tone]
                  }`}
                >
                  {phase.status}
                </span>
              </div>

              <h3 className="mt-5 font-display text-xl font-semibold tracking-tight text-white">
                {phase.title}
              </h3>
              <p className="mt-1.5 text-sm text-slate-400">{phase.summary}</p>

              <ol className="mt-6 flex flex-col gap-4 border-t border-white/[0.06] pt-6">
                {phase.steps.map((step) => {
                  const style = stepStyles[step.status];
                  return (
                    <li key={step.title} className={`flex gap-3.5 ${style.row}`}>
                      <span
                        className={`mt-0.5 inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-full border ${style.dot}`}
                        aria-label={copy.statusLabels[step.status]}
                      >
                        {step.status === "done" ? (
                          <IconCheck className="h-3 w-3" strokeWidth={2.4} />
                        ) : step.status === "current" ? (
                          <span className="h-1.5 w-1.5 rounded-full bg-glow-200 motion-pulse-soft" />
                        ) : step.status === "next" ? (
                          <span className="h-1.5 w-1.5 rounded-full bg-indigo-300/80" />
                        ) : null}
                      </span>
                      <div className="min-w-0">
                        <p className={`text-sm font-medium ${style.title}`}>
                          {step.title}
                        </p>
                        <p className={`mt-0.5 text-xs ${style.detail}`}>
                          {step.detail}
                        </p>
                      </div>
                    </li>
                  );
                })}
              </ol>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}

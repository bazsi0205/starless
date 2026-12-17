import { IconPlus } from "@/components/icons";
import type { FaqItem } from "@/lib/content";

export function FaqList({ items }: { items: FaqItem[] }) {
  return (
    <div className="flex flex-col gap-3">
      {items.map((faq) => (
        <details
          key={faq.question}
          className="faq-item group rounded-2xl border border-white/[0.07] bg-white/[0.02] transition open:border-glow-400/25 open:bg-glow-400/[0.04]"
        >
          <summary className="flex cursor-pointer list-none items-center justify-between gap-5 px-5 py-4 text-left sm:px-6 sm:py-5 [&::-webkit-details-marker]:hidden">
            <span className="text-sm font-medium text-slate-100 sm:text-base">
              {faq.question}
            </span>
            <span className="faq-icon inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-lg border border-white/10 bg-white/[0.04] text-glow-300 transition-transform duration-300">
              <IconPlus className="h-4 w-4" />
            </span>
          </summary>
          <p className="px-5 pb-5 text-sm leading-relaxed text-slate-400 sm:px-6 sm:pb-6">
            {faq.answer}
          </p>
        </details>
      ))}
    </div>
  );
}

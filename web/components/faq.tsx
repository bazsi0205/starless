import Link from "next/link";

import { FaqList } from "@/components/faq-list";
import { IconArrowRight } from "@/components/icons";
import { SectionHeading } from "@/components/section-heading";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";

type FaqSectionProps = {
  lang: Lang;
  dict: Dictionary;
  limit?: number;
  showAllLink?: boolean;
};

export function FaqSection({
  lang,
  dict,
  limit = 4,
  showAllLink = true,
}: FaqSectionProps) {
  const copy = dict.faq;
  const items = copy.items.slice(0, limit);

  return (
    <section id="gyik" className="relative scroll-mt-24 px-6 py-24 sm:py-28">
      <div className="mx-auto grid w-full max-w-6xl gap-12 lg:grid-cols-[0.8fr_1.2fr] lg:gap-16">
        <div className="lg:sticky lg:top-28 lg:self-start">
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
          {showAllLink ? (
            <Link
              href={routes.faq(lang)}
              className="mt-7 inline-flex items-center gap-2 rounded-xl border border-white/10 bg-white/[0.04] px-5 py-3 text-sm font-semibold text-slate-100 transition hover:border-glow-400/30 hover:bg-white/[0.07]"
            >
              {copy.allLink}
              <IconArrowRight className="h-4 w-4 text-glow-300" />
            </Link>
          ) : null}
        </div>

        <FaqList items={items} />
      </div>
    </section>
  );
}

import Link from "next/link";

import { IconArrowRight } from "@/components/icons";
import { PageHero } from "@/components/page-hero";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";

type NotFoundContentProps = {
  lang: Lang;
  dict: Dictionary;
};

export function NotFoundContent({ lang, dict }: NotFoundContentProps) {
  const copy = dict.notFound;

  return (
    <main>
      <PageHero eyebrow={copy.eyebrow} title={copy.title} lead={copy.lead}>
        <div className="mt-8 flex flex-col gap-3 sm:flex-row">
          <Link
            href={routes.home(lang)}
            className="inline-flex items-center justify-center gap-2 rounded-xl bg-glow-400 px-6 py-3.5 text-sm font-semibold text-abyss-950 shadow-[0_10px_40px_-12px_rgba(56,189,248,0.8)] transition hover:bg-glow-300"
          >
            {copy.home}
            <IconArrowRight className="h-4 w-4" />
          </Link>
          <Link
            href={routes.news(lang)}
            className="inline-flex items-center justify-center rounded-xl border border-white/10 bg-white/[0.04] px-6 py-3.5 text-sm font-semibold text-slate-100 transition hover:border-white/20 hover:bg-white/[0.08]"
          >
            {copy.news}
          </Link>
        </div>
      </PageHero>
    </main>
  );
}

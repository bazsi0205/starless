import Link from "next/link";

import { IconArrowRight } from "@/components/icons";
import { NewsCard } from "@/components/news-card";
import { SectionHeading } from "@/components/section-heading";
import { SourceBadge } from "@/components/source-badge";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";
import { formatNewsDate, type NewsFeed } from "@/lib/news";

type NewsSectionProps = {
  lang: Lang;
  dict: Dictionary;
  feed: NewsFeed;
  limit?: number;
  showAllLink?: boolean;
};

export function NewsSection({
  lang,
  dict,
  feed,
  limit = 3,
  showAllLink = true,
}: NewsSectionProps) {
  const copy = dict.news;
  const items = feed.items.slice(0, limit);

  return (
    <section
      id="hirek"
      className="relative scroll-mt-24 border-y border-white/[0.05] bg-abyss-900/40 px-6 py-24 sm:py-28"
    >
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

        <div className="mt-6 flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-slate-500">
          <SourceBadge dict={dict} source={feed.source} />
          <span>
            {copy.updatedLabel}:{" "}
            <time dateTime={feed.updated}>
              {formatNewsDate(feed.updated, lang)}
            </time>
          </span>
        </div>

        <div className="mt-8 grid gap-5 md:grid-cols-3">
          {items.map((item, index) => (
            <NewsCard
              key={item.id}
              item={item}
              lang={lang}
              dict={dict}
              featured={index === 0}
            />
          ))}
        </div>

        {showAllLink ? (
          <div className="mt-10 flex justify-center">
            <Link
              href={routes.news(lang)}
              className="inline-flex items-center gap-2 rounded-xl border border-white/10 bg-white/[0.04] px-5 py-3 text-sm font-semibold text-slate-100 transition hover:border-glow-400/30 hover:bg-white/[0.07]"
            >
              {copy.allLink}
              <IconArrowRight className="h-4 w-4 text-glow-300" />
            </Link>
          </div>
        ) : null}
      </div>
    </section>
  );
}

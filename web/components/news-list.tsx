import { NewsCard } from "@/components/news-card";
import { PageHero } from "@/components/page-hero";
import { SourceBadge } from "@/components/source-badge";
import type { Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";
import { formatNewsDate } from "@/lib/news";
import { getNewsFeed } from "@/lib/news-feed";

type NewsListProps = {
  lang: Lang;
  dict: Dictionary;
};

export async function NewsList({ lang, dict }: NewsListProps) {
  const feed = await getNewsFeed(lang);
  const copy = dict.newsPage;

  return (
    <main>
      <PageHero eyebrow={copy.eyebrow} title={copy.title} lead={copy.lead}>
        <div className="mt-7 flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-slate-400">
          <SourceBadge dict={dict} source={feed.source} />
          <span>
            {dict.news.updatedLabel}:{" "}
            <time dateTime={feed.updated}>
              {formatNewsDate(feed.updated, lang)}
            </time>
          </span>
        </div>
      </PageHero>

      <section className="px-6 py-16 sm:py-20">
        <div className="mx-auto w-full max-w-6xl">
          <div className="grid gap-5 md:grid-cols-2 lg:grid-cols-3">
            {feed.items.map((item, index) => (
              <NewsCard
                key={item.id}
                item={item}
                lang={lang}
                dict={dict}
                featured={index === 0}
              />
            ))}
          </div>
        </div>
      </section>
    </main>
  );
}

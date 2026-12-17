import Link from "next/link";
import { notFound } from "next/navigation";

import { IconArrowLeft } from "@/components/icons";
import { NewsCard } from "@/components/news-card";
import { SourceBadge } from "@/components/source-badge";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";
import { getNewsFeed } from "@/lib/news-feed";

type NewsArticleProps = {
  lang: Lang;
  slug: string;
  dict: Dictionary;
};

export async function NewsArticle({ lang, slug, dict }: NewsArticleProps) {
  const feed = await getNewsFeed(lang);
  const item = feed.items.find((entry) => entry.slug === slug);
  if (!item) notFound();

  const copy = dict.news;
  const backHref = routes.news(lang);
  const more = feed.items
    .filter((entry) => entry.id !== item.id)
    .slice(0, 2);

  return (
    <main>
      <article>
        <header className="sky-gradient relative isolate overflow-hidden border-b border-white/[0.05] px-6 pb-14 pt-32 sm:pb-16 sm:pt-40">
          <div
            className="grid-overlay pointer-events-none absolute inset-0 -z-10"
            aria-hidden="true"
          />
          <div
            className="pointer-events-none absolute -right-24 top-0 -z-10 h-80 w-80 rounded-full bg-glow-500/15 blur-[100px]"
            aria-hidden="true"
          />

          <div className="mx-auto w-full max-w-3xl">
            <Link
              href={backHref}
              className="inline-flex items-center gap-2 text-sm font-medium text-glow-200 transition hover:text-white"
            >
              <IconArrowLeft className="h-4 w-4" />
              {copy.back}
            </Link>

            <div className="mt-8 flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-slate-400">
              <time dateTime={item.date} className="font-medium">
                {item.dateLabel}
              </time>
              <span className="rounded-full border border-glow-400/25 bg-glow-400/10 px-2.5 py-0.5 text-[11px] font-medium text-glow-200">
                {item.tag}
              </span>
              <span>
                {copy.team} · {copy.phase}
              </span>
            </div>

            <h1 className="mt-5 font-display text-4xl font-semibold leading-[1.1] tracking-tight text-white sm:text-5xl">
              {item.title}
            </h1>
            <p className="mt-5 text-lg leading-relaxed text-slate-300">
              {item.excerpt}
            </p>
          </div>
        </header>

        <div className="px-6 py-14 sm:py-16">
          <div className="mx-auto w-full max-w-3xl">
            <div className="flex flex-col gap-5 text-base leading-relaxed text-slate-300 sm:text-[17px]">
              {item.body.map((paragraph, index) => (
                <p key={index}>{paragraph}</p>
              ))}
            </div>

            <div className="mt-10 flex flex-wrap items-center justify-between gap-4 border-t border-white/[0.07] pt-6">
              <SourceBadge dict={dict} source={feed.source} />
              <Link
                href={backHref}
                className="inline-flex items-center gap-2 text-sm font-medium text-glow-200 transition hover:text-white"
              >
                <IconArrowLeft className="h-4 w-4" />
                {copy.back}
              </Link>
            </div>

            {more.length > 0 ? (
              <aside className="mt-16">
                <h2 className="font-display text-2xl font-semibold tracking-tight text-white">
                  {copy.moreTitle}
                </h2>
                <div className="mt-6 grid gap-5 md:grid-cols-2">
                  {more.map((entry) => (
                    <NewsCard
                      key={entry.id}
                      item={entry}
                      lang={lang}
                      dict={dict}
                    />
                  ))}
                </div>
              </aside>
            ) : null}
          </div>
        </div>
      </article>
    </main>
  );
}

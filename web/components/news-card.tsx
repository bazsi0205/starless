import Link from "next/link";

import { IconArrowRight } from "@/components/icons";
import { routes, type Lang } from "@/lib/i18n";
import type { Dictionary } from "@/lib/i18n/types";
import type { NewsItem } from "@/lib/news";

type NewsCardProps = {
  item: NewsItem;
  lang: Lang;
  dict: Dictionary;
  featured?: boolean;
};

export function NewsCard({
  item,
  lang,
  dict,
  featured = false,
}: NewsCardProps) {
  const href = routes.newsItem(lang, item.slug);

  return (
    <article
      className={`group relative flex flex-col rounded-3xl border p-6 transition sm:p-7 ${
        featured
          ? "border-glow-400/25 bg-gradient-to-b from-glow-400/[0.09] to-abyss-950/60"
          : "border-white/[0.07] bg-abyss-950/50 hover:border-white/[0.14]"
      }`}
    >
      <div className="flex items-center justify-between gap-3">
        <time dateTime={item.date} className="text-xs font-medium text-slate-400">
          {item.dateLabel}
        </time>
        <span
          className={`rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${
            featured
              ? "border-glow-400/30 bg-glow-400/10 text-glow-200"
              : "border-white/10 bg-white/[0.04] text-slate-400"
          }`}
        >
          {item.tag}
        </span>
      </div>

      <h3 className="mt-5 font-display text-xl font-semibold leading-snug tracking-tight text-white">
        <Link
          href={href}
          className="rounded-sm outline-none after:absolute after:inset-0 after:rounded-3xl focus-visible:after:ring-2 focus-visible:after:ring-glow-300"
        >
          {item.title}
        </Link>
      </h3>
      <p className="mt-3 flex-1 text-sm leading-relaxed text-slate-400">
        {item.excerpt}
      </p>

      <div
        className="mt-6 h-px w-full bg-gradient-to-r from-glow-400/40 via-white/[0.06] to-transparent"
        aria-hidden="true"
      />
      <div className="mt-4 flex items-center justify-between gap-3 text-xs">
        <p className="text-slate-500">
          {dict.news.team} · {dict.news.phase}
        </p>
        <span
          className="inline-flex items-center gap-1.5 font-medium text-glow-200 transition-all group-hover:gap-2.5"
          aria-hidden="true"
        >
          {dict.news.readMore}
          <IconArrowRight className="h-3.5 w-3.5" />
        </span>
      </div>
    </article>
  );
}

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { NewsArticle } from "@/components/news-article";
import { getDictionary, routes } from "@/lib/i18n";
import { getBundledCatalog } from "@/lib/news";
import { getNewsFeed } from "@/lib/news-feed";

export function generateStaticParams() {
  return getBundledCatalog().items.map((item) => ({
    lang: "en",
    slug: item.slug.en,
  }));
}

export async function generateMetadata({
  params,
}: PageProps<"/[lang]/news/[slug]">): Promise<Metadata> {
  const { lang: rawLang, slug } = await params;
  if (rawLang !== "en") return {};

  const feed = await getNewsFeed("en");
  const item = feed.items.find((entry) => entry.slug === slug);
  if (!item) return {};

  return {
    title: item.title,
    description: item.excerpt,
    alternates: { canonical: routes.newsItem("en", item.slug) },
  };
}

export default async function NewsArticlePage({
  params,
}: PageProps<"/[lang]/news/[slug]">) {
  const { lang: rawLang, slug } = await params;
  if (rawLang !== "en") notFound();

  return <NewsArticle lang="en" slug={slug} dict={getDictionary("en")} />;
}

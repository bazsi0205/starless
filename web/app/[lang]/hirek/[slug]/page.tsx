import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { NewsArticle } from "@/components/news-article";
import { getDictionary, routes } from "@/lib/i18n";
import { getBundledCatalog } from "@/lib/news";
import { getNewsFeed } from "@/lib/news-feed";

export function generateStaticParams() {
  return getBundledCatalog().items.map((item) => ({
    lang: "hu",
    slug: item.slug.hu,
  }));
}

export async function generateMetadata({
  params,
}: PageProps<"/[lang]/hirek/[slug]">): Promise<Metadata> {
  const { lang: rawLang, slug } = await params;
  if (rawLang !== "hu") return {};

  const feed = await getNewsFeed("hu");
  const item = feed.items.find((entry) => entry.slug === slug);
  if (!item) return {};

  return {
    title: item.title,
    description: item.excerpt,
    alternates: { canonical: routes.newsItem("hu", item.slug) },
  };
}

export default async function HirPage({
  params,
}: PageProps<"/[lang]/hirek/[slug]">) {
  const { lang: rawLang, slug } = await params;
  if (rawLang !== "hu") notFound();

  return <NewsArticle lang="hu" slug={slug} dict={getDictionary("hu")} />;
}

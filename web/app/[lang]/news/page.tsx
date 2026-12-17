import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { NewsList } from "@/components/news-list";
import { getDictionary, routes } from "@/lib/i18n";
import { requireLang } from "@/lib/i18n-server";

export function generateStaticParams() {
  return [{ lang: "en" }];
}

export async function generateMetadata({
  params,
}: PageProps<"/[lang]/news">): Promise<Metadata> {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "en") return {};

  const dict = getDictionary(lang);
  return {
    title: dict.newsPage.title,
    description: dict.newsPage.lead,
    alternates: { canonical: routes.news(lang) },
  };
}

export default async function NewsPage({
  params,
}: PageProps<"/[lang]/news">) {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "en") notFound();

  return <NewsList lang={lang} dict={getDictionary(lang)} />;
}

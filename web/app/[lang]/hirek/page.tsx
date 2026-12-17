import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { NewsList } from "@/components/news-list";
import { getDictionary, routes } from "@/lib/i18n";
import { requireLang } from "@/lib/i18n-server";

export function generateStaticParams() {
  return [{ lang: "hu" }];
}

export async function generateMetadata({
  params,
}: PageProps<"/[lang]/hirek">): Promise<Metadata> {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "hu") return {};

  const dict = getDictionary(lang);
  return {
    title: dict.newsPage.title,
    description: dict.newsPage.lead,
    alternates: { canonical: routes.news(lang) },
  };
}

export default async function HirekPage({
  params,
}: PageProps<"/[lang]/hirek">) {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "hu") notFound();

  return <NewsList lang={lang} dict={getDictionary(lang)} />;
}

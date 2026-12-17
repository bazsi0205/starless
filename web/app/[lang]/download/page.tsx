import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { DownloadPage } from "@/components/download-page";
import { getDictionary, routes } from "@/lib/i18n";
import { requireLang } from "@/lib/i18n-server";

export function generateStaticParams() {
  return [{ lang: "en" }];
}

export async function generateMetadata({
  params,
}: PageProps<"/[lang]/download">): Promise<Metadata> {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "en") return {};

  const copy = getDictionary(lang).downloadPage;
  return {
    title: `${copy.title} – ${copy.eyebrow}`,
    description: copy.lead,
    alternates: { canonical: routes.download(lang) },
  };
}

export default async function DownloadPageRoute({
  params,
}: PageProps<"/[lang]/download">) {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "en") notFound();

  return <DownloadPage lang={lang} dict={getDictionary(lang)} />;
}

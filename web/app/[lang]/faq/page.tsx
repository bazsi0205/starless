import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { FaqPage } from "@/components/faq-page";
import { getDictionary, routes } from "@/lib/i18n";
import { requireLang } from "@/lib/i18n-server";

export function generateStaticParams() {
  return [{ lang: "en" }];
}

export async function generateMetadata({
  params,
}: PageProps<"/[lang]/faq">): Promise<Metadata> {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "en") return {};

  const dict = getDictionary(lang);
  return {
    title: dict.faqPage.title,
    description: dict.faqPage.lead,
    alternates: { canonical: routes.faq(lang) },
  };
}

export default async function FaqPageRoute({
  params,
}: PageProps<"/[lang]/faq">) {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "en") notFound();

  return <FaqPage dict={getDictionary(lang)} />;
}

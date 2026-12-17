import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { FaqPage } from "@/components/faq-page";
import { getDictionary, routes } from "@/lib/i18n";
import { requireLang } from "@/lib/i18n-server";

export function generateStaticParams() {
  return [{ lang: "hu" }];
}

export async function generateMetadata({
  params,
}: PageProps<"/[lang]/gyik">): Promise<Metadata> {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "hu") return {};

  const dict = getDictionary(lang);
  return {
    title: dict.faqPage.title,
    description: dict.faqPage.lead,
    alternates: { canonical: routes.faq(lang) },
  };
}

export default async function GyikPage({ params }: PageProps<"/[lang]/gyik">) {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  if (lang !== "hu") notFound();

  return <FaqPage dict={getDictionary(lang)} />;
}

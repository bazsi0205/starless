import type { Metadata } from "next";

import { Cta } from "@/components/cta";
import { FaqSection } from "@/components/faq";
import { Hero } from "@/components/hero";
import { NewsSection } from "@/components/news";
import { Pillars } from "@/components/pillars";
import { Roadmap } from "@/components/roadmap";
import { Why1340 } from "@/components/why-1340";
import { getDictionary } from "@/lib/i18n";
import { requireLang } from "@/lib/i18n-server";
import { getNewsFeed } from "@/lib/news-feed";

export async function generateMetadata({
  params,
}: PageProps<"/[lang]">): Promise<Metadata> {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);

  return {
    alternates: {
      canonical: `/${lang}`,
      languages: { hu: "/hu", en: "/en", "x-default": "/hu" },
    },
  };
}

export default async function HomePage({ params }: PageProps<"/[lang]">) {
  const { lang: rawLang } = await params;
  const lang = requireLang(rawLang);
  const dict = getDictionary(lang);
  const feed = await getNewsFeed(lang);

  return (
    <main>
      <Hero lang={lang} dict={dict} />
      <Pillars dict={dict} />
      <Why1340 dict={dict} />
      <Roadmap dict={dict} />
      <NewsSection lang={lang} dict={dict} feed={feed} />
      <FaqSection lang={lang} dict={dict} />
      <Cta lang={lang} dict={dict} />
    </main>
  );
}

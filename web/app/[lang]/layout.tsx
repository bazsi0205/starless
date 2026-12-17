import type { Metadata, Viewport } from "next";
import { Inter, Space_Grotesk } from "next/font/google";

import "../globals.css";
import { SiteFooter } from "@/components/site-footer";
import { SiteHeader } from "@/components/site-header";
import { getDictionary, isLang, LANGS } from "@/lib/i18n";
import { getSlugPairs } from "@/lib/news";
import { getSiteUrl } from "@/lib/site";

const inter = Inter({
  subsets: ["latin", "latin-ext"],
  variable: "--font-inter",
  display: "swap",
});

const spaceGrotesk = Space_Grotesk({
  subsets: ["latin", "latin-ext"],
  variable: "--font-space-grotesk",
  display: "swap",
});

export function generateStaticParams() {
  return LANGS.map((lang) => ({ lang }));
}

export async function generateMetadata({
  params,
}: LayoutProps<"/[lang]">): Promise<Metadata> {
  const { lang: rawLang } = await params;
  const lang = isLang(rawLang) ? rawLang : "hu";
  const dict = getDictionary(lang);

  return {
    metadataBase: new URL(getSiteUrl()),
    title: {
      default: dict.meta.title,
      template: "%s · Starless",
    },
    description: dict.meta.description,
    applicationName: "Starless",
    keywords: dict.meta.keywords,
    authors: [{ name: "Starless" }],
    openGraph: {
      type: "website",
      locale: dict.meta.ogLocale,
      url: `/${lang}`,
      siteName: "Starless",
      title: dict.meta.title,
      description: dict.meta.ogDescription,
    },
    twitter: {
      card: "summary_large_image",
      title: dict.meta.title,
      description: dict.meta.ogDescription,
    },
    robots: {
      index: true,
      follow: true,
    },
  };
}

export const viewport: Viewport = {
  themeColor: "#03050c",
  colorScheme: "dark",
};

export default async function RootLayout({
  children,
  params,
}: LayoutProps<"/[lang]">) {
  const { lang: rawLang } = await params;
  // Ismeretlen nyelvű cím (pl. /nope, /de) esetén itt még nem hívunk
  // notFound()-et: az a layouton belüli not-found határt megkerülné, és a
  // Next beépített 404 oldalát kapnánk. A magyar fordítás a tartalék, a
  // cím fordítását pedig az adott oldal requireLang()/notFound() hívása
  // intézi, amit az app/[lang]/not-found.tsx fog el.
  const lang = isLang(rawLang) ? rawLang : "hu";
  const dict = getDictionary(lang);

  return (
    <html
      lang={lang}
      className={`${inter.variable} ${spaceGrotesk.variable} scroll-smooth`}
    >
      <body className="min-h-screen bg-abyss-950 font-sans text-slate-200 antialiased">
        <SiteHeader lang={lang} labels={dict.nav} slugPairs={getSlugPairs()} />
        {children}
        <SiteFooter lang={lang} dict={dict} />
      </body>
    </html>
  );
}

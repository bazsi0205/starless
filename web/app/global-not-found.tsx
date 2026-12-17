import type { Metadata } from "next";
import { Inter, Space_Grotesk } from "next/font/google";
import Link from "next/link";

import "./globals.css";

const inter = Inter({
  subsets: ["latin", "latin-ext"],
  variable: "--font-inter",
  display: "swap",
  preload: false,
});

const spaceGrotesk = Space_Grotesk({
  subsets: ["latin", "latin-ext"],
  variable: "--font-space-grotesk",
  display: "swap",
  preload: false,
});

export const metadata: Metadata = {
  title: "404 – Starless",
  description:
    "A keresett oldal nem található. · The page you are looking for was not found.",
};

/**
 * Globális 404 minden olyan címre, amely egyáltalán nem illeszkedik egyetlen
 * útvonalra sem (pl. /ez-nem-letezik). A `[lang]` alatti ismert címek
 * hiányzó oldalait a `app/[lang]/not-found.tsx` kezeli.
 */
export default function GlobalNotFound() {
  return (
    <html
      lang="hu"
      className={`${inter.variable} ${spaceGrotesk.variable} scroll-smooth`}
    >
      <body className="min-h-screen bg-abyss-950 font-sans text-slate-200 antialiased">
        <main className="sky-gradient relative isolate flex min-h-screen items-center justify-center overflow-hidden px-6 py-24">
          <div
            className="grid-overlay pointer-events-none absolute inset-0 -z-10"
            aria-hidden="true"
          />
          <div className="mx-auto w-full max-w-xl text-center">
            <p className="text-gradient-glow font-display text-7xl font-semibold tracking-tight sm:text-8xl">
              404
            </p>
            <h1 className="mt-4 font-display text-3xl font-semibold tracking-tight text-white sm:text-4xl">
              Nincs ilyen oldal · Page not found
            </h1>
            <p className="mt-4 text-base leading-relaxed text-slate-400">
              Lehet, hogy elírás történt, vagy az oldal elköltözött.
              <br />
              The address may be mistyped or the page has moved.
            </p>
            <div className="mt-8 flex flex-col justify-center gap-3 sm:flex-row">
              <Link
                href="/hu"
                hrefLang="hu"
                className="inline-flex items-center justify-center rounded-xl bg-glow-400 px-6 py-3.5 text-sm font-semibold text-abyss-950 shadow-[0_10px_40px_-12px_rgba(56,189,248,0.8)] transition hover:bg-glow-300"
              >
                Magyar oldal
              </Link>
              <Link
                href="/en"
                hrefLang="en"
                className="inline-flex items-center justify-center rounded-xl border border-white/10 bg-white/[0.04] px-6 py-3.5 text-sm font-semibold text-slate-100 transition hover:border-white/20 hover:bg-white/[0.08]"
              >
                English site
              </Link>
            </div>
          </div>
        </main>
      </body>
    </html>
  );
}

# Starless – Weboldal

A Starless nyilvános felülete: **Next.js 16 (App Router) + TypeScript + Tailwind CSS 4**, mélykék–cián, éjszakai hangulattal. **Kétnyelvű (magyar `/hu`, angol `/en`)**, külön oldalakkal (Hírek, Letöltés, GYIK), a híreket pedig a saját Rust API-ból (vagy annak hiányában a beépített `content/news.json`-ból) kapja.

## Futtatás

```powershell
# fejlesztői szerver – http://localhost:3000 (átirányít a /hu-ra)
npm run dev

# produkciós build és futtatás
npm run build
npm run start

# lint
npm run lint
```

> Windows PowerShellen, ha az `npm` szkriptblokkolás miatt nem indul: használd az `npm.cmd`-t
> (`& "C:\Program Files\nodejs\npm.cmd" run dev`), vagy engedélyezd egyszer:
> `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

Ha a Rust API is fut (`cargo run -p starless-api` a repó gyökeréből), a build az API-ból kéri a híreket; ha nem érhető el, csendben a helyi `content/news.json`-ra esik vissza.

## Útvonalak

| Oldal | Magyar | Angol |
|---|---|---|
| Főoldal | `/hu` | `/en` |
| Hírek lista | `/hu/hirek` | `/en/news` |
| Hírek részletek | `/hu/hirek/<magyar-slug>` | `/en/news/<angol-slug>` |
| Letöltés | `/hu/letoltes` | `/en/download` |
| GYIK | `/hu/gyik` | `/en/faq` |

- A `/` → `/hu`, a `/hirek`, `/letoltes`, `/gyik`, `/news`, `/download`, `/faq` pedig a megfelelő nyelvű oldalra irányít (`next.config.ts`).
- A rossz nyelvű útvonal (pl. `/hu/news`, `/en/hirek`) szintén átirányít a helyesre.
- A nyelvváltó a fejlécben ugyanarra az oldalra visz a másik nyelven; hír részleteknél a magyar és angol slugot is átfordítja.
- 404: az ismert útvonalak hiányzó oldalait (`/hu/hirek/nem-letezik`) a `app/[lang]/not-found.tsx` kezeli a szokásos fejléccel/lábléccel; a semmilyen útvonalra nem illeszkedő címeket (`/nope`, `/xx/yy`) a témázott, kétnyelvű `app/global-not-found.tsx`.

## Felépítés

```
web/
├─ app/
│  ├─ [lang]/
│  │  ├─ layout.tsx         # html lang, betűtípusok, metadata, fejléc + lábléc, generateStaticParams
│  │  ├─ page.tsx           # főoldal (hero, szakaszok, roadmap, hírek, GYIK, CTA)
│  │  ├─ not-found.tsx      # 404 a layouton belül (magyar/angol szöveg)
│  │  ├─ hirek/             # /hu/hirek és /hu/hirek/[slug]
│  │  ├─ news/              # /en/news és /en/news/[slug]
│  │  ├─ letoltes/          # /hu/letoltes
│  │  ├─ download/          # /en/download
│  │  ├─ gyik/              # /hu/gyik
│  │  └─ faq/               # /en/faq
│  ├─ global-not-found.tsx  # globális 404 (teljes HTML dokumentum, kétnyelvű)
│  ├─ globals.css           # Tailwind 4 téma (abyss / glow színek), háttér, hullámok, animációk
│  └─ icon.svg              # favicon (Starless jel)
├─ components/
│  ├─ site-header.tsx       # ragadós fejléc, aktív menüpont, HU/EN váltó, mobil menü (kliens komponens)
│  ├─ hero.tsx              # hero + launcher-előnézet + hullámok
│  ├─ pillars.tsx           # A → B → C szakaszok
│  ├─ why-1340.tsx          # „Miért a 13.40?” + célverzió kártya
│  ├─ roadmap.tsx           # állapot / mérföldkövek
│  ├─ news.tsx              # hírek szekció a főoldalon (NewsSection)
│  ├─ news-card.tsx, news-list.tsx, news-article.tsx
│  ├─ source-badge.tsx      # „Hírek forrása: Starless API / Helyi tartalom” jelvény
│  ├─ faq.tsx, faq-list.tsx, faq-page.tsx
│  ├─ page-hero.tsx         # közös fejléc az aloldalaknak
│  ├─ download-page.tsx     # letöltés oldal tartalma
│  ├─ not-found-content.tsx # a layouton belüli 404 tartalma
│  ├─ cta.tsx, site-footer.tsx, section-heading.tsx, logo.tsx, icons.tsx
├─ content/
│  └─ news.json             # a hírek egyetlen forrása (magyar + angol szöveg és slug)
├─ lib/
│  ├─ i18n/
│  │  ├─ types.ts           # Dictionary és részeinek típusai
│  │  ├─ hu.ts, en.ts       # a teljes magyar és angol szöveg
│  │  └─ index.ts           # LANGS, isLang, getDictionary, otherLang, routes
│  ├─ i18n-server.ts        # requireLang() – érvénytelen nyelv esetén notFound()
│  ├─ content.ts            # nyelvfüggetlen adatok (build) és közös típusok
│  ├─ news.ts               # hírtípusok, fordítás, dátumformázás, slug-párok (kliensbarát)
│  ├─ news-feed.ts          # szerveroldali hírlekérés: API → fallback helyi JSON ("use cache")
│  ├─ navigation.ts         # menüpontok, aktív állapot, nyelvváltó link
│  └─ site.ts               # az oldal nyilvános URL-je metadata-hoz
├─ next.config.ts           # cacheComponents, partialPrefetching, globalNotFound, redirects, turbopack
└─ package.json
```

## Hogyan szerkesszem?

| Mit szeretnél? | Hol? |
|---|---|
| Célverzió adatai (build, CL, UE, platform) | `lib/content.ts` → `build` |
| Bármilyen szöveg (magyar / angol) | `lib/i18n/hu.ts` / `lib/i18n/en.ts` |
| Menüpontok, lábléc, hero, kártyák | `lib/i18n/*.ts` megfelelő szakasza (`nav`, `hero`, `pillars`, …) |
| Állapot / mérföldkövek | `roadmap` a szótárakban (státuszok: `done`, `current`, `next`, `planned`) |
| Letöltési oldal tartalma | `downloadPage` a szótárakban |
| GYIK | `faq.items` a szótárakban |
| Hírek | `content/news.json` |

A szótárak típusellenőrzöttek: ha a `lib/i18n/types.ts`-ben egy mezőt hozzáadsz vagy átnevelsz, a TypeScript jelzi, ha a magyar vagy angol változatból hiányzik.

### Új hír hozzáadása

A `content/news.json` `items` tömbjének **elejére** vegyél fel egy új objektumot:

```json
{
  "id": "sajat-azonosito",
  "date": "2026-12-20",
  "tag": { "hu": "Launcher", "en": "Launcher" },
  "slug": { "hu": "magyar-url-neve", "en": "english-url-slug" },
  "title": { "hu": "Cím", "en": "Title" },
  "excerpt": { "hu": "Rövid összefoglaló", "en": "Short summary" },
  "body": {
    "hu": ["Első bekezdés.", "Második bekezdés."],
    "en": ["First paragraph.", "Second paragraph."]
  }
}
```

- A `date` mindig `ÉÉÉÉ-HH-NN` formátumú; a megjelenített dátumot a weboldal formázza (magyarul „2026. december 16.”, angolul „16 December 2026”).
- Mindkét nyelvhez kell szöveg és slug. A `slug` csak kisbetűt, számot és kötőjelet tartalmazzon (ékezet nélkül).
- Ugyanezt a fájlt olvassa be a Rust `starless-core` is (`include_str!`), és ebből seedeli az API a `news` táblát első induláskor. A Rust oldalon a JSON szerkezetét a `crates/starless-core/src/news.rs` írja le (`NewsItem::validate` ellenőrzi a szabályokat).
- Ha az API adatbázisában már vannak hírek, az adatbázis az elsődleges: a `news.json` későbbi módosításait `STARLESS_RESEED=1`-gyel (vagy üres `starless.db`-vel) lehet betölteni, illetve a hírek az API admin végpontjain (`POST/PUT/DELETE /api/v1/news`, `Authorization: Bearer $STARLESS_ADMIN_TOKEN`) keresztül szerkeszthetők.
- A híroldalak a `generateStaticParams`-szel a build idején generálódnak a helyi JSON slugjaiból; ha az API több hírt adna vissza, azokat is dinamikusan kiszolgálja az oldal.

## Környezeti változók

| Változó | Alapértelmezés | Mire való? |
|---|---|---|
| `STARLESS_API_URL` | `http://127.0.0.1:8080` | A Rust API címe, ahonnan a hírek érkeznek. Ha nem érhető el (1,5 mp timeout), a web a helyi `content/news.json`-ra esik vissza. |
| `NEXT_PUBLIC_SITE_URL` | – | Az oldal nyilvános címe (canonical, Open Graph URL-ek), pl. `https://starless.example`. |
| `VERCEL_PROJECT_PRODUCTION_URL` | – | Vercelen automatikusan beállított éles domain; ha van, a site URL ehhez igazodik. |

A hírlekérés `"use cache"` + `cacheLife("minutes")` + `cacheTag("news")` alatt fut, ezért a build (vagy a cache frissülése) idején kérdezi le az API-t. A honlap jelvénye mutatja, hogy a hírek az API-ból (`Starless API`) vagy a helyi tartalomból (`Helyi tartalom`) származnak.

## Fontos tudnivalók

- **Next.js 16 + Cache Components:** az oldal statikusan prerenderelődik. Emiatt a láblécben az évszám konstans (`const year = 2026`) – év végén kézzel frissítsd. Ne hívj `new Date()`-et szerverkomponensben build közben.
- **A `[lang]` a gyökér szegmens.** A `layout.tsx` szándékosan nem hív `notFound()`-et érvénytelen nyelvnél (pl. `/nope`, `/de`): csak a magyar szótárt használja tartalékként, és az oldal `requireLang()`-je vált ki 404-et, amit a `[lang]/not-found.tsx` kap el – így a témázott oldal jelenik meg a Next alapértelmezett 404-je helyett.
- **`dynamicParams` nincs beállítva** (a Cache Components nem engedi); az ismeretlen címek kéréskor renderelődnek, `notFound()`-dal.
- A `lib/news-feed.ts` szerveroldali modul; klienskomponens ne importálja. A `lib/news.ts` kliensből is biztonságosan használható (csak típusok, fordítás, dátumformázás).
- A betűtípusokat a `next/font/google` build időben letölti és sajátként szolgálja ki.
- **Nincs Fortnite-kép vagy -hanganyag** az oldalon – minden dekoráció CSS/SVG. Ez szándékos: nem terjesztünk Epic-tartalmat.
- A nyilvános telepítő a GitHub Releases oldalról tölthető le (NSIS `.exe` és MSI, SHA-256 ellenőrző összegekkel); a Letöltés oldal közvetlen linkeket mutat. A forrásból fordítás lépései is elérhetők maradnak.

## Deploy

- **Vercel:** a `web/` mappát importáld a repóból (Root Directory: `web`), keretrendszer: Next.js. Vagy CLI-vel a `web/` mappából:
  `npx.cmd --yes vercel@latest login`, majd `npx.cmd --yes vercel@latest deploy --prod --yes`.
  Állítsd be a `STARLESS_API_URL` környezeti változót, ha a Rust API egy nyilvános címen fut (különben a web a helyi híreket használja). A `NEXT_PUBLIC_SITE_URL` opcionális, ha saját domain van.
- **Cloudflare Pages:** build command `npm run build`, output `.next` (Next.js adapterrel), vagy statikus export – ha kell, ehhez külön konfigurációt adunk hozzá.

import type { Dictionary } from "@/lib/i18n/types";

export const hu = {
  meta: {
    title: "Starless – Chapter 2 Season 3 (13.40) OG Fortnite projekt",
    description:
      "A Starless közösségi OG Fortnite projekt, amely a Chapter 2 Season 3 (13.40) élményét hozza vissza: saját launcher, API, CLI – Rust alapokon. Nem hivatalos, nem áll kapcsolatban az Epic Games-szel.",
    ogDescription:
      "Saját launcher, API és CLI Rustban, self-hosted 13.40 szerver, majd hosted Starless. Nem hivatalos közösségi projekt.",
    ogLocale: "hu_HU",
    keywords: [
      "Starless",
      "OG Fortnite",
      "Fortnite 13.40",
      "Chapter 2 Season 3",
      "C2S3",
      "OGFN",
      "Rust",
      "Tauri",
    ],
  },
  nav: {
    home: "Starless – vissza a főoldalra",
    path: "Útvonal",
    why: "Miért 13.40?",
    status: "Állapot",
    news: "Hírek",
    download: "Letöltés",
    faq: "GYIK",
    mainLabel: "Fő navigáció",
    mobileLabel: "Mobil navigáció",
    footerLabel: "Lábléc navigáció",
    openMenu: "Menü megnyitása",
    closeMenu: "Menü bezárása",
    languageLabel: "Nyelv",
    switchTo: "Switch to English",
    launcherBadge: "Launcher v0",
  },
  hero: {
    badge: "OG Fortnite projekt · Chapter 2 Season 3",
    titleLead: "Visszahozzuk a",
    titleAccent: "13.40-et",
    titleTail: ", ahogy megélted.",
    bodyBefore: "A",
    bodyBrand: "Starless",
    bodyMid:
      "egy közösségi OG Fortnite projekt, amely a Chapter 2 Season 3 vízözön szezonját építi újra – saját launcherrel, API-val és self-hosted szerverrel,",
    bodyAccent: "Rust alapokon",
    bodyAfter: ".",
    primaryCta: "Nézd az útvonalat",
    secondaryCta: "Miért a 13.40?",
    legal: "Nem hivatalos projekt – nem áll kapcsolatban az Epic Games-szel",
    launcherStatus: "Launcher v0 kész – forrásból elérhető",
    previewLabel: "A Starless launcher előnézete",
    previewTitle: "Starless Launcher · előnézet",
    targetLabel: "Célverzió",
    seasonName: "Chapter 2 Season 3",
    supported: "Támogatott",
    engineLabel: "Motor",
    platformLabel: "Platform",
    progressPhase: "A szakasz · Saját eszközök",
    progressCount: "3 / 5",
    checklist: [
      "Rust workspace, CLI és API alapok",
      "Kétnyelvű weboldal külön oldalakkal",
      "Starless Launcher v0 (Tauri 2)",
    ],
    nextStep: "Következő: API + CLI bővítése (A3)",
    launchButton: "Indítás",
    launchTag: "előnézet",
  },
  pillars: {
    eyebrow: "A → B → C",
    titleLead: "Egy út, három szakasz.",
    titleAccent: "Lépésről lépésre.",
    lead: "Nem próbálunk mindent egyszerre. Először megépítjük a saját eszközeinket, aztán összerakunk egy működő helyi 13.40 szervert, és csak ezután nyitunk hosted világot.",
    note: "A hosted szerver csak akkor indul, ha az A és a B szakasz már stabilan áll – nincs értelme a tetőt a falak előtt építeni.",
    items: [
      {
        step: "01",
        phase: "A szakasz",
        title: "Saját eszközök",
        description:
          "Starless launcher Tauri 2-vel és Rusttal, saját API, CLI és ez a weboldal. Látványos alap, amit lépésről lépésre építünk fel – akkor is, ha most kezded.",
        status: "Folyamatban",
        tone: "active",
        icon: "terminal",
        tags: ["Tauri 2", "Axum", "CLI"],
      },
      {
        step: "02",
        phase: "B szakasz",
        title: "Self-hosted 13.40",
        description:
          "Összerakjuk a helyi szervert nyílt forrású komponensekből – Erbium, Reboot vagy FortExternalServer, backend és redirect –, majd a Starless launcherből indítjuk.",
        status: "Következő",
        tone: "next",
        icon: "server",
        tags: ["Erbium", "Reboot", "13.40"],
      },
      {
        step: "03",
        phase: "C szakasz",
        title: "Hosted Starless",
        description:
          "A nagy álom: zárt alfa 10–50 játékosnak, majd nyilvános béta és launch. Közösségi 13.40 élmény saját backenddel és orchestrációval.",
        status: "Terv",
        tone: "planned",
        icon: "globe",
        tags: ["Zárt alfa", "Béta", "Launch"],
      },
    ],
  },
  why: {
    eyebrow: "Célpont",
    titleLead: "Miért éppen a",
    titleAccent: "13.40?",
    lead: "A Chapter 2 Season 3 utolsó frissítése nem véletlen választás: egyszerre ikonikus, technikailag jól körülhatárolható és viszonylag érintetlen.",
    targetLabel: "Célverzió",
    specs: {
      build: "Build",
      cl: "Content Log",
      engine: "Unreal Engine",
      platform: "Platform",
    },
    reasons: [
      {
        title: "A vízözön szezonja",
        text: "2020 nyara: elsüllyedt sziget, új vízi területek és az a különös, nyugodt hangulat, ami a Chapter 2 Season 3-at emlékezetessé tette.",
      },
      {
        title: "Az utolsó macOS build",
        text: "A 13.40 volt az utolsó Fortnite-verzió, amelyet az Epic Games macOS-re kiadott – így Windows mellett a Mac is szóba jöhet.",
      },
      {
        title: "Érett nyílt forrású ökoszisztéma",
        text: "Az Erbium (S3–S29), a Reboot (S3–S19) és a FortExternalServer season-13 ága kifejezetten ehhez a buildhez (CL 14113327, UE 4.25) illeszkedik.",
      },
      {
        title: "Kevésbé zsúfolt terep",
        text: "A nagy hosted OGFN projektek többsége a C2S2, C2S4, C2S7 vagy az első fejezet köré összpontosul. A 13.40 még szabad niche.",
      },
      {
        title: "Rust alapokon",
        text: "A launcher, az API, a CLI és a bot a miénk, Rustban. A meglévő szerver-komponenseket nem újraírjuk, hanem integráljuk – tisztességes licencfeltételekkel.",
      },
    ],
    note: "A komponensek támogatását, licencét és állapotát a B0 fázisban tételesen ellenőrizzük, mielőtt bármit beépítenénk.",
  },
  roadmap: {
    eyebrow: "Állapot",
    titleLead: "Hol tartunk most, és",
    titleAccent: "mi jön ezután?",
    lead: "Minden kész mérföldkövet itt pipálunk ki, nyilvánosan – a launcher v0-val már háromnál tartunk.",
    statusLabels: {
      done: "Kész",
      current: "Folyamatban",
      next: "Következő",
      planned: "Tervezett",
    },
    phases: [
      {
        phase: "A",
        title: "Saját eszközök",
        summary: "Web, launcher, API és CLI – minden, ami a Starless arca.",
        status: "Aktív",
        tone: "active",
        steps: [
          {
            status: "done",
            title: "A0 · Alapozás",
            detail: "Rust toolchain, workspace, CI",
          },
          {
            status: "done",
            title: "A1 · Weboldal",
            detail: "Kétnyelvű oldal külön Hírek, Letöltés és GYIK oldalakkal (Vercelen)",
          },
          {
            status: "done",
            title: "A2 · Launcher v0",
            detail: "Tauri 2 + Rust launcher, nyilvános telepítővel",
          },
          {
            status: "done",
            title: "A3 · API + CLI",
            detail: "Hír-CRUD, SQLite, launcher–API összekötés",
          },
          {
            status: "planned",
            title: "A4 · Közösségi alapok",
            detail: "Discord bot Rustban",
          },
        ],
      },
      {
        phase: "B",
        title: "Self-hosted 13.40",
        summary: "Működő helyi szerver, amelyet a launcherből indítunk.",
        status: "Következő",
        tone: "next",
        steps: [
          {
            status: "current",
            title: "B0 · Komponensek",
            detail: "Kutatás kész, 13.40-es tesztelés következik",
          },
          {
            status: "planned",
            title: "B1 · Lokális szerver",
            detail: "Gameserver + backend + redirect",
          },
          {
            status: "planned",
            title: "B2 · Launcher integráció",
            detail: "Egy kattintásos indítás",
          },
          {
            status: "planned",
            title: "B3 · Zárt teszt",
            detail: "3–10 tesztelő, visszajelzések",
          },
        ],
      },
      {
        phase: "C",
        title: "Hosted Starless",
        summary: "Zárt alfától a nyilvános launchig – közösségi élmény.",
        status: "Terv",
        tone: "planned",
        steps: [
          {
            status: "planned",
            title: "C1 · Zárt alfa",
            detail: "10–50 játékos, 1 mód, 1 régió",
          },
          {
            status: "planned",
            title: "C2 · Nyilvános béta",
            detail: "Skálázás, admin, moderáció",
          },
          {
            status: "planned",
            title: "C3 · Launch & live ops",
            detail: "Események, tornák, szezonok",
          },
        ],
      },
    ],
  },
  news: {
    eyebrow: "Napló",
    titleLead: "Hírek a",
    titleAccent: "műhelyből",
    lead: "Rövid bejegyzések arról, mi készült el, min dolgozunk éppen, és mi következik.",
    allLink: "Összes hír",
    readMore: "Elolvasom",
    back: "Összes hír",
    team: "Starless csapat",
    phase: "A szakasz",
    sourceLabel: "Hírek forrása",
    sourceApi: "Starless API",
    sourceLocal: "Helyi tartalom",
    updatedLabel: "Frissítve",
    moreTitle: "További hírek",
  },
  faq: {
    eyebrow: "GYIK",
    titleLead: "Kérdések,",
    titleAccent: "amiket érdemes tudni",
    lead: "A leggyakoribb kérdések a projektről, a 13.40-ről és arról, mi készül.",
    allLink: "Összes kérdés",
    items: [
      {
        question: "Hivatalos ez a projekt?",
        answer:
          "Nem. A Starless közösségi, rajongói projekt, amely nem áll kapcsolatban az Epic Games-szel, és nem is támogatja vagy engedélyezi az Epic Games. A Fortnite és a kapcsolódó márkajelzések az Epic Games tulajdonát képezik.",
      },
      {
        question: "Mi az a 13.40?",
        answer:
          "A Fortnite Chapter 2 Season 3 utolsó frissítése: build 13.40, CL 14113327, Unreal Engine 4.25. Ez a 2020-as nyár vízözön szezonjának csúcspontja – egyben az utolsó macOS-re megjelent Fortnite-verzió.",
      },
      {
        question: "Honnan tudom letölteni a Starlesst?",
        answer:
          "A Starless Launcher v0.1.0 letölthető a Letöltés oldalról (NSIS .exe és MSI), illetve a GitHub Releases oldalról. Ha inkább forrásból fordítanál, a lépések szintén a Letöltés oldalon vannak.",
      },
      {
        question: "Kell hozzá eredeti Fortnite telepítés?",
        answer:
          "A launcher csak a felhasználó saját, jogszerűen birtokolt 13.40-es telepítését kezeli és indítja. A Starless nem terjeszt és nem értékesít Fortnite játékfájlokat.",
      },
      {
        question: "Mennyibe kerül?",
        answer:
          "A Starless ingyenes közösségi projekt. Nem árulunk Epic-tartalmat – se VBucksot, se battle passt, se „full lockert” –, és a jövőben sem tervezünk ilyet.",
      },
      {
        question: "Mikor indul a hosted szerver?",
        answer:
          "A hosted (C) szakasz csak az A és B szakasz után indul: előbb egy zárt alfa 10–50 játékosnak, majd nyilvános béta. Nem ígérünk dátumot, amíg nem áll stabilan.",
      },
      {
        question: "Milyen technológiát használtok?",
        answer:
          "Rust-first: Tauri 2 launcher, Axum + Tokio backend, clap CLI, később Rust Discord bot. A weboldal Next.js + TypeScript + Tailwind. Ahol a Rust nem praktikus – például a meglévő gameserver/redirect komponenseknél –, ott TypeScript vagy a C++ ökoszisztéma marad.",
      },
      {
        question: "Hogyan segíthetek?",
        answer:
          "Fejlesztéssel, teszteléssel, dokumentációval vagy közösségépítéssel. A GitHub repó már nyilvános – a Discord hamarosan nyílik. Addig kövessd a Híreket, és nézd meg, hol tartunk.",
      },
    ],
  },
  cta: {
    badge: "A3 kész · B0 következik",
    titleLead: "Kész a launcher és az API –",
    titleAccent: "jöhet a 13.40 szerver.",
    titleTail: "",
    text: "A Starless Launcher v0.1.0 letölthető, a hírek pedig már az API-ból is érkeznek. A következő lépés a self-hosted 13.40 szerver komponenseinek kiválasztása és kipróbálása. Nézd meg a letöltést, és kövess minket a hírekben.",
    primary: "Launcher letöltése",
    secondary: "Állapot megtekintése",
  },
  footer: {
    description:
      "Közösségi OG Fortnite projekt a Chapter 2 Season 3 (13.40) élményének visszahozásáért – Rust alapokon, lépésről lépésre.",
    legalLabel: "Jogi megjegyzés:",
    legalText:
      "A Starless nem hivatalos, rajongói projekt, amely nem áll kapcsolatban az Epic Games-szel, és nem is támogatja vagy engedélyezi az Epic Games. A „Fortnite” és a kapcsolódó márkajelzések az Epic Games tulajdonát képezik. A Starless nem terjeszt és nem értékesít Fortnite játékfájlokat; a launcher csak a felhasználó saját, jogszerűen birtokolt telepítését kezeli. A felhasznált nyílt forrású komponensek licencét tiszteletben tartjuk és feltüntetjük.",
    copyright: "Starless közösségi projekt. Nem minden jog fenntartva – a kód nyílt forrású.",
    github: "GitHub",
    built: "Weboldal · Next.js + Tailwind",
  },
  newsPage: {
    eyebrow: "Napló",
    title: "Hírek a műhelyből",
    lead: "Minden bejegyzés arról, mi készült el, min dolgozunk és mi következik – a legújabb elöl.",
  },
  faqPage: {
    eyebrow: "GYIK",
    title: "Kérdések és válaszok",
    lead: "Minden, amit a Starlessről, a 13.40-ről és a launcherről tudni érdemes.",
  },
  downloadPage: {
    eyebrow: "Letöltés",
    title: "Starless Launcher v0",
    lead: "A launcher első nyilvános változata letölthető. A telepítő Windows 10/11 64 biten fut, és a saját, jogszerűen birtokolt 13.40-es telepítésedet kezeli.",
    sourceTitle: "Forrásból fordítva",
    sourceBadge: "Elérhető",
    sourceDescription:
      "A launcher teljes forráskódja a repóban van. Ha van Rust és Node.js a gépeden, néhány paranccsal elindíthatod, vagy telepítőt készíthetsz belőle.",
    requirementsTitle: "Amire szükséged lesz",
    requirements: [
      "Windows 10 vagy 11 (64 bit)",
      "Rust stabil eszközkészlet (MSVC) és Visual Studio Build Tools (C++ terhelés)",
      "Node.js 20 vagy újabb (npm-mel)",
      "Microsoft Edge WebView2 Runtime (Windows 11-en alapból ott van)",
    ],
    stepsTitle: "Lépések",
    steps: [
      {
        text: "Klónozd vagy töltsd le a Starless repót, majd nyiss egy terminált a starless mappában, és lépj be a launcherhez:",
        code: "cd apps\\launcher\nnpm install",
      },
      {
        text: "Fejlesztői módban indítsd el a launchert:",
        code: "npm run tauri dev",
      },
      {
        text: "Ha kész telepítőt (NSIS .exe és MSI) szeretnél, futtasd:",
        code: "npm run tauri build",
      },
    ],
    bundleNote:
      "A kész telepítők az apps\\launcher\\src-tauri\\target\\release\\bundle mappában jelennek meg (nsis és msi alkönyvtár).",
    sourceNote:
      "A launcher nem tölt le és nem módosít játékfájlokat: a saját, jogszerűen birtokolt 13.40-es telepítésedet használja.",
    installerTitle: "Hivatalos telepítő",
    installerBadge: "Elérhető",
    installerVersion: "v0.1.0 · Windows 10/11 (64 bit) · NSIS és MSI",
    installerDescription:
      "Töltsd le az ajánlott NSIS telepítőt, vagy válaszd az MSI csomagot. A kiadás a Hírek ablakot is tartalmazza, az ellenőrző összegek pedig a GitHubon elérhetők.",
    installerDownload: "Telepítő letöltése (.exe)",
    installerMsi: "MSI letöltése",
    installerChecksums: "SHA-256 ellenőrző összegek",
    installerReleaseNotes: "Kiadási jegyzetek a GitHubon",
    installerNote:
      "A telepítő még nincs digitálisan aláírva, ezért a SmartScreen figyelmeztethet: „További információ” → „Futtatás mindenképp”. A forrásból fordítás továbbra is működik.",
    featuresTitle: "Mit tud a launcher v0?",
    features: [
      "Megkeresi a FortniteClient-Win64-Shipping.exe fájlt a kiválasztott mappában – vagy közvetlenül az exe útvonalát is megadhatod.",
      "A mappanévből felismeri a buildet (például Fortnite-13.40), és jelzi, ha a célverziót látja.",
      "Profilokat ment JSON-ban, átnevezheted őket, és extra indítási argumentumokat adhatsz meg.",
      "Indítja és leállítja a játékot, minden lépést naplóban mutat.",
      "A 13.40-től eltérő buildet is elindít, de sárga figyelmeztetéssel – a támogatott cél a 13.40.",
      "Tauri 2 + Rust: a logika a starless-core crate-ben van, így a CLI is ugyanazt használhatja.",
      "Hírek ablak: a Starless API-ból tölti a híreket és a célverzió metaadatait, API nélkül beépített tartalommal.",
    ],
    limitsTitle: "Mit nem tesz?",
    limits: [
      "Nem tölt le és nem módosít Fortnite játékfájlokat.",
      "Nem tartalmaz és nem terjeszt Epic-tartalmat.",
      "Még nem csatlakozik szerverhez – a self-hosted integráció a B szakasz feladata.",
    ],
    helpTitle: "Kérdésed van?",
    helpText: "A válaszok többsége a GYIK-ben és a hírekben már megtalálható.",
    helpFaq: "GYIK megnyitása",
    helpNews: "Hírek olvasása",
  },
  notFound: {
    eyebrow: "404",
    title: "Eltévedtél a csillagok között.",
    lead: "A keresett oldal nem létezik, vagy elköltözött. Nézz körül a főoldalon, vagy olvasd el a legfrissebb híreket.",
    home: "Vissza a főoldalra",
    news: "Hírek",
  },
} satisfies Dictionary;

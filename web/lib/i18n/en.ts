import type { Dictionary } from "@/lib/i18n/types";

export const en = {
  meta: {
    title: "Starless – Chapter 2 Season 3 (13.40) OG Fortnite project",
    description:
      "Starless is a community OG Fortnite project bringing back the Chapter 2 Season 3 (13.40) experience with its own launcher, API and CLI – built on Rust. Unofficial, not affiliated with Epic Games.",
    ogDescription:
      "Our own launcher, API and CLI in Rust, a self-hosted 13.40 server, then hosted Starless. An unofficial community project.",
    ogLocale: "en_US",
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
    home: "Starless – back to home",
    path: "The path",
    why: "Why 13.40?",
    status: "Status",
    news: "News",
    download: "Download",
    faq: "FAQ",
    mainLabel: "Main navigation",
    mobileLabel: "Mobile navigation",
    footerLabel: "Footer navigation",
    openMenu: "Open menu",
    closeMenu: "Close menu",
    languageLabel: "Language",
    switchTo: "Váltás magyarra",
    launcherBadge: "Launcher v0",
  },
  hero: {
    badge: "OG Fortnite project · Chapter 2 Season 3",
    titleLead: "Bringing back",
    titleAccent: "13.40",
    titleTail: ", the way you remember it.",
    bodyBefore: "",
    bodyBrand: "Starless",
    bodyMid:
      "is a community OG Fortnite project rebuilding the Chapter 2 Season 3 flood season – with its own launcher, API and self-hosted server,",
    bodyAccent: "built on Rust",
    bodyAfter: ".",
    primaryCta: "See the path",
    secondaryCta: "Why 13.40?",
    legal: "Unofficial project – not affiliated with Epic Games",
    launcherStatus: "Launcher v0 is ready – available from source",
    previewLabel: "Preview of the Starless launcher",
    previewTitle: "Starless Launcher · preview",
    targetLabel: "Target build",
    seasonName: "Chapter 2 Season 3",
    supported: "Supported",
    engineLabel: "Engine",
    platformLabel: "Platform",
    progressPhase: "Phase A · Our own tools",
    progressCount: "3 / 5",
    checklist: [
      "Rust workspace, CLI and API foundations",
      "Bilingual website with dedicated pages",
      "Starless Launcher v0 (Tauri 2)",
    ],
    nextStep: "Next: expanding the API + CLI (A3)",
    launchButton: "Launch",
    launchTag: "preview",
  },
  pillars: {
    eyebrow: "A → B → C",
    titleLead: "One path, three phases.",
    titleAccent: "Step by step.",
    lead: "We are not trying to do everything at once. First we build our own tools, then we put together a working local 13.40 server, and only after that do we open the hosted world.",
    note: "The hosted server only starts once phases A and B are stable – there is no point building the roof before the walls.",
    items: [
      {
        step: "01",
        phase: "Phase A",
        title: "Our own tools",
        description:
          "A Starless launcher built with Tauri 2 and Rust, our own API, CLI and this website. A solid foundation we build step by step – even if you are just starting out.",
        status: "In progress",
        tone: "active",
        icon: "terminal",
        tags: ["Tauri 2", "Axum", "CLI"],
      },
      {
        step: "02",
        phase: "Phase B",
        title: "Self-hosted 13.40",
        description:
          "We put together the local server from open-source components – Erbium, Reboot or FortExternalServer, backend and redirect – and launch it from the Starless launcher.",
        status: "Next",
        tone: "next",
        icon: "server",
        tags: ["Erbium", "Reboot", "13.40"],
      },
      {
        step: "03",
        phase: "Phase C",
        title: "Hosted Starless",
        description:
          "The big dream: a closed alpha for 10–50 players, then a public beta and launch. A community 13.40 experience with our own backend and orchestration.",
        status: "Planned",
        tone: "planned",
        icon: "globe",
        tags: ["Closed alpha", "Beta", "Launch"],
      },
    ],
  },
  why: {
    eyebrow: "Target",
    titleLead: "Why",
    titleAccent: "13.40?",
    lead: "The final update of Chapter 2 Season 3 is no accident: it is iconic, technically well-defined and still relatively untouched.",
    targetLabel: "Target build",
    specs: {
      build: "Build",
      cl: "Content Log",
      engine: "Unreal Engine",
      platform: "Platform",
    },
    reasons: [
      {
        title: "The flood season",
        text: "Summer 2020: a sunken island, new water areas and that strange, calm atmosphere that made Chapter 2 Season 3 memorable.",
      },
      {
        title: "The last macOS build",
        text: "13.40 was the last Fortnite version Epic Games released for macOS – so besides Windows, the Mac is on the table too.",
      },
      {
        title: "A mature open-source ecosystem",
        text: "Erbium (S3–S29), Reboot (S3–S19) and the season-13 branch of FortExternalServer line up specifically with this build (CL 14113327, UE 4.25).",
      },
      {
        title: "Less crowded ground",
        text: "Most large hosted OGFN projects focus on C2S2, C2S4, C2S7 or Chapter 1. 13.40 is still an open niche.",
      },
      {
        title: "Built on Rust",
        text: "The launcher, the API, the CLI and the bot are ours, written in Rust. We do not rewrite existing server components; we integrate them – with fair licence terms.",
      },
    ],
    note: "We check the support, licence and status of each component item by item in phase B0 before integrating anything.",
  },
  roadmap: {
    eyebrow: "Status",
    titleLead: "Where we are now, and",
    titleAccent: "what comes next?",
    lead: "We tick off every finished milestone here, in public – with launcher v0 we are already at three.",
    statusLabels: {
      done: "Done",
      current: "In progress",
      next: "Next",
      planned: "Planned",
    },
    phases: [
      {
        phase: "A",
        title: "Our own tools",
        summary: "Web, launcher, API and CLI – everything that is the face of Starless.",
        status: "Active",
        tone: "active",
        steps: [
          {
            status: "done",
            title: "A0 · Foundation",
            detail: "Rust toolchain, workspace, CI",
          },
          {
            status: "done",
            title: "A1 · Website",
            detail: "Bilingual site with dedicated News, Download and FAQ pages (on Vercel)",
          },
          {
            status: "done",
            title: "A2 · Launcher v0",
            detail: "Tauri 2 + Rust launcher with a public installer",
          },
          {
            status: "done",
            title: "A3 · API + CLI",
            detail: "News CRUD, SQLite, launcher–API integration",
          },
          {
            status: "planned",
            title: "A4 · Community foundations",
            detail: "Discord bot in Rust",
          },
        ],
      },
      {
        phase: "B",
        title: "Self-hosted 13.40",
        summary: "A working local server that we start from the launcher.",
        status: "Next",
        tone: "next",
        steps: [
          {
            status: "current",
            title: "B0 · Components",
            detail: "Research done, 13.40 testing next",
          },
          {
            status: "planned",
            title: "B1 · Local server",
            detail: "Gameserver + backend + redirect",
          },
          {
            status: "planned",
            title: "B2 · Launcher integration",
            detail: "One-click launch",
          },
          {
            status: "planned",
            title: "B3 · Closed test",
            detail: "3–10 testers, feedback",
          },
        ],
      },
      {
        phase: "C",
        title: "Hosted Starless",
        summary: "From closed alpha to public launch – a community experience.",
        status: "Planned",
        tone: "planned",
        steps: [
          {
            status: "planned",
            title: "C1 · Closed alpha",
            detail: "10–50 players, 1 mode, 1 region",
          },
          {
            status: "planned",
            title: "C2 · Public beta",
            detail: "Scaling, admin, moderation",
          },
          {
            status: "planned",
            title: "C3 · Launch & live ops",
            detail: "Events, tournaments, seasons",
          },
        ],
      },
    ],
  },
  news: {
    eyebrow: "Journal",
    titleLead: "News from the",
    titleAccent: "workshop",
    lead: "Short notes on what we finished, what we are working on, and what comes next.",
    allLink: "All news",
    readMore: "Read more",
    back: "All news",
    team: "Starless team",
    phase: "Phase A",
    sourceLabel: "News source",
    sourceApi: "Starless API",
    sourceLocal: "Local content",
    updatedLabel: "Updated",
    moreTitle: "More news",
  },
  faq: {
    eyebrow: "FAQ",
    titleLead: "Questions,",
    titleAccent: "answered.",
    lead: "The most common questions about the project, about 13.40 and about what we are building.",
    allLink: "All questions",
    items: [
      {
        question: "Is this project official?",
        answer:
          "No. Starless is a community fan project, not affiliated with, endorsed by or sponsored by Epic Games. Fortnite and related trademarks are the property of Epic Games.",
      },
      {
        question: "What is 13.40?",
        answer:
          "The final update of Fortnite Chapter 2 Season 3: build 13.40, CL 14113327, Unreal Engine 4.25. It is the high point of the summer 2020 flood season – and the last Fortnite version released for macOS.",
      },
      {
        question: "How can I download Starless?",
        answer:
          "Starless Launcher v0.1.0 can be downloaded from the Download page (NSIS .exe and MSI) or from GitHub Releases. If you prefer building from source, the steps are also on the Download page.",
      },
      {
        question: "Do I need an original Fortnite installation?",
        answer:
          "The launcher only works with and starts the copy of 13.40 you already own and lawfully hold. Starless does not distribute or sell Fortnite game files.",
      },
      {
        question: "How much does it cost?",
        answer:
          "Starless is a free community project. We do not sell Epic content – no V-Bucks, no Battle Pass, no “full locker” – and we never plan to.",
      },
      {
        question: "When does the hosted server launch?",
        answer:
          "The hosted (C) phase only starts after phases A and B: first a closed alpha for 10–50 players, then a public beta. We do not promise dates until it is stable.",
      },
      {
        question: "What technology do you use?",
        answer:
          "Rust-first: a Tauri 2 launcher, an Axum + Tokio backend, a clap CLI and later a Rust Discord bot. The website is Next.js + TypeScript + Tailwind. Where Rust is not practical – for example with existing gameserver/redirect components – TypeScript or the C++ ecosystem stays.",
      },
      {
        question: "How can I help?",
        answer:
          "With development, testing, documentation or community building. The GitHub repository is public – Discord will open soon. Until then follow the News to see where we are.",
      },
    ],
  },
  cta: {
    badge: "A3 done · B0 next",
    titleLead: "The launcher and API are ready –",
    titleAccent: "next up: the 13.40 server.",
    titleTail: "",
    text: "Starless Launcher v0.1.0 is available, and news already comes from the API. Next we choose and test the components of the self-hosted 13.40 server. Check the download page and follow the news.",
    primary: "Download launcher",
    secondary: "View status",
  },
  footer: {
    description:
      "A community OG Fortnite project bringing back the Chapter 2 Season 3 (13.40) experience – built on Rust, step by step.",
    legalLabel: "Legal notice:",
    legalText:
      "Starless is an unofficial fan project, not affiliated with, endorsed by or sponsored by Epic Games. “Fortnite” and related trademarks are the property of Epic Games. Starless does not distribute or sell Fortnite game files; the launcher only works with the user's own, lawfully owned installation. We respect and credit the licence of every open-source component we use.",
    copyright: "Starless community project. Not all rights reserved – the code is open source.",
    github: "GitHub",
    built: "Website · Next.js + Tailwind",
  },
  newsPage: {
    eyebrow: "Journal",
    title: "News from the workshop",
    lead: "Every post about what we finished, what we are working on and what comes next – newest first.",
  },
  faqPage: {
    eyebrow: "FAQ",
    title: "Questions and answers",
    lead: "Everything worth knowing about Starless, 13.40 and the launcher.",
  },
  downloadPage: {
    eyebrow: "Download",
    title: "Starless Launcher v0",
    lead: "The first public build of the launcher is available. The installer runs on Windows 10/11 64-bit and works with the copy of 13.40 you already own.",
    sourceTitle: "Build from source",
    sourceBadge: "Available",
    sourceDescription:
      "The full launcher source lives in the repository. With Rust and Node.js installed, a few commands will start it or produce an installer.",
    requirementsTitle: "What you need",
    requirements: [
      "Windows 10 or 11 (64-bit)",
      "Rust stable toolchain (MSVC) and Visual Studio Build Tools (C++ workload)",
      "Node.js 20 or newer (with npm)",
      "Microsoft Edge WebView2 Runtime (preinstalled on Windows 11)",
    ],
    stepsTitle: "Steps",
    steps: [
      {
        text: "Clone or download the Starless repository, open a terminal in the starless folder and step into the launcher:",
        code: "cd apps\\launcher\nnpm install",
      },
      {
        text: "Start the launcher in development mode:",
        code: "npm run tauri dev",
      },
      {
        text: "To produce installers (NSIS .exe and MSI), run:",
        code: "npm run tauri build",
      },
    ],
    bundleNote:
      "The installers appear in apps\\launcher\\src-tauri\\target\\release\\bundle (the nsis and msi subfolders).",
    sourceNote:
      "The launcher never downloads or modifies game files: it works with the 13.40 installation you already own.",
    installerTitle: "Official installer",
    installerBadge: "Available",
    installerVersion: "v0.1.0 · Windows 10/11 (64-bit) · NSIS and MSI",
    installerDescription:
      "Download the recommended NSIS installer or choose the MSI package. This release also includes the News window, and the checksums are available on GitHub.",
    installerDownload: "Download installer (.exe)",
    installerMsi: "Download MSI",
    installerChecksums: "SHA-256 checksums",
    installerReleaseNotes: "Release notes on GitHub",
    installerNote:
      "The installer is not digitally signed yet, so SmartScreen may warn you: “More info” → “Run anyway”. Building from source still works.",
    featuresTitle: "What can Launcher v0 do?",
    features: [
      "Finds FortniteClient-Win64-Shipping.exe in the folder you pick – or you can point straight at the exe path.",
      "Guesses the build from the folder name (for example Fortnite-13.40) and tells you if it is the target version.",
      "Saves profiles as JSON, lets you rename them and add extra launch arguments.",
      "Starts and stops the game and shows every step in a log panel.",
      "Other builds than 13.40 can still be launched, with an amber warning – 13.40 is the supported target.",
      "Tauri 2 + Rust: the logic lives in the starless-core crate so the CLI can reuse it.",
      "News window: loads news and target-build metadata from the Starless API, with bundled content when the API is unavailable.",
    ],
    limitsTitle: "What it does not do",
    limits: [
      "It does not download or modify Fortnite game files.",
      "It does not include or distribute Epic content.",
      "It does not connect to a server yet – self-hosted integration is part of phase B.",
    ],
    helpTitle: "Got a question?",
    helpText: "Most answers are already in the FAQ and in the news.",
    helpFaq: "Open the FAQ",
    helpNews: "Read the news",
  },
  notFound: {
    eyebrow: "404",
    title: "Lost among the stars.",
    lead: "The page you are looking for does not exist or has moved. Look around on the home page or read the latest news.",
    home: "Back to home",
    news: "News",
  },
} satisfies Dictionary;

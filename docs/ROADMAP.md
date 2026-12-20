# Starless – Roadmap (A → B → C)

> Ez a naprakész roadmap. A **C** szakasz részletes infrastruktúra- és üzemeltetési terve: [`../../OGFN-Hosted-Projekt-Terv.md`](../../OGFN-Hosted-Projekt-Terv.md).
> Az időtartamok iránymutatók, heti ~6–10 óra mellett; kezdőként akár 2–3× hosszabbak is lehetnek.
> **Jelölések:** A/B/C = a három nagy szakasz; A0–A4, B0–B4, C1–C3 = az egyes szakaszok mérföldkövei. Egy mérföldkő akkor van kipipálva, ha a kód elkészült és teszteltük; a nyilvános közzététel (deploy, installer kiadás, GitHub push) külön feladat marad.

## Áttekintés

| Szakasz | Fókusz | Miért? | Reális idő (kezdő, heti 6–10 óra) |
|---|---|---|---|
| **A** | Saját eszközök: web, launcher, API, CLI, bot | Látványos, legális, tanulós | 2–4 hónap |
| **B** | Self-hosted 13.40: gameserver + backend + redirect, launcherből indítva | Működő, helyi többjátékos élmény | 1–3 hónap |
| **C** | Hosted Starless: zárt alfa → nyilvános béta → launch | A nagy álom | 6–24 hónap |

---

## A szakasz – Saját eszközök

### A0 – Alapozás (1–2 hét)

- [x] Rust toolchain (rustup 1.29.3, Rust 1.100.1, MSVC Build Tools), Git 2.56, VS Code (+ rust-analyzer, Even Better TOML, CodeLLDB), Node.js 26
- [x] `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt` sikeres a workspace-en
- [x] CI workflow és VS Code ajánlások a repóban
- [x] GitHub repo és első push: https://github.com/bazsi0205/starless (publikus, CI zöld; GitHub Projects később)
- [ ] Rust alapok: Rustlings első fejezetei
- [ ] Projektdefiníció és döntési napló átnézése

**Kész, ha:** `cargo run -p starless-cli -- target` lefut, és minden eszköz telepítve van.

### A1 – Weboldal v0 (2–3 hét)

- [x] Landing: hero, A → B → C szakaszok, „Miért 13.40?”, állapot/roadmap, hírek, GYIK, launcher-előnézet, disclaimer – `web/`
- [x] Weboldal v2: külön oldalak (Hírek, Letöltés, GYIK), magyar (`/hu`) és angol (`/en`) nyelv, saját témázott 404, átirányítások
- [x] Hírek a `web/content/news.json` fájlból, amit a Rust API (`/api/v1/news`) szolgál ki; ha az API nem érhető el, a web a helyi másolatra esik vissza
- [x] Reszponzív, sötét hangulatú design (mélykék + cián), `next build` és `eslint` zöld
- [x] Deploy Vercelre – élesben: https://web-balazs-projects1.vercel.app (`/hu`, `/en`, „Helyi tartalom” jelvény, amíg nincs hosztolt API)

**Kész, ha:** a weboldal éles linken elérhető, és meg tudod mutatni. ✅ (teljesült)

### A2 – Launcher v0 (Tauri 2 + React/TS) (3–5 hét)

- [x] `apps/launcher` Tauri 2 projekt, „Starless” ablak, design
- [x] Rust parancsok: build mappa szkennelése, 13.40 felismerése (`starless-core`), beállítások mentése
- [x] Build lista, profilok, indítás gomb (exe futtatása), napló
- [x] Első release build (NSIS/MSI) – helyben elkészült (`Starless_0.1.0_x64-setup.exe`, `Starless_0.1.0_x64_en-US.msi`)
- [x] Nyilvános kiadás: GitHub Release [`v0.1.0`](https://github.com/bazsi0205/starless/releases/tag/v0.1.0) (NSIS, MSI, `SHA256SUMS.txt`) + közvetlen letöltési linkek a weboldalon (a telepítő aláírás nélküli, SmartScreen-figyelmeztetéssel)

**Kész, ha:** a launcher elindít egy 13.40-es Fortnite exe-t a megadott mappából. ✅ (teljesült)

### A3 – Saját Rust API + CLI (3–4 hét) (kész)

- [x] `starless-api`: `/health`, `/api/v1/meta`, `/api/v1/builds`, `/api/v1/news`, `/api/v1/news/{slug}` (v0 kész)
- [x] SQLite + SQLx bekötése, migrációk (`crates/starless-api/migrations/`), hírek és buildek adatbázisból – a beépített JSON és a célverzió első induláskor szinkronizálódik a `starless.db`-be
- [x] Hírek szerkesztése az adatbázisból admin/CRUD végpontokkal: `POST/PUT/DELETE /api/v1/news`, `Authorization: Bearer` token (`STARLESS_ADMIN_TOKEN`), validáció (`NewsItem::normalize/validate`), 401/409/422 hibák; a JSON csak üres DB-nél seedel, `STARLESS_RESEED=1` visszaállítja a beépített híreket
- [ ] Buildek szerkesztése admin végpontokról (egyelőre olvashatók az API-ból, a célverzió szinkronizálódik)
- [x] `starless-cli`: `target`, `scan`, `doctor` (v0 kész)
- [x] `starless-cli` bővítése: `starless news [--lang hu|en] [--limit N]`
- [x] Launcher és weboldal összekötése az API-val – a weboldal a `/api/v1/news`-t, a launcher a `/api/v1/news` és `/api/v1/meta` végpontokat kéri (fallback: helyi JSON, illetve beépített katalógus); a launcher „Hírek” ablaka forrásjelvényt mutat (`Starless API` / `Helyi tartalom`)
- [x] Alap tesztek (`cargo test` – 27 teszt: core 18, API 9), CI (GitHub Actions: Rust fmt/clippy/test/build + web lint/build)

**Kész, ha:** a launcher az API-ból tölti a híreket és a build metaadatokat, és a CI zöld. ✅ (teljesült)

### A4 – Közösségi alapok (opcionális, 2–3 hét)

- [ ] Discord szerver struktúra, szabályok, disclaimer
- [ ] Rust Discord bot (serenity/poise): `/build`, `/status`, `/news`
- [x] API-oldali hírkezelés (CRUD + admin token) – A3-ban elkészült
- [ ] Webes admin felület a hírkezeléshez (opcionális, a jelenlegi CRUD végpontokra épülve)

---

## B szakasz – Self-hosted 13.40

### B0 – Komponensek kiválasztása (1 hét) (kész)

- [x] Jelöltek kutatása és összehasonlító táblázat: [`B0-KOMPONENSEK.md`](B0-KOMPONENSEK.md) (licencek, támogatottság, stabilitás, szerepkörök)
- [x] Elsődleges és tartalék választás dokumentálása (ADR-009, ADR-011): elsődleges **Erbium + Reload Backend + Tellurium**, tartalék a **FortExternalServer `season-13`**
- [x] Erbium (`f59521d`) és Tellurium (`8750678`) forrásból lefordítva VS 2022 Build Tools `v143`-mal (Release x64: `Erbium.dll`, `ErbiumClient.dll`, `Tellurium.dll`)
- [x] Reload Backend (`a0a35e7`) + hordozható Node.js 22.24.0 LTS + MongoDB 6.0.28 helyi készlet összeállítva, konfigurálva; backend-oldali teszt zöld (lásd [`B1-LOKALIS-SZERVER.md`](B1-LOKALIS-SZERVER.md))
- [x] FortExternalServer `season-13` forrásból lefordítva VS 2022 Build Tools `v143` override-dal (`FortExternalServer.exe`, 331 KB) – tartalék útvonal
- [ ] Erbium + Reload Backend + Tellurium kipróbálása élő 13.40-es builddel (DLL-betöltés, bejelentkezés, solo meccs)
- [ ] FortExternalServer `season-13` kipróbálása saját, jogszerűen birtokolt 13.40-es telepítéssel (csak tartalékként, ha az elsődleges út nem válik be)
- [ ] Project Reboot 3.0 (S3–S15) kipróbálása 13.40-nel (másodlagos tartalék)
- [x] Backend és redirect jelöltek értékelése: Reload Backend + Tellurium kiválasztva (ADR-011); a licenc nélküli Nexa és Paradise kizárva

**Kész, ha:** van egy rövid összehasonlító táblázat és egy elsődleges választás. ✅ (az összehasonlítás és a választás megvan; a gyakorlati 13.40-es tesztek a B1 első lépései)

### B1 – Lokális szerver összerakása (1–3 hét)

- [x] Helyi szerver-készlet (`starless-b1\`): Erbium + Reload Backend + Tellurium + MongoDB build, konfiguráció, `tools\b1\b1.cmd` vezérlés (setup/build/start/stop/restart/status/create-account)
- [x] DLL-injektálás Rustból (`starless-core` `inject` modul + `starless inject` CLI; `LoadLibraryW` + `CreateRemoteThread`, Tellurium → Erbium sorrend, ADR-013) – teszt-folyamattal igazolva 13.40 build nélkül
- [x] Backend-oldali teszt 13.40 build nélkül: health, fióklétrehozás, OAuth password grant + verify, DB-dokumentumok; részletek: [`B1-LOKALIS-SZERVER.md`](B1-LOKALIS-SZERVER.md)
- [ ] 13.40 build + a `dist\` DLL-jeinek betöltése (Erbium, Tellurium, opcionálisan ErbiumClient) + backend egy gépen – az injektor kész (`starless inject`), a valódi játékba töltés hátra van
- [ ] Solo meccs végigjátszása 13.40-en (Erbium UDP 7777, bejelentkezés a saját backenddel)
- [x] Lépések dokumentálása magyarul: [`B1-LOKALIS-SZERVER.md`](B1-LOKALIS-SZERVER.md)
- [ ] Angol nyelvű összefoglaló a magyar útmutató alapján (a B2 launcher-dokumentációval)

### B2 – Integráció a Starless launcherbe (2–4 hét) ← *most itt tartunk*

- [x] „Starless Local” profil: build mappa, backend, redirect, indítás egy gombbal – a launcher „Starless Local” kártyája (kapcsoló, készletmappa, állapot, backend indítás/leállítás), az `Indítás` gomb a készlet backendjét is elindítja és a DLL-eket betölti (a redirectet a készlet Tellurium.dll-je adja) – [ADR-014](DECISIONS.md)
- [x] DLL-betöltés alapja Rustból: `starless-core::inject` (folyamatkeresés, `LoadLibraryW` + `CreateRemoteThread`, hibakezelés) + `starless inject` CLI (ADR-013)
- [x] DLL-betöltés a launcherből a core injektorára építve (Erbium, Tellurium, opcionálisan ErbiumClient) – `launch_profile_with_kit`, Tellurium → Erbium sorrend, 2 mp várakozás, hibánál a játék futva marad és a hiba a naplóba kerül
- [x] Folyamatok kezelése Rustból (indítás, leállítás, naplók, hibakezelés) – `starless-core::local` (`CreateProcessW` + `CREATE_NO_WINDOW`, `run\*.pid`, `logs\*`, `taskkill /T /F`), a `tools\b1` scriptekkel közös PID-fájlokkal
- [x] Konfiggenerálás (`tools\b1\b1.cmd setup`), portütközések kezelése, egészségellenőrzés – a launcher ellenőrzi a készletet és a portokat (80/3551/27017), a `/unknown` végponton méri a backend egészségét; a készlet konfigurációját a `b1.cmd setup` írja
- [ ] Élő 13.40-es teszt a launcherből: „Starless Local” indítás + DLL-injektálás + bejelentkezés + solo meccs a felhasználó saját 13.40-es buildjével (a CLI-s és backend-oldali tesztek készen vannak)

### B3 – Zárt teszt (1–2 hét)

- [ ] 3–10 tesztelő LAN/VPN-en vagy VPS-en
- [ ] Hibajegyek, visszajelzések, stabilitási javítások

**Kész, ha:** legalább 3 külső tesztelő játszott a launcherből indított 13.40-es meccsen.

### B4 – Saját réteg (opcionális, 2–4 hét)

- [ ] Saját Rust API adapter (statisztikák, hírek, profilok)
- [ ] Custom szabályok, beállítások, mini admin

---

## C szakasz – Hosted Starless

Részletes terv: [`../../OGFN-Hosted-Projekt-Terv.md`](../../OGFN-Hosted-Projekt-Terv.md)

- **C1 – Zárt alfa:** 10–50 játékos, 13.40, 1 mód, 1 régió; saját Rust backend, Tauri launcher, félig automatizált orchestráció.
- **C2 – Nyilvános béta:** 100–500+ játékos; Rust session orchestrator, több párhuzamos meccs, weboldal, admin, moderáció.
- **C3 – Launch és live ops:** kampány, szezonváltás, események, közösségi tornák, több régió igény szerint.

---

## Rust tanulási sáv (párhuzamosan)

| Időszak | Tanulnivaló |
|---|---|
| 1–4. hét | Rust alapok: ownership, borrowing, structok, enumok, `Option`/`Result`, hibakezelés; Rustlings; Cargo |
| 5–8. hét | Modulok, trait-ek, generikusok, kollekciók, fájlkezelés, `serde`; CLI gyakorlás |
| 9–12. hét | Async Rust alapok (Tokio), Axum, REST API, SQLx/SQLite; hibakezelés API-ban |
| 13–16. hét | Tauri 2 alapok, parancsok, state, IPC; React/TypeScript alapok a launcher UI-hoz |
| 17–20. hét | TypeScript + Next.js + Tailwind a weboldalhoz; tesztelés (`cargo test`), CI |
| Később | Orchestráció (Tokio, Redis), monitoring, Docker; C++/UE4 csak a C szakasz mélyebb részéhez |

---

## Első 30 nap

1. **hét:** toolchain + repo + Rustlings + `cargo build`.
2. **hét:** a `starless-cli` kipróbálása, Rust alapok gyakorlása, projektdefiníció véglegesítése.
3. **hét:** weboldal v0 (landing) elkészítése és deploy.
4. **hét:** launcher v0 (Tauri) „Hello Starless” + build lista; visszajelzés, következő 90 nap terve.

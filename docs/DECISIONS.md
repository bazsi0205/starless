# Starless – Döntési napló (ADR)

> Rövid, visszakövethető bejegyzések a fontos döntésekről. Formátum: dátum, döntés, indoklás, következmények.

## ADR-001 – Projektnév: Starless

- **Dátum:** 2026.12.15.
- **Döntés:** A projekt neve **Starless**.
- **Indoklás:** Saját márkanév, nem téveszthető össze a hivatalos Fortnite-tal; hangulatos, megjegyezhető.
- **Következmények:** A weboldal, launcher, API és dokumentáció ezt a nevet használja; domain- és arculattervek ehhez igazodnak.

## ADR-002 – Célverzió: Chapter 2 Season 3 (13.40)

- **Dátum:** 2026.12.15.
- **Döntés:** Az elsődleges célverzió a **Chapter 2 Season 3, build 13.40** (CL 14113327, Unreal Engine 4.25).
- **Indoklás:**
  - Az Erbium (S3–S29) és a Reboot (S3–S19) is támogatja.
  - A FortExternalServer `season-13` ága kifejezetten a 13.40-et célozza (Windows és macOS, botok és főellenségek).
  - A 13.40 volt az utolsó macOS-re kiadott Fortnite-verzió.
  - A jelenlegi hosted projektek jellemzően más szezonokra (C2S2, C2S4, C2S7, C1) fókuszálnak, így a C2S3 réteg kevésbé zsúfolt.
- **Következmények / kockázatok:** Kevesebb publikusan elérhető, kifejezetten 13.40-re szabott leírás lehet, mint a népszerűbb szezonokhoz – ezért a **B0** fázisban kötelező a komponensek tényleges kipróbálása és licencük ellenőrzése.

## ADR-003 – Sorrend: A → B → C

- **Dátum:** 2026.12.15.
- **Döntés:** A projekt három szakaszban épül: **A** saját eszközök → **B** self-hosted 13.40 → **C** hosted Starless.
- **Indoklás:** Kezdőként fokozatos tanulás, korai látványos eredmények, kisebb jogi és technikai kockázat az elején.
- **Következmények:** A hosted projekt részletes terve (F0–F4) a C szakaszra vonatkozik; a mindennapi munkát a `docs/ROADMAP.md` A és B szakaszai vezérlik.

## ADR-004 – Stack: Rust-first

- **Dátum:** 2026.12.15.
- **Döntés:** Ahol ésszerű, **Rust**-ot használunk:
  - Launcher: **Tauri 2** (Rust mag + React/TypeScript UI)
  - Backend: **Rust + Axum + Tokio + SQLx** (SQLite → PostgreSQL)
  - CLI: **Rust + clap**
  - Discord bot: **Rust (serenity/poise)**
  - Orchestrator / node agent (C szakasz): **Rust + Tokio**
  - Weboldal frontend: **Next.js + TypeScript + Tailwind** (böngészőben Rust helyett TS)
- **Indoklás:** A projektgazda preferenciája; memóriabiztonság, sebesség, egységes eszközök a launcher/backend/CLI világban.
- **Következmények:**
  - Rust kezdőként meredekebb tanulási görbe, mint a JS – a roadmap külön Rust tanulási sávot tartalmaz.
  - A meglévő gameserver/redirect komponensek (Erbium, Reboot, FortExternalServer, Sinum, stb.) C++/C#-ban vannak; ezeket nem írjuk újra, hanem integráljuk a Rust launcherből.
  - A Rust toolchain (rustup + MSVC Build Tools) telepítése az A0 első lépése.

## ADR-005 – „Mini-hosted első” a C szakaszban

- **Dátum:** 2026.12.15.
- **Döntés:** A hosted szakasz első mérföldköve egy zárt körű, 10–50 fős alfa 13.40-en (1 szezon, 1 mód, 1 régió), nem azonnali nyilvános indulás.
- **Indoklás:** Kisebb kockázat, gyorsabb visszajelzés, fenntartható üzemeltetés.
- **Következmények:** A nyilvános béta és launch csak az alfa stabil működése után indul.

## ADR-006 – Kétnyelvű weboldal, hírek egy forrásból

- **Dátum:** 2026.12.16.
- **Döntés:** A weboldal magyar (`/hu`) és angol (`/en`) útvonalakon érhető el, külön oldalakkal (hírek, letöltés, GYIK). A hírek egyetlen forrása a `web/content/news.json` (magyar és angol szöveg + slug), amit a Rust API a `/api/v1/news` végponton szolgál ki. A Next.js oldal `"use cache"`-sel kéri az API-t, és ha az nem érhető el, a beépített JSON-másolatra esik vissza.
- **Indoklás:** Egy helyen szerkeszthető mindkét nyelv, a weboldal API nélkül is statikusan buildelhető (pl. Vercelre), és az API fejlesztésekor azonnal látszik az összeköttetés.
- **Következmények:** Új hírt a `news.json`-ba kell felvenni, mindkét nyelvű szöveggel és sluggal; a weboldal jelvénye (`Hírek forrása`) mutatja, hogy az API-ból vagy a helyi tartalomból jött-e az adat.

## ADR-007 – SQLite + SQLx az API mögött

- **Dátum:** 2026.12.17.
- **Döntés:** A `starless-api` SQLite adatbázist használ SQLx-szel (`crates/starless-api/migrations/`, alapértelmezett fájl: `starless.db`, `STARLESS_DB_PATH`-tal átírható). A hírek (`news`), buildek (`builds`) és metaadatok (`meta`) táblákból szolgál ki. Induláskor a beépített `web/content/news.json` és a `target_build_info()` `UPSERT`-tel szinkronizálódik az adatbázisba, így a DB nem tud "elavulni", amíg a JSON a forrás.
- **Indoklás:** A roadmap A3 lépése az adatbázis bekötése; ez adja meg a későbbi admin/CRUD és a launcher–API adatcsere alapját. A JSON→DB szinkron miatt a weboldal buildje és a fejlesztés nem törik el, ha valaki még nem futtatott migrációt.
- **Következmények:** Az API válaszformátuma nem változott (a weboldal és a tesztek kompatibilisek). A kézzel felvett, JSON-ban nem szereplő hírek megmaradnak. A migrációkat a build beágyazza (`sqlx::migrate!`), külön futtatás nem kell. A `*.db*` fájlok a `.gitignore`-ban vannak.

## ADR-008 – Admin CRUD tokenes végpontokkal, DB elsődleges hírforrás, launcher–API összekötés

- **Dátum:** 2026.12.17.
- **Döntés:**
  - Az API írási végpontjai (`POST /api/v1/news`, `PUT /api/v1/news/{id}`, `DELETE /api/v1/news/{id}`) `Authorization: Bearer <token>` fejlécet várnak; a tokent a `STARLESS_ADMIN_TOKEN` környezeti változó adja. Ha nincs beállítva, az írási végpontok 503-at adnak, és az API csak olvasható.
  - A hírek validációja és normalizálása a `starless-core`-ban él (`NewsItem::normalize`, `NewsItem::validate`): id/slug formátum, valós naptári dátum, kötelező HU/EN mezők, hosszkorlátok.
  - A beépített `web/content/news.json` csak **üres** `news` tábla esetén seedel induláskor; utána az adatbázis az elsődleges hírforrás, az API-n át tett módosítások újraindítás után is megmaradnak. `STARLESS_RESEED=1` visszatölti a beépített híreket (felülírja az azonos id-jű sorokat, a csak DB-ben lévő hírekhez nem nyúl).
  - A launcher a `/api/v1/news` és `/api/v1/meta` végpontokat kéri (`VITE_STARLESS_API_URL`, alapból `http://127.0.0.1:8080`); ha az API nem érhető el vagy hibás választ ad, a Rustba égetett katalógusra esik vissza (`get_fallback_news` Tauri parancs). A „Hírek” ablak forrásjelvényt mutat (`Starless API` / `Helyi tartalom`), és a napló is jelzi a forrást.
- **Indoklás:** A DB-first működés teszi lehetővé, hogy a hírek ténylegesen szerkeszthetők legyenek az API-n át; a token nélkül indított API olvasási módban továbbra is működik (a weboldal és a launcher is használhatja); a launcher offline/API nélkül is értelmes tartalmat mutat.
- **Következmények:** Az ADR-007 seedelési része módosul (nem upsertel minden induláskor). A publikus API válaszformátum és a weboldal változatlan. Új beépített hírt a `news.json`-ba kell írni, majd friss/üres DB-vel vagy `STARLESS_RESEED=1`-gyel kell betölteni. Az éles weboldal továbbra is a helyi JSON-t mutatja, amíg nincs hosztolt API (`STARLESS_API_URL`). A tokenes CRUD nem helyettesít egy felhasználókezelést – később kerülhet elé admin bejelentkezés.

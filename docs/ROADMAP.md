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
- [ ] GitHub repo és GitHub Projects (lokális git init kész; távoli repó még nincs)
- [ ] Rust alapok: Rustlings első fejezetei
- [ ] Projektdefiníció és döntési napló átnézése

**Kész, ha:** `cargo run -p starless-cli -- target` lefut, és minden eszköz telepítve van.

### A1 – Weboldal v0 (2–3 hét)

- [x] Landing: hero, A → B → C szakaszok, „Miért 13.40?”, állapot/roadmap, hírek, GYIK, launcher-előnézet, disclaimer – `web/`
- [x] Weboldal v2: külön oldalak (Hírek, Letöltés, GYIK), magyar (`/hu`) és angol (`/en`) nyelv, saját témázott 404, átirányítások
- [x] Hírek a `web/content/news.json` fájlból, amit a Rust API (`/api/v1/news`) szolgál ki; ha az API nem érhető el, a web a helyi másolatra esik vissza
- [x] Reszponzív, sötét hangulatú design (mélykék + cián), `next build` és `eslint` zöld
- [ ] Deploy (Vercel / Cloudflare Pages) – a kód kész, a felhasználó Vercel-bejelentkezése kell hozzá

**Kész, ha:** a weboldal éles linken elérhető, és meg tudod mutatni. (A kód kész, a deploy még hátravan.)

### A2 – Launcher v0 (Tauri 2 + React/TS) (3–5 hét)

- [x] `apps/launcher` Tauri 2 projekt, „Starless” ablak, design
- [x] Rust parancsok: build mappa szkennelése, 13.40 felismerése (`starless-core`), beállítások mentése
- [x] Build lista, profilok, indítás gomb (exe futtatása), napló
- [x] Első release build (NSIS/MSI) – helyben elkészült (`Starless_0.1.0_x64-setup.exe`, `Starless_0.1.0_x64_en-US.msi`); a nyilvános letöltés (GitHub Release) még nincs kirakva

**Kész, ha:** a launcher elindít egy 13.40-es Fortnite exe-t a megadott mappából. ✅ (teljesült)

### A3 – Saját Rust API + CLI (3–4 hét) ← *most itt tartunk*

- [x] `starless-api`: `/health`, `/api/v1/meta`, `/api/v1/builds`, `/api/v1/news`, `/api/v1/news/{slug}` (v0 kész)
- [x] SQLite + SQLx bekötése, migrációk (`crates/starless-api/migrations/`), hírek és buildek adatbázisból – a beépített JSON és a célverzió induláskor szinkronizálódik a `starless.db`-be
- [ ] Hírek/buildek szerkesztése az adatbázisból (admin/CRUD, a JSON kiváltása)
- [x] `starless-cli`: `target`, `scan`, `doctor` (v0 kész)
- [x] `starless-cli` bővítése: `starless news [--lang hu|en] [--limit N]`
- [ ] Launcher és weboldal összekötése az API-val – a weboldal már az API-ból olvassa a híreket (fallback: helyi JSON); a launcher bekötése még hátravan
- [x] Alap tesztek (`cargo test` – 19 teszt), CI (GitHub Actions: Rust fmt/clippy/test/build + web lint/build)

**Kész, ha:** a launcher az API-ból tölti a híreket és a build metaadatokat, és a CI zöld.

### A4 – Közösségi alapok (opcionális, 2–3 hét)

- [ ] Discord szerver struktúra, szabályok, disclaimer
- [ ] Rust Discord bot (serenity/poise): `/build`, `/status`, `/news`
- [ ] Admin alapok (hírek kezelése)

---

## B szakasz – Self-hosted 13.40

### B0 – Komponensek kiválasztása (1 hét)

- [ ] Erbium (S3–S29) kipróbálása 13.40-nel
- [ ] Reboot (S3–S19) kipróbálása 13.40-nel
- [ ] FortExternalServer `season-13` ág értékelése (13.40, CL 14113327, Windows + macOS, botok és főellenségek)
- [ ] Backend jelöltek: LawinServerV2, Reload, Nexa; redirect: Sinum, Tellurium, Paradise
- [ ] Licencek, támogatottság, stabilitás dokumentálása

**Kész, ha:** van egy rövid összehasonlító táblázat és egy elsődleges választás.

### B1 – Lokális szerver összerakása (1–3 hét)

- [ ] 13.40 build + gameserver + backend + redirect egy gépen
- [ ] Solo meccs végigjátszása
- [ ] Lépések dokumentálása magyarul és angolul

### B2 – Integráció a Starless launcherbe (2–4 hét)

- [ ] „Starless Local” profil: build mappa, backend, redirect, indítás egy gombbal
- [ ] Folyamatok kezelése Rustból (indítás, leállítás, naplók, hibakezelés)
- [ ] Konfiggenerálás, portütközések kezelése, egészségellenőrzés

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

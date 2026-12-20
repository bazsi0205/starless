# Starless

**Chapter 2 Season 3 (13.40) öröksége – közösségi OG Fortnite projekt, Rust alapokon.**

> Nem hivatalos projekt. Nem áll kapcsolatban az Epic Games-szel, és nem is támogatja vagy engedélyezi az Epic Games.

## Mi ez?

A **Starless** egy közösségi OG Fortnite (OGFN) projekt, amelynek célja, hogy a **Chapter 2 Season 3 (13.40)** élményét hozza vissza három szakaszban:

1. **A szakasz – Saját eszközök:** Starless launcher (Tauri + Rust), weboldal, saját Rust API és CLI.
2. **B szakasz – Self-hosted 13.40:** működő helyi szerver nyílt forrású komponensekből, a Starless launcherből egy kattintással indítva.
3. **C szakasz – Hosted Starless:** zárt körű, majd nyilvános hosted szerver 13.40-en.

Részletek: [`docs/PROJEKTDEFINICIO.md`](docs/PROJEKTDEFINICIO.md) · [`docs/ROADMAP.md`](docs/ROADMAP.md) · [`docs/DECISIONS.md`](docs/DECISIONS.md) · [`docs/SETUP.md`](docs/SETUP.md) · [`docs/B1-LOKALIS-SZERVER.md`](docs/B1-LOKALIS-SZERVER.md)

**Letöltés és linkek:** [Starless Launcher v0.1.0 – GitHub Release](https://github.com/bazsi0205/starless/releases/tag/v0.1.0) · [Éles weboldal](https://web-balazs-projects1.vercel.app) · [Forráskód a GitHubon](https://github.com/bazsi0205/starless)

## Célverzió

| Mező | Érték |
|---|---|
| Chapter / Season | Chapter 2, Season 3 |
| Build | **13.40** |
| CL | 14113327 |
| Unreal Engine | 4.25 |
| Platform | Windows (a 13.40 az utolsó macOS build is, így macOS is szóba jöhet) |

## Stack (Rust-first)

| Terület | Eszköz |
|---|---|
| Launcher | Tauri 2 (Rust) + React/TypeScript UI |
| Backend API | Rust + Axum + Tokio + SQLx |
| CLI | Rust + clap |
| Discord bot | Rust (serenity/poise) |
| Weboldal | Next.js 16 + TypeScript + Tailwind CSS 4 |
| Self-hosted komponensek (B) | **Elsődleges:** Erbium + Reload Backend + Tellurium (+ hordozható MongoDB, Node.js) · **tartalék:** FortExternalServer – integráció a Rust launcherből |

## Repo struktúra

```
starless/
├─ Cargo.toml              # Rust workspace
├─ Cargo.lock              # rögzített függőségek
├─ rust-toolchain.toml     # stable + rustfmt + clippy
├─ .github/workflows/      # CI (Rust: fmt, clippy, test, build; web: lint, build)
├─ .vscode/                # ajánlott kiegészítők
├─ crates/
│  ├─ starless-core/       # közös logika: célverzió, build-felismerés, launcher (profilok, scan), hírek, DLL-injektálás, Starless Local készlet
│  ├─ starless-cli/        # `starless` parancssori eszköz (target, scan, doctor, news, inject, local)
│  └─ starless-api/        # Axum + SQLite (SQLx): olvasás + tokenes hír-CRUD (POST/PUT/DELETE)
├─ apps/
│  └─ launcher/            # Tauri 2 launcher (React + TypeScript UI, Rust parancsok)
├─ web/                    # Next.js 16 weboldal – magyar + angol, külön oldalak, hírek az API-ból
│  ├─ app/[lang]/          # /hu és /en útvonalak (főoldal, hírek, letöltés, GYIK) + 404
│  ├─ components/          # hero, szakaszok, roadmap, hírkártyák, GYIK, lábléc…
│  ├─ content/news.json    # a hírek egyetlen forrása (magyar + angol) – a Rust core is ezt olvassa
│  └─ lib/                 # i18n szótárak, hírkezelés, API-lekérés, segédfüggvények
├─ tools/
│  └─ b1/                   # B1 helyi szerver-készlet vezérlése (a komponensek a repón kívül, starless-b1\ alatt)
└─ docs/                   # projektdefiníció, roadmap, döntések, setup, B0/B1
```

## Gyors indítás (fejlesztéshez)

Előfeltétel: Rust (rustup) + MSVC Build Tools Windows-on, valamint Node.js a weboldalhoz és a launcher UI-hoz. Részletes útmutató: [`docs/SETUP.md`](docs/SETUP.md).

```powershell
# Fordítás és tesztek
cargo build
cargo test

# A célverzió kiírása
cargo run -p starless-cli -- target

# Egy build mappa vizsgálata
cargo run -p starless-cli -- scan "C:\Games\Fortnite-13.40"

# A legfrissebb hírek listázása (magyarul / angolul)
cargo run -p starless-cli -- news --limit 3
cargo run -p starless-cli -- news --lang en

# DLL-ek betöltése futó 13.40-es játékba a starless-b1\dist készletből (Windows; részletek a B1 útmutatóban)
cargo run -p starless-cli -- inject --kit-dir ..\starless-b1\dist --wait 120 --delay 5

# API indítása (http://127.0.0.1:8080/health) – első induláskor létrehozza a starless.db-t
cargo run -p starless-api
```

### API környezeti változók és hírkezelés

| Változó | Alapértelmezés | Mire való? |
|---|---|---|
| `STARLESS_DB_PATH` | `starless.db` | Az SQLite adatbázis helye (a munkakönyvtárban). |
| `STARLESS_BIND` | `127.0.0.1:8080` | A figyelt cím; pl. `0.0.0.0:8080`, ha másik gépről is el kell érni. |
| `STARLESS_ADMIN_TOKEN` | – | Ha be van állítva, az írási végpontok ezt a tokent kérik (`Authorization: Bearer <token>`). Nélküle az API csak olvasható (az írási kérések 503-at adnak). |
| `STARLESS_RESEED` | – | `1` esetén induláskor újratölti a beépített `web/content/news.json` híreit és a célverziót a DB-be (a felülírt vagy törölt beépített híreket visszaállítja; a csak DB-ben lévő hírekhez nem nyúl). |

A hírek első induláskor a beépített `web/content/news.json`-ból kerülnek a `news` táblába; utána az adatbázis az elsődleges, és az API-n át szerkeszthetők:

| Művelet | Végpont | Token kell? |
|---|---|---|
| Hírek listája | `GET /api/v1/news` | nem |
| Egy hír (magyar vagy angol slug) | `GET /api/v1/news/{slug}` | nem |
| Új hír létrehozása | `POST /api/v1/news` (teljes `NewsItem` JSON) | igen |
| Hír módosítása | `PUT /api/v1/news/{id}` (a törzs `id`-ja egyezzen az útvonallal) | igen |
| Hír törlése | `DELETE /api/v1/news/{id}` | igen |

```powershell
# API indítása admin tokennel
$env:STARLESS_ADMIN_TOKEN = "valami-hosszu-titok"
cargo run -p starless-api

# Új hír felvétele (a JSON szerkezete: web/content/news.json egy eleme)
curl.exe -X POST http://127.0.0.1:8080/api/v1/news `
  -H "Authorization: Bearer valami-hosszu-titok" `
  -H "Content-Type: application/json" `
  --data-binary "@uj-hir.json"

# Hír törlése
curl.exe -X DELETE http://127.0.0.1:8080/api/v1/news/uj-hir-id `
  -H "Authorization: Bearer valami-hosszu-titok"
```

Hibaválaszok is JSON-ban jönnek (`{"error": "..."}`, hibás slug esetén `slug` mezővel is): `401` rossz/hiányzó token, `409` duplikált id vagy slug, `422` validációs hiba (dátum, slug, üres mező stb.), `400` hibás JSON vagy eltérő `id`, `404` nincs ilyen hír.

### Self-hosted 13.40 helyi szerver (B1 – az elsődleges B útvonal)

A B szakasz elsődleges útja: **Erbium + Reload Backend + Tellurium**, hordozható MongoDB 6.0.28 és Node.js 22.24.0 LTS futtatókörnyezettel. A harmadik féltől származó komponensek a repón **kívül**, a mellette lévő `starless-b1\` mappában élnek; a repóban csak a saját vezérlő scriptek vannak (`tools\b1\`). A FortExternalServer `season-13` a tartalék solo/LAN út.

```powershell
tools\b1\b1.cmd setup            # klónozás, letöltés, npm install, Erbium + Tellurium build, konfiguráció
tools\b1\b1.cmd start            # MongoDB + Reload Backend (127.0.0.1:27017, HTTP 3551, XMPP/matchmaker 80)
tools\b1\b1.cmd status
tools\b1\b1.cmd create-account   # helyi fiók (e-mail, játékbeli név, jelszó) – Discord bot nélkül
tools\b1\b1.cmd stop
```

Előkészítés: Git + VS 2022 Build Tools (C++ munkaterhelés), kb. 2,5 GB hely; a Node.js és a MongoDB hordozható példányát a `setup` tölti le, külön telepítés nem kell. A buildelt DLL-ek (`Erbium.dll`, `ErbiumClient.dll`, `Tellurium.dll`) a `starless-b1\dist\` mappába kerülnek.

A futó játékba a DLL-eket a saját Rust injektorral, a `starless` CLI-vel lehet betölteni (ADR-013: `LoadLibraryW` távoli szálon, `Tellurium.dll` → `Erbium.dll`, opcionálisan `ErbiumClient.dll`):

```powershell
# a starless mappából, a már futó 13.40-es játékhoz
cargo run -p starless-cli -- inject --kit-dir ..\starless-b1\dist
cargo run -p starless-cli -- inject --kit-dir ..\starless-b1\dist --with-client
```

Ugyanez a készlet a **Starless Launcherből** is kezelhető (B2, ADR-014): a profil nézet alatti **„Starless Local – helyi szerver”** kártyán bekapcsolható a „Helyi szerver használata indításkor”, kiválasztható a készletmappa, látható a MongoDB/Reload Backend állapota, és külön gombokkal indítható/leállítható a backend. Bekapcsolt állapotban a profil `Indítás` gombja egy lépésben elindítja a MongoDB-t és a Reload Backendet (ha még nem futnak), elindítja a játékot, majd betölti a `dist\` DLL-jeit (`Tellurium.dll` → `Erbium.dll`, opcionálisan `ErbiumClient.dll`). A launcher és a `tools\b1` közös PID-fájljait és naplóit használja, így a `b1.cmd` és a launcher egymás mellett is működik. Parancssorból ugyanez a logika:

```powershell
cargo run -p starless-cli -- local status --kit-dir ..\starless-b1 --with-client
cargo run -p starless-cli -- local start --kit-dir ..\starless-b1
cargo run -p starless-cli -- local stop --kit-dir ..\starless-b1
```

A teljes útmutató, portok, konfiguráció, hibaelhárítás és a 13.40-es élő teszt lépései: [`docs/B1-LOKALIS-SZERVER.md`](docs/B1-LOKALIS-SZERVER.md) (a launcher/CLI rész a 10. pont). Az injektor és a készlet-kezelés teszt-folyamattal, illetve élő készlettel igazolva; a **13.40-es Fortnite-ba töltés és az élő teszt még hátra van** (saját, jogszerűen birtokolt 13.40 build kell hozzá). A nyilvános `v0.1.0` launcher-telepítő még a Starless Local funkció előtt készült.

### Launcher (Tauri 2)

```powershell
cd apps\launcher
npm install
npm run tauri dev     # fejlesztői ablak (Vite + Tauri)
npm run tauri build   # produkciós exe + NSIS/MSI telepítő
```

Részletek: [`apps/launcher/README.md`](apps/launcher/README.md).

### Weboldal (Next.js)

```powershell
cd web
npm run dev      # http://localhost:3000 → /hu
npm run build    # produkciós build (API nélkül is működik: helyi hírekre esik vissza)
npm run lint
```

Ha az API is fut (`cargo run -p starless-api`), a build/oldal a híreket tőle kéri (`STARLESS_API_URL`, alapból `http://127.0.0.1:8080`). Részletek: [`web/README.md`](web/README.md). Ha a PowerShell nem engedi az `npm`-et, használd az `npm.cmd`-t vagy a `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` parancsot.

A launcher „Hírek” ablaka szintén a Starless API-t kéri (`/api/v1/news` és `/api/v1/meta`); a címe build időben a `VITE_STARLESS_API_URL` változóval írható át (alapból `http://127.0.0.1:8080`). Ha az API nem érhető el, a launcherbe égetett hírkatalógus jelenik meg „Helyi tartalom” jelvénnyel.

## Állapot

- [x] Projektnév, célverzió, sorrend, stack rögzítése
- [x] Projektdefiníció, roadmap, döntési napló, setup útmutató
- [x] Rust workspace váz (core, CLI, API) – `cargo build`, `test`, `clippy`, `fmt` zöld
- [x] Rust toolchain + Git + VS Code + Build Tools telepítve
- [x] CI workflow és VS Code ajánlások a repóban (Rust + web job)
- [x] Weboldal v0 – Next.js + Tailwind landing (`web/`)
- [x] Weboldal v2 – külön oldalak, magyar + angol nyelv, hírek az API-ból (fallback: helyi JSON), saját 404
- [ ] Weboldal deploy (Vercel / Cloudflare Pages) – a felhasználó Vercel-bejelentkezése kell hozzá
- [x] Weboldal deploy Vercelen: https://web-balazs-projects1.vercel.app (magyar `/hu`, angol `/en`; amíg nincs hosztolt API, „Helyi tartalom” jelvénnyel)
- [x] GitHub repo létrehozása és első push: https://github.com/bazsi0205/starless (CI zöld)
- [x] Admin/CRUD hírekhez az API-ban (`POST/PUT/DELETE /api/v1/news`, Bearer token, validáció, 27 teszt)
- [x] Launcher–API összekötés: „Hírek” ablak, `/api/v1/news` + `/api/v1/meta`, forrásjelvény, beépített fallback
- [x] Launcher nyilvános kiadása: GitHub Release `v0.1.0` (NSIS `.exe`, MSI, `SHA256SUMS.txt`) + letöltési linkek a weboldalon
- [ ] Buildek szerkesztése admin végpontokról (opcionális, egyelőre olvashatók)
- [x] B1 helyi szerver-készlet (Erbium + Reload Backend + Tellurium + hordozható MongoDB 6.0.28 / Node.js 22.24.0 LTS): `setup`/`build`/`start`/`stop`/`status`/`create-account`, backend-oldali teszt zöld (13.40 build nélkül)
- [x] DLL-injektálás Rustból: `starless-core` `inject` modul + `starless inject` CLI (LoadLibraryW, Tellurium → Erbium sorrend, `--kit-dir`/`--pid`/`--wait`/`--delay`/`--with-client`), teszt-folyamattal igazolva (ADR-013)
- [x] B2 – „Starless Local” a launcherben: `starless-core::local` (készlet-ellenőrzés, MongoDB + Reload Backend indítás/leállítás natív `CreateProcessW`-vel, közös PID-fájlok, egészségellenőrzés), automatikus DLL-injektálás az `Indítás` gombbal, „Starless Local” kártya a launcherben + `starless local status|start|stop` CLI; élő készletes teszt zöld, a 13.40-es játékkal való élő próba még hátra van (ADR-014)
- [ ] Self-hosted 13.40 élő játékteszt (elsődleges: DLL-betöltés 13.40 buildbe, bejelentkezés, solo meccs; tartalék: FortExternalServer `season-13`)
- [ ] Hosted alfa (C szakasz)

## Jogi megjegyzés

A Starless nem terjeszt Fortnite játékfájlokat, és nem értékesít Epic-tartalmat. A launcher csak a felhasználó saját, jogszerűen birtokolt telepítését kezeli. A „Fortnite” és a hozzá kapcsolódó márkajelzések az Epic Games tulajdonát képezik. Minden felhasznált nyílt forrású komponens licencét tiszteletben tartjuk és feltüntetjük.

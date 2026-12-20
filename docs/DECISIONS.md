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

## ADR-009 – B0: self-hosted 13.40 komponensek kiválasztása

- **Dátum:** 2026.12.18.
- **Döntés:** A részletes összehasonlítás a [`B0-KOMPONENSEK.md`](B0-KOMPONENSEK.md) dokban él. Elsődleges út a B1 solo/LAN mérföldkövéhez a **FortExternalServer `season-13`** (MIT, pontosan 13.40 / CL 14113327, önálló listen server, backend és redirect nélkül). Másodlagos, teljes backend-élményt adó út: **Erbium (GPL-3.0) + Reload Backend (BSD-3-Clause) + Tellurium (BSD-3-Clause)**. Tartalék: Project Reboot 3.0 (BSD-3-Clause). Licenc nélküli komponensek (Nexa, Paradise) nem kerülnek a terjesztésbe; a Starless nem terjeszt játékfájlt, kulcsot vagy Epic-tartalmat.
- **Indoklás:** A FortExternalServer a célverzióra szabott, a legkevesebb mozgó alkatrészt igényli, és a launcherből könnyen indítható; a build a meglévő VS 2022 Build Tools `v143` override-dal sikeresen lefutott (331 264 byte-os exe). Az Erbium + Reload + Tellurium kombináció érettebb és több funkciós, de Node.js + MongoDB + redirect konfigurációt igényel, és 13.40-en még tesztelendő.
- **Következmények:** A B1 első lépése a saját, jogszerűen birtokolt 13.40-es telepítéssel való futtatás (FortExternalServer), utána a backend-es út összeállítása. A külső komponensek licenceit és copyright szövegeit terjesztés esetén meg kell őrizni; GPL komponenst külön folyamatként, módosítás jelölésével és forrásbiztosítással lehet terjeszteni. A launcherbe nem kerül Epic-tartalom; a külső eszközök külön, felhasználó által letöltött/buildelt komponensek maradnak.

## ADR-010 – Launcher kiadás: GitHub Release `v0.1.0` és weboldalas letöltési linkek

- **Dátum:** 2026.12.18.
- **Döntés:** A launcher első nyilvános kiadása a GitHub **Release `v0.1.0`**, mellékletei a `Starless_0.1.0_x64-setup.exe` (NSIS, ajánlott), a `Starless_0.1.0_x64_en-US.msi` és a `SHA256SUMS.txt`. A weboldal Letöltés oldala a GitHub Release-re mutató közvetlen linkeket mutat; a linkek a `web/lib/site.ts` konstansaiban élnek. A telepítő nincs digitálisan aláírva – ezt a Letöltés oldal, a kiadási jegyzetek és a launcher README is jelzi.
- **Indoklás:** A GitHub Release ingyenes, verziózott és ellenőrző összegekkel kísérhető; a weboldal nem tárol binárist, csak linkel. Az aláírás hiánya miatt a SmartScreen-figyelmeztetés várható, ezért a felhasználót előre tájékoztatjuk.
- **Következmények:** Új launcher-verziónál a verziót a `apps/launcher/package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, majd a release és a `web/lib/site.ts` linkjei mentén kell frissíteni. Az `.exe`/`.msi` build-artefaktumok továbbra is a `.gitignore` miatt nincsenek a repóban, csak a Release mellékleteiként. A közvetlen GitHub-linkek mellett a felhasználó a Release oldalról is letölthet.

## ADR-011 – B útvonal: Erbium + Reload Backend + Tellurium az elsődleges, FortExternalServer a tartalék

- **Dátum:** 2026.12.18.
- **Döntés:** Az ADR-009 sorrendjét felülírja: a B szakasz elsődleges útja az **Erbium (GPL-3.0) + Reload Backend (BSD-3-Clause) + Tellurium (BSD-3-Clause)** kombináció. A **FortExternalServer `season-13`** (MIT) a tartalék solo/LAN út marad; a Project Reboot 3.0 továbbra is másodlagos tartalék. A licenc nélküli Nexa és Paradise továbbra is kizárt.
- **Indoklás:** A felhasználó a teljesebb, backend-élményt adó utat preferálja (fiókok, locker, shop, barátok, XMPP, matchmaking). Az Erbium/Reload/Tellurium komponensek érettebbek és aktívabbak, és a helyi készlet (MongoDB + Node + buildelt DLL-ek) backend-oldalról már működik és tesztelt; a 13.40-es játékbuilddel való élő teszt a B1 hátralévő része. A FortExternalServer buildje megvan, így gyorsan elővehető, ha az elsődleges út 13.40-en problémákba ütközne.
- **Következmények:** A B1 első élő tesztje Erbium + Reload + Telluriummal történik; a FortExternalServer kipróbálása csak tartalékként szükséges. Az ADR-009 licenc- és terjesztési megkötései változatlanul érvényesek (külön folyamat, forrás- és licencbiztosítás, nincs Epic-tartalom vagy játékfájl a repóban). A részletes állapot és útmutató: [`B1-LOKALIS-SZERVER.md`](B1-LOKALIS-SZERVER.md), [`B0-KOMPONENSEK.md`](B0-KOMPONENSEK.md).

## ADR-012 – B1 helyi szerver-készlet: repón kívüli `starless-b1`, hordozható Node 22 + MongoDB 6.0.28, saját fióklétrehozás

- **Dátum:** 2026.12.18.
- **Döntés:**
  - A harmadik féltől származó komponensek (Erbium, Tellurium, Reload Backend forrása, MongoDB, Node.js) továbbra sem kerülnek a Starless repóba: a `tools\b1\` scriptek a repó melletti `starless-b1\` mappába klónozzák/letöltik/buildelik őket rögzített commitokkal (Erbium `f59521d`, Tellurium `8750678`, Reload Backend `a0a35e7`).
  - A Reload Backend saját, hordozható **Node.js 22.24.0 LTS** futtatókörnyezetet kap, mert a Reload által használt `buffer-equal-constant-time` a `SlowBuffer`-t használja, ami a rendszer Node.js 26-jából már eltűnt (`TypeError: Cannot read properties of undefined (reading 'prototype')` induláskor). Az adatbázis hordozható **MongoDB 6.0.28** (a Reload `mongoose` 6.6.5 driveréhez igazítva; nincs rendszerszintű telepítés).
  - A Reload konfiguráció Discord bot és Reboot-fiókok nélkül fut (`bUseDiscordBot: false`, `bEnableRebootUser: false`, `bEnableCalderaService: false`, `bEnableHTTPS: false`); a fiókokat a `tools\b1\reload-create-account.js` hozza létre a backend saját `registerUser` függvényével (bcrypt hash, 12 profil, friends, userstats dokumentum). A jelszó a `STARLESS_ACCOUNT_PASSWORD` környezeti változón át jut el a segédszkripthez.
  - Minden szolgáltatás loopbackre (`127.0.0.1`) köt: MongoDB 27017, Reload HTTP 3551, XMPP + matchmaker 80, Erbium UDP 7777. A LAN beállítás külön (kézi vagy B2-kori) konfiguráció.
  - A háttérfolyamatokat a script a WMI `Win32_Process.Create` hívásával indítja (a Node-hoz egy kis `run\backend-launch.cmd` burkolón át), nem `Start-Process`-szel: Windows PowerShell 5.1 alatt az utóbbi örökölné a hívó stdout-csővezetékét, és a csővezetékbe kötött `b1.cmd start` addig várna, amíg a szerver le nem áll.
- **Indoklás:** A felhasználó gépén nincs szükség rendszerszintű Node.js/MongoDB telepítésre vagy verzióütközések kezelésére; a készlet önálló, hordozható, és a repó tiszta marad (nincs benne harmadik féltől származó bináris vagy forrás). A Discord bot nélküli fióklétrehozás megőrzi a Reload saját validációját és jelszókezelését, miközben nem kell külső szolgáltatás.
- **Következmények:** A készlet a `starless-b1\` mappában él, a `tools\b1\b1.cmd` kezeli (`setup`, `build`, `start`, `stop`, `restart`, `status`, `create-account`); a `setup` újrafuttatása visszaállítja a loopback konfigurációt, ezért LAN-hoz utána kézzel kell átírni. A `vc_redist.x64.exe` és a MongoDB/Node zip nem kerül a repóba. Az élő 13.40-es teszt (DLL-betöltés a Fortnite-ba) és a Rust launcherbe épített folyamatkezelés (B2) külön lépés.

## ADR-013 – DLL-injektálás: `LoadLibraryW` + `CreateRemoteThread`, Tellurium → Erbium sorrend, Rust core + `starless inject` CLI

- **Dátum:** 2026.12.20.
- **Döntés:**
  - A B útvonal DLL-jeit a saját Rust kódunk tölti be egy futó Fortnite-folyamatba (`FortniteClient-Win64-Shipping.exe`): `OpenProcess` → `VirtualAllocEx` + `WriteProcessMemory` (UTF-16 útvonal) → `CreateRemoteThread(LoadLibraryW)` → `WaitForSingleObject` + `GetExitCodeThread`. Nem manual mapping és nem külső injector: a Tellurium `ManualMapping=false` beállítása marad, az Erbium és a Tellurium is normál DLL, amelynek a `DllMain`-ja saját munkaszálat indít.
  - A logika a `starless-core` `inject` moduljában él (minden platformon lefordul; Windowson kívül `UnsupportedPlatform` hibát ad), így ugyanazt használhatja a `starless inject` CLI és később a Tauri launcher (B2) is.
  - Alapértelmezett betöltési sorrend a készletből (`--kit-dir`): `Tellurium.dll` (a redirect hookok előbb), majd `Erbium.dll` (gameserver + ImGui); az `ErbiumClient.dll` (F3/F4 kliensoldali javítások) csak külön kéréssel (`--with-client`) töltődik be. A két fő DLL egymástól független; a lényeg, hogy a bejelentkezés előtt mindkettő betöltve legyen.
  - Minden útvonalat az első injektálás előtt ellenőrzünk (létező fájl, abszolút útvonal), így egy elgépelés nem hagyja félig betöltött állapotban a játékot. A `LoadLibraryW` sikerét a távoli szál kilépési kódjából olvassuk vissza: `0` esetén a betöltés nem sikerült (nem 64 bites DLL vagy folyamat, hiányzó függőség, vagy a `DllMain` `FALSE`-t adott).
  - A kézi injector szerepét a `starless inject` CLI veszi át: `--process <név>` (alapból `FortniteClient-Win64-Shipping.exe`) vagy `--pid`, `--dll <útvonal>` többször, `--kit-dir <starless-b1\dist>`, `--with-client`, `--wait <mp>` (a folyamat megjelenésére), `--delay <mp>` (injektálás előtti várakozás). Ha a névre több folyamat illeszkedik, hibát ad és `--pid`-ot kér, hogy ne találomra válasszunk.
- **Indoklás:** A lehető legegyszerűbb, jól ismert és ellenőrizhető betöltési mód; nincs plusz harmadik féltől származó injector, és a launcher ugyanazt a Rust kódot hívhatja majd. A `LoadLibraryW` a megadott (abszolút) útvonalról tölti be a DLL-t, így a `starless-b1\dist\` mappa maradhat a helyén, a repóba továbbra sem kerül bináris.
- **Teszt (13.40 build nélkül, 2026.12.20.):** a `starless inject` valódi 64 bites teszt-folyamatba (saját teszt-host + teszt-DLL-ek a gép temp mappájában, nem a repóban) 3 DLL-t töltött be – köztük ékezetes útvonalról –, mindhárom `DllMain`-ja lefutott; a `DllMain`-ból `FALSE`-t adó DLL-t hibaként elutasította; hiányzó DLL esetén minden útvonalat még injektálás előtt ellenőrzött; több azonos nevű folyamatnál `--pid`-ot kért; a `--wait` és a `--delay` működött. Az élő 13.40-es Fortnite-bal ez még hátra van.
- **Következmények:** A `starless-core` Windowson a `windows-sys` 0.61 crate-t használja (`cfg(windows)`); a CI (Ubuntu) csak a platformfüggetlen részt és a hibaútakat fordítja/teszteli, ezért a Windows-specifikus utat helyben kell `cargo clippy`/`cargo test` alatt ellenőrizni. A launcherbe épített „Starless Local” profil (folyamatindítás, backend, automatikus injektálás) a B2 következő lépése; a CLI mostantól a kézi, 13.40-es élő teszt eszköze.

## ADR-014 – B2: „Starless Local” a launcherben – backend-kezelés Rustból és automatikus DLL-injektálás

- **Dátum:** 2026.12.20.
- **Döntés:**
  - **Egy közös Rust modul:** a B1 készlet kezelése a `starless-core` új `local` moduljában él (`LocalKit`, `local_status`, `start_local_backend`, `stop_local_backend`, `launch_profile_with_kit`, `detect_kit_dir`). Ugyanezt használja a `starless local status|start|stop [--kit-dir <mappa>] [--with-client]` CLI és a launcher is; a CLI `--kit-dir` nélkül, illetve a launcher beállítás nélkül a `STARLESS_B1_ROOT` környezeti változót, majd az exe/munkakönyvtár szülőmappái melletti `starless-b1` mappát keresi.
  - **Készlet-elrendezés változatlan:** a launcher nem hoz létre új mappát és nem másol binárist; a meglévő `starless-b1\` szerkezetet használja (`components\`, `dist\`, `data\mongodb`, `logs\`, `run\`). A Reload Backend konfigurációját továbbra is a `tools\b1\b1.cmd setup` írja; a launcher csak ellenőrzi, hogy minden szükséges elem megvan-e (`ensure_kit_ready`: MongoDB, Node 22, `reload-backend\index.js`, `dist\Tellurium.dll`, `dist\Erbium.dll`, opcionálisan `dist\ErbiumClient.dll`).
  - **Szolgáltatásindítás `CreateProcessW`-vel, nem `Command::spawn`-nal:** Windowson a MongoDB-t (`mongod.exe --dbpath … --bind_ip 127.0.0.1 --port 27017 --logpath … --logappend`) és a Reload Backendet (`components\node22\node.exe index.js`, munkakönyvtár: `components\reload-backend`) közvetlenül indítjuk, `CREATE_NO_WINDOW` + `EXTENDED_STARTUPINFO_PRESENT` jelzőkkel, `stdin`/`stdout`/`stderr` átirányítással (`NUL`, illetve `logs\backend.out.log` / `logs\backend.err.log`), és `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` attribútummal, amely csak ezt a három leírót örökíti. Oka: a Rust `Command::spawn` a hívó öröklődő stdout-csővezetékét is továbbadja a hosszan futó `mongod`/`node` folyamatnak, így a csővezetékbe kötött hívó (pl. `starless local start | ...` vagy `b1.cmd start | ...`) nem térne vissza, amíg a szerver le nem áll. A PowerShell-scripteknél ezért van WMI-indítás; a launcher ugyanezt a problémát natívan, `CreateProcessW`-vel kerüli el.
  - **Kétirányban kompatibilis PID-fájlok:** a launcher a szokásos `run\mongod.pid` és `run\backend.pid` fájlokat írja; a `backend.pid` a launcher által indított `node.exe` PID-jét tartalmazza (a `b1.cmd start` alatt ez a burkoló `cmd.exe` PID-je). A `tools\b1` `Get-B1TrackedProcess`/`Stop-All` ezért a `backend.pid`-et `cmd.exe` **vagy** `node.exe` folyamatnévvel is elfogadja (`-ProcessNames`), így a `b1.cmd status`/`stop` a launcher által indított szolgáltatásokat is látja és leállítja, a launcher `Leállítás` gombja pedig a `b1.cmd`-vel indított `cmd` fát is leállítja. A PID-fájlok írása/megtisztítása hiba esetén is megtörténik.
  - **Indítás/leállítás:** `start_local_backend` idempotens: ha a MongoDB és a Reload Backend már fut és válaszol, nem indít újat; ha egy szükséges portot más program fog (80, 3551, 27017), magyar hibaüzenettel leáll; indulás után 250 ms-onként ellenőrzi a 27017-es portot (max. 20 s), majd a 3551-es portot és a `GET /unknown` `200` válaszát (max. 25 s); hiba esetén a napló utolsó sorait is megjeleníti. `stop_local_backend` a követett PID-fákat `taskkill /PID <pid> /T /F`-fel állítja le, és legfeljebb 4 s-ig vár a 27017/3551/80 portok bezáródására (ha nem záródnak, figyelmeztet).
  - **Egy gombos indítás:** az `AppSettings.local` (`LocalSettings { enabled: false, kit_path: None, with_client: false }`, visszafelé kompatibilis `#[serde(default)]`) `enabled = true` esetén a launcher `Indítás` parancsa előbb ellenőrzi a készletet, elindítja (vagy már futóként elfogadja) a backendet, majd elindítja a játékot a profilból, vár 2 másodpercet (`DEFAULT_INJECT_DELAY`, közben figyeli, hogy a folyamat elindult-e), és a `starless-core::inject::inject_dll`-lel (`LoadLibraryW` + `CreateRemoteThread`, ADR-013) abszolút útvonalról betölti a DLL-eket `Tellurium.dll` → `Erbium.dll` sorrendben (opcionálisan `ErbiumClient.dll`). Ha egy DLL betöltése hibára fut, a játék nem áll le: az addig betöltött DLL-ek és a hibaüzenet a naplóba és a `LaunchResult.local` (`injected`, `injectError`) mezőbe kerülnek. Kikapcsolt állapotban az indítás változatlan (nincs backend, nincs injektálás).
  - **Tauri-parancsok:** `get_local_status` (async, `spawn_blocking` alatt mintavételez, hogy a portpróbák ne blokkolják a fő szálat), `set_local_settings`, `start_local_backend`, `stop_local_backend` (async, `spawn_blocking`), és kibővített `launch_profile` (async; a helyi ág `spawn_blocking` alatt fut). A `LaunchResult.local` (`kitPath`, `backendSteps`, `injected`, `injectError`) csak a helyi ágon van kitöltve. A böngészős demó mód mindezt hamisított állapottal utánozza, így a felület Tauri nélkül is buildelhető.
  - **Felület:** a profil nézet alatt új „Starless Local – helyi szerver” kártya (`LocalServerCard.tsx`): „Helyi szerver használata indításkor” kapcsoló (alapból ki), írásvédett készletmappa mező „Tallózás…” és „Automatikus” gombokkal, opcionális `ErbiumClient.dll` kapcsoló, állapotjelvények (készlet rendben/hiányos/hiányzik, MongoDB + PID, Reload Backend egészség + PID, XMPP 80), hiányzó elemek felsorolása, „Helyi szerver indítása” / „Leállítás” / „Állapot frissítése” gombok, 3 másodperces állapotfrissítés, minden lépés a naplóban. Indítás után a napló a backend lépéseit és az injektált DLL-eket is mutatja.
  - **Percek/portok:** ugyanazok, mint a B1-nél – MongoDB `127.0.0.1:27017`, Reload HTTP `127.0.0.1:3551`, XMPP + matchmaker `127.0.0.1:80`, Erbium UDP `7777`. A launcher a 13.40-es játékot a felhasználó saját, jogszerűen birtokolt telepítéséből indítja; a készlet és a DLL-ek a repón kívül maradnak.
- **Indoklás:** a felhasználó egy kattintással, PowerShell-ablak és kézi `inject` nélkül indíthassa a helyi szervert és a játékot; a logika a `starless-core`-ban marad, így a CLI és a launcher ugyanazt a kódot futtatja, és a B1 scriptekkel is együttműködik. A nyers `CreateProcessW` + handle-lista teszi lehetővé, hogy a launcherből indított hosszú életű folyamatok ne tartsák nyitva a launcher/hívó csővezetékeit.
- **Teszt (2026.12.20.):**
  - `cargo test -p starless-core`: 43 teszt zöld (köztük a Windows-specifikus `local` tesztek: szolgáltatás-indítás átirányított stdout/stderr-rel és kilépési kóddal, futó folyamat leállítása, készlet-elrendezés és hiánylista, `launch_profile_with_kit` előzetes DLL-ellenőrzés, `LocalStatus`/`LocalSettings` szerializáció); `cargo clippy -p starless-core --all-targets -- -D warnings` tiszta; a launcher crate `cargo clippy --all-targets -- -D warnings` tiszta; `apps/launcher`: `tsc && vite build` sikeres.
  - Élő készlet (`starless-b1`) E2E a CLI-vel, amely ugyanazokat a `local` függvényeket hívja, mint a launcher: csővezetékbe kötött `starless local start --kit-dir …` ~9 mp alatt visszatért (korábban, a `Command::spawn` hibájával elakadt volna), PID-fájlok létrejöttek, a backend `/unknown`-ra `200`-at adott; `b1.cmd stop` leállította a launcher-indította `node` + `mongod` folyamatokat; fordított irányban `b1.cmd start` után a `starless local status` mindkettőt futónak látta, a `starless local stop` a `cmd` fát és a `mongod`-t is leállította, a PID-fájlok eltűntek, a 27017/3551/80 portok bezáródtak; egy további start/stop ciklus is rendben lefutott.
  - **Launcher GUI E2E (2026.12.20.):** a valódi Tauri ablakban (WebView2, debug build) egy ideiglenes, hamis 13.40-es profil-mappával és az élő `starless-b1` készlettel a „Starless Local – helyi szerver” kártya automatikusan felismerte a készletet (`Készlet rendben`), a „Helyi szerver indítása” gombra elindult a MongoDB és a Reload Backend (PID-fájlok, 27017/3551/80 nyitva), az állapotjelvények zöldre váltottak (`Fut`, PID-okkal), a „Helyi szerver használata indításkor” kapcsoló `local.enabled` értékét a `settings.json` elmentette, a „Leállítás” gomb pedig leállította a folyamatokat (PID-fájlok törölve, portok zárva); a próba után a beállításfájl és az ideiglenes profil törölve.
  - **Még nincs tesztelve:** valódi 13.40-es Fortnite-játék elindítása és a DLL-ek injektálása a launcherből (a felhasználónak még nincs 13.40-es buildje).
- **Következmények:** a B2 hátralévő része az élő 13.40-es teszt (launcherből indítás + bejelentkezés + solo meccs). A nyilvános `v0.1.0` telepítő még a B2 előtti állapot; az új funkció a következő launcher-kiadásban lesz. A LAN-többgépes konfiguráció továbbra sem automatizált (a készlet loopbackre van beállítva). A `tools\b1` PID-kezelése a launcherrel közösen használt `run\*.pid` fájlokon alapul, ezért a két út egymás mellett is működik.

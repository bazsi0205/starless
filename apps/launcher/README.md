# Starless Launcher (v0)

A **Starless** közösségi OG Fortnite projekt hivatalos launcherének első, működő változata (**A2 mérföldkő**). **Tauri 2 + Rust** mag, **React 19 + TypeScript + Vite** felület.

> Nem hivatalos projekt. Nem áll kapcsolatban az Epic Games-szel, és nem terjeszt vagy módosít Fortnite játékfájlokat – kizárólag a felhasználó saját, jogszerűen birtokolt telepítését kezeli.

## Mit tud?

- **Profilok:** tetszőleges számú profil (név, Fortnite mappa vagy közvetlenül az exe, extra indítási argumentumok), mentés `%APPDATA%\hu.starless.launcher\settings.json` fájlba.
- **Scan:** a mappa átvizsgálása, a `FortniteClient-Win64-Shipping.exe` megkeresése, a build felismerése a mappanévből (pl. `Fortnite-13.40`).
- **Célverzió-ellenőrzés:** ha a talált build 13.40, zöld jelzés; ha nem, amber figyelmeztetés (de indítható).
- **Indítás / leállítás:** a játék exe indítása a profil argumentumaival, a folyamat figyelése, leállítás, élő napló minden lépésről.
- **Hibakezelés:** magyar nyelvű, emberbarát hibaüzenetek (hiányzó mappa, nem létező exe, már futó példány stb.).
- **Hírek (Starless API):** a fejléc „Hírek” gombja megnyitja a közösségi híreket. Először a Starless API-t kéri (`/api/v1/news` és `/api/v1/meta`), forrásjelvénnyel mutatja, hogy „Starless API” vagy „Helyi tartalom” (ha az API nem érhető el, a Rustba égetett `web/content/news.json`-ra esik vissza). A napló is rögzíti a forrást és a célverziót; „Frissítés” gombbal újratölthető.
- **Starless Local (helyi szerver + automatikus DLL-injektálás):** a B1 készlet (MongoDB + Reload Backend + `dist\` DLL-ek) egy kattintásos kezelése a launcherből – részletek a [Starless Local](#starless-local-b1-készlet--automatikus-dll-injektálás) szakaszban.
- **Böngészős demó:** ha a felületet sima `npm run dev`-del (Tauri nélkül) nyitod meg, a backend helyett demó mód működik, így a UI böngészőben is kipróbálható (a Starless Local kártya ilyenkor hamisított állapotot mutat).

## Követelmények

- Windows 10/11 + **WebView2** (Windows 11-en alapból van; Windows 10-en a Microsoft oldaláról telepíthető)
- **Rust** (rustup, stable) + MSVC Build Tools (Visual Studio C++ workload)
- **Node.js** (a felület buildeléséhez; a projekt Node 26-tal készült és tesztelt)
- A release buildhez Tauri letölti az NSIS és WiX (MSI) csomagolóeszközöket

## Futtatás és build

```powershell
cd apps\launcher
npm install

# fejlesztői mód (Tauri ablak + Vite live reload)
npm run tauri dev

# csak a felület buildelése (TypeScript + Vite)
npm run build

# produkciós build: exe + NSIS + MSI telepítő
npm run tauri build
```

A `npm run tauri build` eredménye:

- `src-tauri\target\release\starless-launcher.exe` – futtatható program
- `src-tauri\target\release\bundle\nsis\Starless_0.1.0_x64-setup.exe` – NSIS telepítő
- `src-tauri\target\release\bundle\msi\Starless_0.1.0_x64_en-US.msi` – MSI csomag

> A release build első alkalommal több percig tart (a Rust függőségek fordítása miatt). Az NSIS/MSI csomagolók letöltéséhez internet kell.

PowerShellen, ha az `npm` szkriptblokkolás miatt nem indul, használd az `npm.cmd`-t.

### Hírek és az API címe

A launcher alapból a `http://127.0.0.1:8080` címen keresi a Starless API-t. Ha az API máshol fut (pl. hosztolt szerver), build előtt állítsd be:

```powershell
$env:VITE_STARLESS_API_URL = "https://api.example.com"
npm run tauri build
```

A Hírek ablak API nélkül is működik: ilyenkor a launcherbe égetett hírkatalógus jelenik meg. Ha a fejlesztés közben élő híreket akarsz látni, indítsd el az API-t a repó gyökeréből: `cargo run -p starless-api`.

### Starless Local (B1 készlet + automatikus DLL-injektálás)

A launcher a profil nézet alatt megjelenő **„Starless Local – helyi szerver”** kártyával a B1 helyi szerver-készletet (MongoDB + Reload Backend + a `dist\` DLL-jei) kezeli – PowerShell-ablak és kézi `inject` nélkül. A készlet összeállítása továbbra is a `tools\b1\b1.cmd setup` dolga; a harmadik féltől származó komponensek a repón kívül, a `starless-b1\` mappában maradnak (bővebben: [`docs/B1-LOKALIS-SZERVER.md`](../../docs/B1-LOKALIS-SZERVER.md), döntés: ADR-014).

**A kártya elemei:**

- **Helyi szerver használata indításkor** – kapcsoló, alapból **kikapcsolva**. Bekapcsolva a profil „Indítás” gombja előbb elindítja a MongoDB-t és a Reload Backendet (ha még nem futnak), majd elindítja a játékot, 2 másodpercet vár, és betölti a DLL-eket `Tellurium.dll` → `Erbium.dll` sorrendben (opcionálisan `ErbiumClient.dll` is). Kikapcsolva az indítás változatlan: csak a játék exe indul.
- **B1 készlet mappa** – alapból automatikus felismerés: a `STARLESS_B1_ROOT` környezeti változó, vagy egy `starless-b1` mappa a repó/launcher melletti (szülő) könyvtárakban. A „Tallózás…” gombbal kézzel is kiválasztható, az „Automatikus” gombbal visszaállítható a felismerés.
- **ErbiumClient.dll injektálása is (opcionális)** – a kliensoldali javítások DLL-jét is betölti; ehhez a `dist\ErbiumClient.dll` megléte kell.
- **Állapotjelvények** (3 másodpercenként frissülnek): készlet rendben / hiányos / hiányzik, MongoDB (27017 + PID), Reload Backend (3551 + `/unknown` egészség + PID), XMPP + matchmaker (80). Hiányzó elemeknél a kártya felsorolja, mi hiányzik.
- **Helyi szerver indítása / Leállítás / Állapot frissítése** – a backend kézi kezelése a játék nélkül is. A „Leállítás” a követett `mongod` és backend folyamatfát állítja le (`taskkill /T /F`), a játékot nem érinti; a játék leállítása a profil „Leállítás” gombja.
- Minden lépés és hiba a launcher **Napló** paneljére is bekerül; indításkor a backend lépései, az injektált DLL-ek és – ha egy DLL betöltése nem sikerült – a hibaüzenet is (a játék ilyenkor futva marad).

**Követelmények:** a `tools\b1\b1.cmd setup` lefutott (készlet a `starless-b1\` mappában), szabad 80/3551/27017-as port és saját, jogszerűen birtokolt 13.40-es Fortnite-telepítés. A beállítások a `%APPDATA%\hu.starless.launcher\settings.json` `local` mezőjében tárolódnak (`enabled`, `kitPath`, `withClient`); a régebbi, `local` nélküli beállításfájlok is betölthetők (minden kikapcsolva).

**Hogyan működik?** A launcher a `starless-core::local` modult hívja, ugyanazt, amit a CLI:

```powershell
# ugyanaz a készlet-kezelés parancssorból (a starless mappából)
cargo run -p starless-cli -- local status --kit-dir ..\starless-b1 --with-client
cargo run -p starless-cli -- local start --kit-dir ..\starless-b1
cargo run -p starless-cli -- local stop --kit-dir ..\starless-b1
```

A launcher a MongoDB-t és a Reload Backendet közvetlenül indítja (`CreateProcessW`, `CREATE_NO_WINDOW`, csak a saját átirányított `stdin`/`stdout`/`stderr` leíróival), a `tools\b1` és a launcher közös `run\mongod.pid`, `run\backend.pid` fájljait és `logs\` naplóit használja. A `backend.pid` a launcherből indítva a `node.exe`, a `b1.cmd start`-nál a burkoló `cmd.exe` PID-jét tartalmazza; a `tools\b1` mindkettőt felismeri, így a `b1.cmd status`/`stop` és a launcher gombjai egymás mellett is működnek. Indítás előtt a launcher ellenőrzi a készlet teljességét, a foglalt portokat és a backend `/unknown` végpontját; hiba esetén magyar üzenetet és a napló utolsó sorait adja.

> **Tesztállapot:** a `starless-core::local` és az injektor unit tesztjei, valamint a `starless local start/status/stop` élő készletes próbái (csővezetékkel, `b1.cmd`-vel váltogatva) zöldek. A launcher valódi Tauri ablakában (WebView2) a kártya élő készlettel is lefutott: automatikus felismerés, állapotjelzés, „Helyi szerver indítása” / „Leállítás”, a kapcsoló mentése – ideiglenes, hamis 13.40-es profil-mappával. Valódi 13.40-es játék launcherből történő indítása és DLL-injektálása még nincs tesztelve (a felhasználó 13.40-es buildjére vár).

### Böngészős demó

```powershell
cd apps\launcher
npm run dev
# a Vite kiírja a címet (jellemzően http://localhost:1420/ vagy http://[::1]:1420/)
```

## Hogyan épül fel?

```
apps/launcher/
├─ src/                      # React + TypeScript felület
│  ├─ App.tsx                # fő elrendezés, állapotok, backend hívások
│  ├─ styles.css             # a launcher saját stílusai (sötét, cián témájú)
│  ├─ components/            # LogPanel, AddProfileDialog, ProfileView, LocalServerCard, NewsPanel, icons
│  └─ lib/                   # types, backend (Tauri invoke + demó mód + API-hírlek), errors
├─ src-tauri/                # külön Cargo workspace (nem tagja a gyökér workspace-nek)
│  ├─ Cargo.toml             # starless-launcher, függőség: starless-core (path)
│  ├─ tauri.conf.json        # ablak, bundle (NSIS/MSI), azonosító: hu.starless.launcher
│  ├─ capabilities/          # Tauri 2 engedélyek (dialog)
│  └─ src/main.rs, lib.rs    # Tauri parancsok (vékony réteg a starless-core fölött)
├─ package.json, vite.config.ts, tsconfig.json
└─ index.html
```

A launcher **minden üzleti logikája** a `crates/starless-core` moduljaiban él: `launcher.rs` (profilok, beállítások mentése, scan, build-felismerés, indítás/leállítás), `news.rs` (hírkatalógus és validáció), `inject.rs` (DLL-injektálás) és `local.rs` (a B1 készlet kezelése, backend indítás/leállítás, indítás injektálással). Így a CLI, az API és a launcher ugyanazokat az adatokat és szabályokat használja. A `src-tauri` szándékosan külön Cargo workspace, mert a Tauri saját release profilt és függőségeket használ; a `starless-core`-t relatív útvonalon éri el.

## Korlátok (v0)

- Nem tölt le és nem módosít játékfájlokat; nem tartalmaz Fortnite-tartalmat.
- **A nyilvános `v0.1.0` telepítő még a Starless Local (B2) funkció előtt készült** – az a kiadás még nem tartalmazza a helyi szerver kártyáját és az automatikus injektálást; ezek a repóban, a következő kiadásra készülnek.
- A Starless Local nem telepít komponenseket: a `starless-b1\` készletet előbb a `tools\b1\b1.cmd setup`-tal kell összeállítani. A készlet egyelőre csak loopbackre (`127.0.0.1`) van beállítva; a LAN-többgépes konfiguráció nem automatikus. Valódi 13.40-es játékkal a launcherből indított injektálás még nincs tesztelve.
- A 13.40-en kívüli buildet figyelmeztetéssel ugyan elindítja, de a projekt célja a 13.40.
- A nyilvános telepítő elérhető a [GitHub Release `v0.1.0`](https://github.com/bazsi0205/starless/releases/tag/v0.1.0) oldaláról (NSIS `.exe`, MSI, `SHA256SUMS.txt`), és a weboldal Letöltés oldala közvetlenül linkeli. A telepítő nincs digitálisan aláírva, ezért a SmartScreen figyelmeztethet.
- A „Leállítás” a folyamat kilövését jelenti (a játék bezárásának kérése nincs finomítva).
- A hírek és a célverzió-metaadatok már az API-ból jönnek (fallback: beépített tartalom); buildek szerkesztése admin felületről még nincs.
- A Hírek ablak egyelőre magyarul jeleníti meg a híreket (az API-katalógus kétnyelvű, a launcher felülete magyar).

## Hibakeresés

- **`cargo` / `npm` nem található:** nyisd meg új PowerShellt, illetve ellenőrizd a Rust (`%USERPROFILE%\.cargo\bin`) és a Node.js (`C:\Program Files\nodejs`) PATH-beállítását.
- **A Tauri ablak üres / nem indul:** ellenőrizd, hogy fut-e a Vite szerver (`npm run dev`), illetve hogy a `devUrl` port (1420) szabad-e.
- **Bundler hiba a végén:** próbáld külön az egyik csomagolót: `npm run tauri build -- --bundles nsis`.
- **A Starless Local kártya „Nincs készlet” / „Készlet hiányos” jelzést mutat:** futtasd a repó gyökeréből a `tools\b1\b1.cmd setup`-ot, vagy a kártyán a „Tallózás…” gombbal válaszd ki a `starless-b1` mappát (illetve állítsd be a `STARLESS_B1_ROOT` környezeti változót, majd indítsd újra a launchert). Ha a készlet még sosem készült el, a `setup` hozza létre a mappát.
- **A Starless Local indítás portütközést jelez:** a 80/3551/27017 portok egyikét más program fogja (pl. IIS a 80-on); szabadítsd fel, vagy állítsd le a launcher kártyáján a helyi szervert, majd próbáld újra. A részletes okokat a `starless-b1\logs\` naplói mutatják.

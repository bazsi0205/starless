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
- **Böngészős demó:** ha a felületet sima `npm run dev`-del (Tauri nélkül) nyitod meg, a backend helyett demó mód működik, így a UI böngészőben is kipróbálható.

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
│  ├─ components/            # LogPanel, AddProfileDialog, ProfileView, NewsPanel, icons
│  └─ lib/                   # types, backend (Tauri invoke + demó mód + API-hírlek), errors
├─ src-tauri/                # külön Cargo workspace (nem tagja a gyökér workspace-nek)
│  ├─ Cargo.toml             # starless-launcher, függőség: starless-core (path)
│  ├─ tauri.conf.json        # ablak, bundle (NSIS/MSI), azonosító: hu.starless.launcher
│  ├─ capabilities/          # Tauri 2 engedélyek (dialog)
│  └─ src/main.rs, lib.rs    # Tauri parancsok (vékony réteg a starless-core fölött)
├─ package.json, vite.config.ts, tsconfig.json
└─ index.html
```

A launcher **minden üzleti logikája** a `crates/starless-core/src/launcher.rs` modulban él (profilok, beállítások mentése, scan, build-felismerés, indítás/leállítás), a hírkatalógus és a validáció pedig a `crates/starless-core/src/news.rs`-ben. Így a CLI, az API és a launcher ugyanazokat az adatokat és szabályokat használja. A `src-tauri` szándékosan külön Cargo workspace, mert a Tauri saját release profilt és függőségeket használ; a `starless-core`-t relatív útvonalon éri el.

## Korlátok (v0)

- Nem tölt le és nem módosít játékfájlokat; nem tartalmaz Fortnite-tartalmat.
- A 13.40-en kívüli buildet figyelmeztetéssel ugyan elindítja, de a projekt célja a 13.40.
- A nyilvános telepítő elérhető a [GitHub Release `v0.1.0`](https://github.com/bazsi0205/starless/releases/tag/v0.1.0) oldaláról (NSIS `.exe`, MSI, `SHA256SUMS.txt`), és a weboldal Letöltés oldala közvetlenül linkeli. A telepítő nincs digitálisan aláírva, ezért a SmartScreen figyelmeztethet.
- A „Leállítás” a folyamat kilövését jelenti (a játék bezárásának kérése nincs finomítva).
- A hírek és a célverzió-metaadatok már az API-ból jönnek (fallback: beépített tartalom); buildek szerkesztése admin felületről még nincs.
- A Hírek ablak egyelőre magyarul jeleníti meg a híreket (az API-katalógus kétnyelvű, a launcher felülete magyar).

## Hibakeresés

- **`cargo` / `npm` nem található:** nyisd meg új PowerShellt, illetve ellenőrizd a Rust (`%USERPROFILE%\.cargo\bin`) és a Node.js (`C:\Program Files\nodejs`) PATH-beállítását.
- **A Tauri ablak üres / nem indul:** ellenőrizd, hogy fut-e a Vite szerver (`npm run dev`), illetve hogy a `devUrl` port (1420) szabad-e.
- **Bundler hiba a végén:** próbáld külön az egyik csomagolót: `npm run tauri build -- --bundles nsis`.

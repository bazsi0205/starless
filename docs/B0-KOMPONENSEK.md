# B0 – Self-hosted 13.40 komponensek összehasonlítása

> Állapot: **kutatás kész; a B útvonal (Erbium + Reload Backend + Tellurium) kiválasztva elsődlegesnek (ADR-011), a helyi szerver-készlet elkészült és backend-oldalról tesztelve (B1, lásd [`B1-LOKALIS-SZERVER.md`](B1-LOKALIS-SZERVER.md))**. Az élő 13.40-es játékteszt a felhasználó saját, jogszerűen birtokolt telepítésével történik.
> Dátum: 2026.12.18. Minden adat a nyilvános forrásokból származik, és a dátum feltüntetésével ellenőrizhető.

## Cél és keretek

A **B szakasz** célja, hogy a Chapter 2 Season 3 (**13.40**, CL 14113327, Unreal Engine 4.25) egy gépen (majd LAN-on) működjön: gameserver + szükség esetén backend és redirect, a Starless launcherből indítva.

Fontos szerepkörök:

| Szerep | Mit tesz? |
|---|---|
| **Gameserver** | A meccs logikája (listen server vagy dedikált szerver). |
| **Backend** | Profil, locker, item shop, barátok, XMPP (partik/csevegés), matchmaking – jellemzően Node.js + MongoDB. |
| **Redirect / SSL bypass** | A játék Epic-végpontokra küldött forgalmát a saját backend felé tereli (natív HTTP hook / DLL injekció). |
| **Launcher** | Indítás, folyamatkezelés, konfiguráció, naplók – nálunk Rust + Tauri 2. |

**Jogi keret:** a Starless nem tölt le és nem terjeszt Fortnite játékfájlokat, kulcsokat vagy Epic-tartalmat. Minden komponens a felhasználó **saját, jogszerűen birtokolt** 13.40-es telepítésével működik. Ezek a közösségi szerverprojektek nem hivatalosak, és az Epic Games EULA-jával/ToS-ával ütközhetnek – a használat saját felelősség, nincs monetizáció (sem VBucks-, sem battle pass-, sem locked tartalom árusítás).

## Gameserverek

| Név | Repo | Licenc | Nyelv | Támogatott verziók | 13.40 | Utolsó push | Megjegyzések |
|---|---|---|---|---|---|---|---|
| **FortExternalServer `season-13`** | `OGFN-Open-sourceing/FortExternalServer` | **MIT** | C++ (CMake / MSVC / MinGW) | `season-13`: **13.40, CL 14113327**, Windows + macOS; `season-3`: 3.6 | ✅ pontosan a célverzió | 2026-11-22 (main; `season-13` aktív) | Önálló `.exe` a build mappájában, saját listen server; nincs backend/redirect igény a leírás szerint; botok és főellenségek (a koordináták még helyettesítők); **nincs kész release bináris**, forrásból kell buildelni – VS 2022 Build Tools `v143` override-dal a build **sikeresen lefutott** (lásd lent). |
| **Erbium** | `plooshi/Erbium` | **GPL-3.0** | C++ | 3.4–19.40 (részleges: 1.7.2–3.3, 20.00–30.00) | ✅ tartományban | 2026-11-01 | Univerzális gameserver, headeres konfiguráció (`Configuration.h`); backend + redirect kell mellé. |
| **Project Reboot 3.0** | `Milxnor/Project-Reboot-3.0` | **BSD-3-Clause** | C++ | S3–S15 (S16–S19 kísérleti) | ✅ tartományban | 2026-10-01 | Univerzális gameserver; a külön Reboot Launcher (Flutter/CLI) licenc nélküli, ezért azt nem terjesztjük; tartalék jelölt. |

## Backendek

| Név | Repo | Licenc | Stack | Utolsó push | Megjegyzések |
|---|---|---|---|---|---|
| **Reload Backend** | `Project-Reload/Reload-Backend` | **BSD-3-Clause** (LICENSE fájl) | Node.js + MongoDB | 2026-01-23 | Lawin-alapú, karbantartottabb fork: locker, shop, barátok, XMPP, matchmaking, több gameserver, webes felület; a Discord bot kikapcsolható (`bUseDiscordBot: false`). A Caldera service a újabb buildekhez kell (27.11-en tesztelt) – 13.40-hez nem releváns. |
| **LawinServerV2** | `Lawin0129/LawinServerV2` | **GPL-3.0** | Node.js + MongoDB | 2024-11-25 | Eredeti, stabil backend: fiókrendszer, XMPP, partik (3.5–14.50), locker, shop, barátok; Discord bot token kell a fiókkezeléshez. Régebbi, de jó viszonyítási alap. |
| **Nexa** | `andr1ww/Nexa` | ❌ **nincs licenc** | TypeScript + Bun | 2026-02-21 | „Minden verzió” ígéret, de WIP (MCP még todo). Licenc nélkül nem terjeszthető → **nem választjuk**. |

## Redirect / SSL bypass

| Név | Repo | Licenc | Működés | Utolsó push | Megjegyzések |
|---|---|---|---|---|---|
| **Tellurium** | `plooshi/Tellurium` | **BSD-3-Clause** | Natív UE HTTP redirect/SSL bypass; `Options.h`: Backend URL, UrlSet (Hybrid/Dev/All) | 2026-02-17 | A Starfall utódja, karbantartott; elsődleges redirect jelölt backend-es útvonalhoz. |
| **Sinum** | `projectnovafn/Sinum` | **MIT** (LICENSE szöveg) | DLL injekció (Windows), Android, iOS, Xbox | 2026-02-06 | Többplatformos, Project Nova; Windows támogatás adott. |
| **Cobalt** | `Milxnor/Cobalt` | **BSD-3-Clause** | Univerzális SSL bypass | 2025-04-20 | Régebbi alternatíva; nem elsődleges. |
| **Paradise** | `andr1ww/Paradise` | ❌ **nincs licenc** | SSL bypass/redirect 1.7.2–latest | 2025-11-27 | Licenc nélkül nem terjeszthető → **nem választjuk**. |

## Választás (ADR-009, sorrend módosítva: ADR-011)

1. **Elsődleges út (ADR-011): Erbium + Reload Backend + Tellurium.**
   - A felhasználó a teljesebb, backend-élményt adó B útvonalat választotta elsődlegesnek.
   - Érettebb gameserver (támogatás 3.4–19.40), aktívabb backend fork (Reload Backend, BSD-3), karbantartott redirect (Tellurium, BSD-3).
   - Több komponens: Node.js + MongoDB, Discord bot helyett saját fióklétrehozó segédszkript, portok, redirect beállítás; a helyi készlet (Node 22 LTS + MongoDB 6.0.28 + buildelt DLL-ek) már áll és backend-oldalról tesztelt – a 13.40-es játékbuilddel való élő teszt még hátra van.
   - Az Erbium **GPL-3.0**: külön folyamatként betöltve nem terjed ki a saját Rust kódunkra, de terjesztés esetén a forrást, a licencet és az esetleges módosításokat biztosítani/jelezni kell.
2. **Tartalék solo/LAN útvonal (ADR-009): FortExternalServer `season-13`.**
   - Pontosan a 13.40-es buildet (CL 14113327) célozza, Windows és macOS támogatással.
   - **MIT licenc**, nincs backend/MongoDB/redirect függőség, egyetlen exe + build mappa – a legkevesebb mozgó alkatrész.
   - A `season-13` forrásból lefordítva (VS 2022 Build Tools `v143` override, 331 264 byte-os exe); kockázatok: fiatal projekt, nincs kész release bináris, a bot-/boss-koordináták helyettesítők, és még nincs élő 13.40-es teszt mögötte.
3. **Másodlagos tartalék:** Project Reboot 3.0 (BSD-3) + backend + redirect, ha az elsődleges út 13.40-en nem válik be.

**Elkerüljük:** a licenc nélküli Nexa és Paradise komponenseket, valamint bármilyen előre csomagolt, jogtalanul terjesztett játékbuildet.

## Licenc-összefoglaló terjesztéshez

| Licenc | Komponensek | Kötelezettség |
|---|---|---|
| MIT | FortExternalServer, Sinum | Licenc és copyright szöveg megőrzése. |
| BSD-3-Clause | Reload Backend, Tellurium, Project Reboot, Cobalt | Licenc + copyright megőrzése; a szerző nevének támogatóként való említése tilos. |
| GPL-3.0 | Erbium, LawinServerV2 | Forrás és licenc biztosítása a terjesztett változathoz; módosítás jelzése. Külön folyamatként hívva nem „fertőzi” a saját Rust kódot. |
| Nincs licenc | Nexa, Paradise | Nem másolható/terjeszthető. |

## B0 fordítási ellenőrzés (2026.12.18.)

A `FortExternalServer` `season-13` ágát ideiglenes mappába klónozva, a meglévő **Visual Studio Build Tools 2022**-vel (`v143` toolset override-dal, VS 2026 `v145` nélkül) sikeresen lefordítottuk:

```powershell
git clone --depth 1 --branch season-13 https://github.com/OGFN-Open-sourceing/FortExternalServer.git
msbuild FortExternalServer.sln /p:Configuration=Release /p:Platform=x64 /p:FortExternalServerToolset=v143
# Eredmény: Binaries\Win64\FortExternalServer.exe (331 264 byte)
```

- Csak nem használt paraméter figyelmeztetések voltak, hiba nem; a bináris nem kerül be a Starless repóba (a forrás és a licenc az upstream repóban van).
- Ez **build-ellenőrzés**, nem játékfuttatás: a 13.40-es klienssel való futtatás a tartalék útvonalon is hátra van.

## B1 helyi szerver-készlet (2026.12.18.)

Az elsődleges B útvonal komponenseit a repón kívüli `starless-b1\` mappába állítottuk össze; a részletes magyar útmutató: [`B1-LOKALIS-SZERVER.md`](B1-LOKALIS-SZERVER.md). A repóba csak a saját vezérlő scriptek (`tools\b1\`) és a dokumentáció került.

| Komponens | Verzió / commit | Állapot |
|---|---|---|
| Erbium | `plooshi/Erbium` @ `f59521d` (2026-11-01), GPL-3.0 | `Erbium.dll` (1 344 512 B) és `ErbiumClient.dll` (92 160 B) lefordítva VS 2022 Build Tools `v143`-mal (Release x64) |
| Tellurium | `plooshi/Tellurium` @ `8750678` (2026-02-16), BSD-3-Clause | `Tellurium.dll` (16 384 B) lefordítva; alapbeállítás: `URLSet=Default`, `Backend=http://127.0.0.1:3551` |
| Reload Backend | `Project-Reload/Reload-Backend` @ `a0a35e7` (2026-01-23), BSD-3-Clause | `npm install` kész (hordozható Node.js 22.24.0 LTS futtatja); konfig: 3551/80/7777, MongoDB 6.0.28, Discord bot és Reboot-fiókok ki |
| MongoDB | Community 6.0.28 portable | `127.0.0.1:27017`, adatbázis: `Reload` |

- **Backend-teszt (13.40 build nélkül):** `/unknown` → 200; OAuth `password` grant → 200 (`access_token`, `refresh_token`), `/account/api/oauth/verify` → 200; rossz jelszó → 400; `client_credentials` → 200; `create-account` létrehozza a user + 12 profil + friends + userstats dokumentumot. A próbafiókot a teszt után töröltük.
- **Műveletek:** `setup`, `build`, `start`, `stop`, `restart`, `status`, `create-account` – csővezetékbe kötött kimenettel is azonnal visszatérnek (a háttérfolyamatokat WMI-vel, a hívó csővezetékétől függetlenül indítjuk).
- **Miért Node 22:** a Reload által használt `buffer-equal-constant-time` `SlowBuffer`-t használ, ami a rendszer Node 26-jában már nincs; Node 22 LTS-sel fut.
- **DLL-injektálás (2026.12.20., ADR-013):** a saját Rust injektor (`starless-core` `inject` + `starless inject` CLI) teszt-folyamattal igazolva: 3 DLL (köztük ékezetes útvonalról) betöltve, `DllMain`-ok lefutottak; `DLL_PROCESS_ATTACH`-ra `FALSE`-t adó DLL hibaként elutasítva; hiányzó DLL előbb elutasítva, mint hogy bármi betöltődne; több azonos nevű folyamatnál `--pid` bekérése; `--wait`/`--delay` működik.
- **Még nincs kész:** a DLL-ek betöltése a 13.40-es Fortnite-ba és az élő 13.40-es játékteszt (Erbium UDP 7777, bejelentkezés, solo meccs).

## B1 tesztterv (saját 13.40 builddel)

1. **Előkészítés:** saját, jogszerűen birtokolt 13.40 (CL 14113327) Windows-telepítés egy külön mappában; a launcher profil ezt a mappát kapja meg.
2. **Elsődleges út – Erbium + Reload + Tellurium:** a `starless-b1\dist\` DLL-jeinek (Erbium.dll, Tellurium.dll, opcionálisan ErbiumClient.dll) betöltése a Fortnite folyamatába a `starless inject` CLI-vel (`--kit-dir ..\starless-b1\dist`); a helyi backend indítása (`tools\b1\b1.cmd start`), fiók (`create-account`), bejelentkezés, Erbium ImGui (solo / „Start Bus Early”, 7777 UDP), locker/shop, majd solo meccs végigjátszása.
3. **Tartalék út – FortExternalServer:** `FortExternalServer.exe` a build gyökerébe, `Configuration.h` (`Playlist_DefaultSolo`, `MapToLoad`, `Port`), solo meccs és LAN csatlakozás egy második gépről – csak akkor, ha az elsődleges út 13.40-en nem működik.
4. **Rögzítés:** melyik útvonal működik stabilan 13.40-en, milyen portokon, milyen indítási argumentumokkal és DLL-betöltési sorrenddel; hibák és megoldásaik a B1 dokumentumba.
5. **Launcher (B2):** a nyertes útvonalhoz „Starless Local” profil, folyamatkezelés Rustból, konfiggenerálás, egészségellenőrzés és leállítás.

## Nyitott kérdések

- Van-e a felhasználónak saját, jogszerűen birtokolt 13.40-es Windows-telepítése? (A B1 élő teszt előfeltétele.)
- ~~Hogyan töltjük be a DLL-eket az első teszthez?~~ → Eldöntve (ADR-013): saját Rust injektor a `starless-core`-ban + `starless inject` CLI (`LoadLibraryW` + `CreateRemoteThread`, Tellurium → Erbium, opcionálisan ErbiumClient); a launcherbe építés a B2 feladata. 13.40-es játékkal még nem tesztelt.
- A `FortExternalServer.exe` fordítása kész (tartalék); a tényleges futtatás a 13.40-es klienssel hátra van.

## Források (ellenőrizve: 2026-12-18.)

- FortExternalServer: https://github.com/OGFN-Open-sourceing/FortExternalServer (`season-13` ág, README, `Source/Server/Public/Configuration.h`)
- Erbium: https://github.com/plooshi/Erbium
- Project Reboot 3.0: https://github.com/Milxnor/Project-Reboot-3.0
- Reload Backend: https://github.com/Project-Reload/Reload-Backend
- LawinServerV2: https://github.com/Lawin0129/LawinServerV2
- Nexa: https://github.com/andr1ww/Nexa
- Tellurium: https://github.com/plooshi/Tellurium
- Sinum: https://github.com/projectnovafn/Sinum
- Cobalt: https://github.com/Milxnor/Cobalt
- Paradise: https://github.com/andr1ww/Paradise

> A licenceket a GitHub API és a repók LICENSE fájljai alapján rögzítettük; terjesztés előtt a kiválasztott komponensek aktuális licencét még egyszer ellenőrizni kell.

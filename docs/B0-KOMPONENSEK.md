# B0 – Self-hosted 13.40 komponensek összehasonlítása

> Állapot: **kutatás kész**, az élő 13.40-es kipróbálás a felhasználó saját, jogszerűen birtokolt telepítésével történik a B1-ben.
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

## Elsődleges választás (ADR-009)

1. **B1 első mérföldköve (solo + LAN, egy gépen): FortExternalServer `season-13`.**
   - Pontosan a 13.40-es buildet (CL 14113327) célozza, Windows és macOS támogatással.
   - **MIT licenc**, nincs backend/MongoDB/redirect függőség, egyetlen exe + build mappa – a legkevesebb mozgó alkatrész a launcher integrációhoz.
   - Kockázatok: fiatal projekt (10 csillag, 2 fork, 0 release), nincs kész bináris (buildelni kell), a bot-/boss-koordináták helyettesítők, a memóriamódosító technika miatt az antivírus jelezhet, és még nincs élő 13.40-es teszt mögötte.
2. **B1 második útvonala / B2 (teljes backend-élmény): Erbium + Reload Backend + Tellurium.**
   - Érettebb gameserver (S19-ig), aktívabb backend fork (BSD-3), karbantartott redirect (BSD-3).
   - Több komponens: Node.js + MongoDB + Discord bot konfiguráció, portok, redirect beállítás; 13.40-en külön tesztelendő.
   - Az Erbium **GPL-3.0**: külön folyamatként hívva nem terjed ki a saját Rust kódunkra, de a vele együtt terjesztett változat forrását és licencét biztosítani kell, és a módosításokat jelezni kell.
3. **Tartalék:** Project Reboot 3.0 (BSD-3) + backend + redirect, ha a fentiek 13.40-en nem válnak be.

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
- Ez **build-ellenőrzés**, nem játékfuttatás: a 13.40-es klienssel való futtatás a B1 első lépése.

## B1 tesztterv (saját 13.40 builddel)

1. **Előkészítés:** saját, jogszerűen birtokolt 13.40 (CL 14113327) Windows-telepítés egy külön mappában; a launcher profil ezt a mappát kapja meg.
2. **FortExternalServer:** `season-13` ág lefordítása (VS 2022 `v143` override-dal vagy VS 2026 / CMake), `FortExternalServer.exe` a build gyökerébe, `Configuration.h` beállításai (`Playlist_DefaultSolo`, `MapToLoad`, `Port`, botok/bossok), majd solo meccs végigjátszása és LAN csatlakozás egy második gépről.
3. **Erbium + Reload + Tellurium:** Node.js + MongoDB, `install_packages.bat`, `Config/config.json` (Discord bot kikapcsolása vagy saját token), Tellurium `Backend` URL és `UrlSet`, portütközések ellenőrzése, fiók létrehozása, locker/shop, partik, meccs.
4. **Rögzítés:** melyik útvonal működik stabilan 13.40-en, milyen portokon, milyen indítási argumentumokkal; hibák és megoldásaik a B1 dokumentumba.
5. **Launcher (B2):** a nyertes útvonalhoz „Starless Local” profil, folyamatkezelés Rustból, konfiggenerálás, egészségellenőrzés és leállítás.

## Nyitott kérdések

- Van-e a felhasználónak saját, jogszerűen birtokolt 13.40-es Windows-telepítése? (A B1 előfeltétele.)
- Melyik irányt preferáljuk először: a legegyszerűbb solo/LAN utat (FortExternalServer), vagy rögtön a teljes backend-élményt (Erbium + Reload + Tellurium)?
- A `FortExternalServer.exe` fordítása kész; hátra van a tényleges futtatás a 13.40-es klienssel (B1).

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

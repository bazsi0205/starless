# Starless – Projektdefiníció

> Állapot: élő dokumentum · Verzió: 1.0 (2026.12.15.) · Fázis: A0 – alapozás

## 1. Alapadatok

| Mező | Érték |
|---|---|
| **Projektnév** | Starless |
| **Típus** | Közösségi, nem hivatalos OG Fortnite (OGFN) projekt |
| **Célverzió** | Chapter 2 Season 3 – build **13.40** (CL 14113327, Unreal Engine 4.25) |
| **Stratégia** | A → B → C (saját eszközök → self-hosted → hosted) |
| **Stack** | Rust-first |
| **Státusz** | A0 – alapozás (2026. december) |

## 2. Vízió

A Starless a Chapter 2 Season 3 (13.40) hangulatát hozza vissza modern, megbízható eszközökkel. Célunk, hogy a játékosok a saját, jogszerűen birtokolt 13.40-es telepítésüket egy letisztult launcherből indíthassák – először helyi szerveren, később egy általunk üzemeltetett hosted élményen. Mindezt Rust alapú eszközökkel, nyílt forrású komponensekre építve, átláthatóan és a jogi kereteket tiszteletben tartva építjük. A név a csillagtalan égre utal: régi emlékek, új fény.

## 3. Miért épp 13.40?

- **Vízözön szezon:** a térkép nagy részét elöntötte a víz; a 13.30-as frissítéssel (`Joy Ride`) megérkeztek a járművek is.
- **Támogatott ökoszisztéma:** az Erbium (S3–S29) és a Reboot (S3–S19) egyaránt támogatja; a FortExternalServer `season-13` ága kifejezetten a 13.40-et (CL 14113327, UE 4.25) célozza, Windows és macOS platformon, botokkal és főellenségekkel.
- **Utolsó macOS build:** a 13.40 volt az utolsó Fortnite-verzió, amelyet az Epic macOS-re kiadott – így a macOS játékosok is szóba jöhetnek.
- **Rétegbeli lehetőség:** a jelenlegi hosted projektek jellemzően C2S2, C2S4, C2S7 vagy C1 szezonokra fókuszálnak; a C2S3-on nincs domináns hosted projekt.

> A komponensek támogatottságát a B0 fázisban, a kiválasztás pillanatában újra ellenőrizzük.

## 4. Élmény és célcsoport

| Szakasz | Kinek szól? | Mit kap? |
|---|---|---|
| A | A csapat és a korai követők | Weboldal, launcher, saját API/CLI, dokumentáció |
| B | Barátok, zárt tesztelők (3–10 fő) | Egy kattintásos, helyi 13.40-es többjátékos élmény |
| C | Nyilvános közösség | Hosted 13.40 szerver, fiókokkal, statisztikákkal, közösségi funkciókkal |

## 5. Hatókör

**Mit vállalunk?**
- Saját launcher, weboldal, API és CLI Rust-first szemlélettel.
- 13.40-es build felismerése, kezelése és indítása.
- Nyílt forrású komponensek integrálása és dokumentálása.
- Átlátható, nem hivatalos működés, saját márkanév alatt.

**Mit NEM vállalunk?**
- Fortnite játékfájlok terjesztése vagy értékesítése.
- Epic-tartalom (VBucks, battle pass, full locker) árulása.
- A hivatalos Fortnite-tal való összetéveszthetőség.
- Saját gameserver újraírása nulláról a projekt elején (ezt a C szakasz végére, illetve nyílt forrású contribokra halasztjuk).

## 6. Alapelvek

1. **Jogszerűség és átláthatóság** – nincs fájlmegosztás, nincs Epic-tartalom árulása, egyértelmű disclaimer.
2. **A → B → C** – minden szakasz önmagában is értékes és bemutatható.
3. **Rust-first** – ott Rust, ahol az a jó választás; a böngészős UI TypeScript, a meglévő gameserver/redirect komponensek C++/C# ökoszisztémából jönnek.
4. **Ne találjuk fel újra a kereket** – nyílt forrású komponensek licencének tiszteletével, credits-szel.
5. **Kis, látványos mérföldkövek** – hetente legyen valami működő és bemutatható.
6. **Dokumentálás magyarul és angolul** – a tudás legyen átadható.

## 7. Arculat (kezdő ötletek)

- **Név:** Starless
- **Hangulat:** csillagtalan éjszakai ég, mélykék/fekete alap, vízcián akcentus, letisztult tipográfia.
- **Logó:** később, a weboldal v0-val együtt (pl. napfogyatkozás / csillag nélküli ég motívum).
- **Domain:** ötletek: `starless.gg`, `starless.dev`, `starlessfn.com` (majd elérhetőség szerint).

## 8. Siker kritériumok

- **A szakasz kész:** van éles weboldal, működő launcher v0, saját Rust API és CLI, valamint dokumentált célverzió-kezelés.
- **B szakasz kész:** a launcherből egy kattintással indul egy 13.40-es többjátékos meccs, és legalább 3 külső tesztelő játszott vele.
- **C szakasz első mérföldkő:** zárt alfa 10–50 játékossal, 1 szezonnal, 1 móddal, 1 régióban, stabil uptime-tal.

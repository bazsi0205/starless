# B1 – Starless helyi 13.40 szerver (Erbium + Reload Backend + Tellurium)

> **Állapot:** a helyi szerver-készlet elkészült, és backend-oldalról végig teszteltük (2026.12.18.). A **DLL-injektálás** is elkészült: a `starless inject` CLI a saját Rust core injektorával tölti be a DLL-eket (ADR-013), teszt-folyamattal igazolva (2026.12.20.), 13.40-es játékkal még nem. A **Starless Launcher** „Starless Local” kártyája (B2) a készletet és az injektálást is egy gombbal kezeli (ADR-014). Az élő 13.40-es próba hátra van: ahhoz a felhasználó saját, jogszerűen birtokolt 13.40-es Fortnite-telepítése kell.
> **Döntés:** a B útvonal elsődleges (ADR-011): **Erbium + Reload Backend + Tellurium**. A FortExternalServer `season-13` a tartalék solo/LAN út.

Ez az útmutató kezdőknek is végigvezet mindenen: mit tesz melyik komponens, hogyan kell felállítani és indítani, hogyan kell fiókot létrehozni, mi működik már most, és mi következik a 13.40-es játékbuilddel.

---

## 1. Mi ez a négy komponens?

| Szerep | Komponens | Mit csinál? | Licenc |
|---|---|---|---|
| **Gameserver** | **Erbium** (`plooshi/Erbium`) | A meccs logikája a Fortnite folyamatán belül; ImGui ablakot nyit, a szerver a 7777-es UDP porton fut (`Playlist_DefaultSolo`). | GPL-3.0 |
| **Kliens-oldali javítások** | **ErbiumClient** (az Erbium repóban) | Választható társ-DLL: F3 „edit on release”, F4 „pre-edit” kikapcsolás, Iris/engine javítások. | GPL-3.0 |
| **Backend** | **Reload Backend** (`Project-Reload/Reload-Backend`) | Fiókok, bejelentkezés (OAuth), profilok, locker, item shop, barátok, XMPP (partik/csevegés), matchmaking. Node.js + MongoDB. | BSD-3-Clause |
| **Redirect / SSL bypass** | **Tellurium** (`plooshi/Tellurium`) | A Fortnite Epic-végpontokra menő HTTP(S) kéréseit a saját backendünkre (`http://127.0.0.1:3551`) tereli. | BSD-3-Clause |
| **Adatbázis** | **MongoDB Community 6.0.28** (hordozható) | A Reload Backend adattára. Nem kell külön telepíteni, a készlet saját példányt használ. | SSPL-1.0 |

Ezen felül a backend futtatásához **Node.js 22.24.0 LTS** hordozható példányát is a készlet tölti le (a rendszeren lévő Node.js 26 nem jó, lásd a „Miért ezek a verziók?” részt).

**Fontos:** sem a komponensek forrása, sem a binárisaik nem kerülnek a Starless repóba. A `starless-b1\` mappa a repón **kívül**, a mellette lévő mappában jön létre (alapból `C:\Users\Admin\Downloads\Új mappa\starless-b1\`), és a `tools\b1\` scriptek kizárólag ezt a mappát állítják össze. Minden komponens az upstream szerzőktől, a saját licencével érkezik.

## 2. Mi kell hozzá?

- **Windows 10/11 (x64)**
- **Git** (a `setup` klónozza a komponenseket)
- **Visual Studio Build Tools 2022** a „Desktop development with C++” munkaterheléssel (MSBuild; a `docs/SETUP.md` már leírja a telepítést)
- **Szabad portok:** 80 (XMPP + matchmaker), 3551 (Reload HTTP), 27017 (MongoDB), UDP 7777 (Erbium gameserver)
- Körülbelül **2,5 GB szabad hely** (MongoDB zip ~515 MB, Node.js zip ~34 MB, `node_modules`, build kimenetek, adatbázis)
- **Nem kell** külön telepített Node.js vagy MongoDB, és **nem kell Discord bot token** sem.

A `tools\b1\b1.cmd` bármilyen PowerShell execution policy mellett működik (a `powershell.exe`-t csak a saját folyamatára kér `-ExecutionPolicy Bypass`-t). Ha közvetlenül a `.ps1`-t futtatnád, és a rendszer tiltja, használd a `b1.cmd`-t vagy ezt:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools\b1\starless-b1.ps1 status
```

## 3. Gyors indítás

A repó gyökeréből (a `starless` mappából):

```powershell
# 1) Első alkalom: klónozás, letöltés, npm install, C++ build, konfigurálás
tools\b1\b1.cmd setup

# 2) MongoDB + Reload Backend indítása
tools\b1\b1.cmd start

# 3) Állapot ellenőrzése
tools\b1\b1.cmd status

# 4) Saját fiók létrehozása (e-mail, játékbeli név, jelszó)
tools\b1\b1.cmd create-account

# 5) Leállítás
tools\b1\b1.cmd stop
```

A készlet indítása (és a fiók létrehozása) után a saját 13.40-es játékba a DLL-eket a `starless` CLI-vel lehet betölteni – lásd a [11. pontot](#11-mi-következik-élő-1340-es-teszt). A készlet launcher nélkül, a `starless` mappából a CLI-vel is indítható:

```powershell
cargo run -p starless-cli -- local start --kit-dir ..\starless-b1
cargo run -p starless-cli -- local status --kit-dir ..\starless-b1 --with-client
cargo run -p starless-cli -- local stop --kit-dir ..\starless-b1
```

A launcherből ugyanez a „Starless Local” kártyán érhető el – lásd a [10. pontot](#10-starless-local-a-launcherből-és-a-cli-ból-b2).

További parancsok:

| Parancs | Mit tesz? |
|---|---|
| `tools\b1\b1.cmd restart` | `stop` + `start` |
| `tools\b1\b1.cmd build` | Erbium és Tellurium újrafordítása (Release x64), majd a DLL-ek másolása a `starless-b1\dist\` mappába |
| `tools\b1\b1.cmd setup -SkipBuild` | Setup a C++ build kihagyásával |
| `tools\b1\b1.cmd help` | Súgó |

Minden parancs elfogadja a `-B1Root <mappa>` opciót (vagy a `STARLESS_B1_ROOT` környezeti változót), ha nem a `starless` melletti `starless-b1` mappát használnád.

### Mit tesz a `setup` pontosan?

1. A `starless-b1\components\` alá klónozza azokat a verziókat, amelyeket együtt teszteltünk (a pontos commitok a `starless-b1\components\VERSIONS.txt` fájlba is kiíródnak):

   | Komponens | Commit | Dátum |
   |---|---|---|
   | Erbium | `f59521d` | 2026-11-01 |
   | Tellurium | `8750678` | 2026-02-16 |
   | Reload Backend | `a0a35e7` | 2026-01-23 |

2. Letölti a **MongoDB 6.0.28** hordozható Windows zipjét a `starless-b1\components\mongodb\` alá.
3. Letölti a **Node.js 22.24.0 LTS** hordozható Windows zipjét a `starless-b1\components\node22\` alá.
4. A Reload Backendben lefuttatja az `npm install`-t (a hordozható Node 22 `npm.cmd`-jével).
5. A `Config\config.json`-t idempotensen a helyi, Discord nélküli üzemre állítja (lásd a 4. pontot).
6. MSBuild-del, `Release|x64` konfigurációban lefordítja az Erbium és a Tellurium solutiont, majd a kész DLL-eket a `starless-b1\dist\` mappába másolja:
   - `Erbium.dll` (1 344 512 byte)
   - `ErbiumClient.dll` (92 160 byte)
   - `Tellurium.dll` (16 384 byte)
7. Kiírja a verziókat a `starless-b1\components\VERSIONS.txt` fájlba.

## 4. Mappaszerkezet és konfiguráció

```
starless\                         # git repó – csak a saját scriptek és a dokumentáció
├─ tools\b1\
│  ├─ b1.cmd                      # Windows wrapper (ezt hívd)
│  ├─ starless-b1.ps1             # a fő kontroller script
│  ├─ common.ps1                  # közös függvények
│  └─ reload-create-account.js    # fióklétrehozó segédszkript a Reload Backendhez
└─ docs\B1-LOKALIS-SZERVER.md     # ez az útmutató

starless-b1\                      # NEM része a repónak, a setup hozza létre
├─ components\
│  ├─ erbium\                     # plooshi/Erbium @ f59521d (GPL-3.0)
│  ├─ tellurium\                  # plooshi/Tellurium @ 8750678 (BSD-3-Clause)
│  ├─ reload-backend\             # Project-Reload/Reload-Backend @ a0a35e7 (BSD-3-Clause)
│  ├─ mongodb\                    # MongoDB 6.0.28 portable
│  ├─ node22\                     # Node.js 22.24.0 LTS portable
│  └─ VERSIONS.txt
├─ dist\                          # Erbium.dll, ErbiumClient.dll, Tellurium.dll
├─ data\mongodb\                  # a MongoDB adatbázis fájljai
├─ logs\                          # backend.out.log, backend.err.log, mongod.log, build-*.log
└─ run\                           # PID fájlok + backend-launch.cmd (generált indító)
```

### Portok és címek

| Szolgáltatás | Cím | Ki figyel? |
|---|---|---|
| MongoDB | `127.0.0.1:27017` | `mongod.exe` (hordozható) |
| Reload Backend HTTP API (OAuth, profilok, shop, MCP…) | `http://127.0.0.1:3551` | `node.exe` (hordozható Node 22) |
| XMPP + matchmaker WebSocket | `127.0.0.1:80` (`ws://127.0.0.1:80`) | ugyanaz a Node folyamat |
| Erbium gameserver | UDP `7777` (`playlist_defaultsolo`) | `Erbium.dll` a Fortnite folyamatán belül (a játék elindítása és a DLL betöltése után) |
| Tellurium | – | a Fortnite-ba betöltött DLL; a kéréseket a `http://127.0.0.1:3551` címre irányítja |

### Mit állít be a script a Reload Backend `Config\config.json`-jában?

| Kulcs | Érték | Miért? |
|---|---|---|
| `port` | `3551` | A backend HTTP portja (Tellurium `Backend` URL is ez). |
| `matchmakerIP` | `"127.0.0.1:80"` | A matchmaker/XMPP WebSocket a 80-as porton érhető el. |
| `gameServerIP` | `["127.0.0.1:7777:playlist_defaultsolo"]` | Az Erbium gameserver a 7777-es UDP porton, solo playlisttel. |
| `mongodb.database` | `"mongodb://127.0.0.1:27017/Reload"` | A hordozható MongoDB helyi példánya. |
| `discord.bUseDiscordBot` | `false`, `bot_token: ""` | Nincs Discord bot; a fiókokat a `create-account` készíti. |
| `bEnableRebootUser` | `false` | Kikapcsolja a `@projectreboot.dev` fiókok automatikus létrehozását bejelentkezéskor (nem akarunk „ingyen” fiókokat). |
| `chat.EnableGlobalChat` | `false` | Nincs globális chat. |
| `Website.bUseWebsite` | `false` | A Reload saját weboldala nem szükséges. |
| `bEnableHTTPS` | `false` | Helyi, sima HTTP (a Tellurium `http://127.0.0.1:3551`-et használ). |
| `bEnableCalderaService` | `false` | A Caldera service az újabb (27.11+ körüli) buildekhez kell, a 13.40-hez nem. |
| `bUseAutoRotate` | `false` | Nincs automatikus playlist-váltás. |
| `bEnableAutoBackendRestart` | `false` | A backend ne indítsa újra magát. |
| `bEnableDebugLogs` | `false` | Kevesebb zaj a naplóban. |

A konfiguráció felülírása szándékos és idempotens: az `setup` minden futásakor ezekre az értékekre állítja a kulcsokat (a többi kulcsot megtartja). **Ha LAN-ról szeretnél játszani**, a `setup` újrafuttatása visszaállítja a loopback értékeket, ezért a LAN-beállítást a `setup` után kézzel kell átírni (lásd a 8. pontot).

### Erbium és Tellurium beállítások

- **Erbium** – `starless-b1\components\erbium\Erbium\Erbium\Public\Configuration.h` (alapértelmezések, nem módosítottuk):
  `Playlist = Playlist_DefaultSolo`, `Port = 7777`, `bGUI = true`, `bEnableIris = true`, `bEnableCheats = true`, `MaxTickRate = 30`, `bLateGame = false`, stb. Ha módosítod, a `tools\b1\b1.cmd build` újrafordítja és a `dist\`-be másolja.
- **Tellurium** – `starless-b1\components\tellurium\Tellurium\Options.h` (alapértelmezések, nem módosítottuk):
  `URLSet = Default` (privát szerverekhez), `Backend = L"http://127.0.0.1:3551"`, `Console = false`, `bHasPushWidget = false`, `ManualMapping = false`. Ha más backendcímet vagy `Hybrid`/`Dev`/`All` módot akarsz, itt kell átírni, majd `build`.

## 5. Fiók létrehozása

A Reload Backend alapból Discord boton keresztül hozna létre fiókot, de nálunk a bot ki van kapcsolva. Helyette a saját segédszkriptünk közvetlenül a backend saját `registerUser` függvényét hívja meg a MongoDB adatbázison:

```powershell
# Kérdés-válasz mód (jelszó bekérése maszkolva)
tools\b1\b1.cmd create-account

# Vagy egy sorban (a jelszó így a parancselőzménybe kerül – csak helyi gépen!)
tools\b1\b1.cmd create-account -Email te@example.com -Username JatekosNev -Password "ValamiJoJelszo1"
```

Szabályok (a Reload validációja szerint): érvényes e-mail-cím, felhasználónév 3–24 karakter, jelszó legalább 4 karakter. A szkript kiírja az eredményt (pl. `Successfully created an account with the username **JatekosNev**`), és valóban létrehozza a függőségeket is: a felhasználót (bcrypt-tel hashelt jelszó), a 12 alapértelmezett profilt, a barátlistát és a statisztika-dokumentumot. A jelszót a `STARLESS_ACCOUNT_PASSWORD` környezeti változón keresztül adja át a segédszkriptnek, így az nem látszik a Node folyamat parancssorában.

Ha a MongoDB még nem fut, a `create-account` automatikusan elindítja. A fiókkal a játékban e-mail-címmel és jelszóval lehet bejelentkezni (nem kell hozzá Discord).

## 6. Mit teszteltünk és mi az eredmény? (2026.12.18.)

Az alábbiakat valódi futó MongoDB + Reload Backend ellen ellenőriztük (a próbafiókot a teszt végén töröltük):

| Ellenőrzés | Eredmény |
|---|---|
| `GET http://127.0.0.1:3551/unknown` | `200`, `{"msg":"Reload Backend - Made by Burlone"}` |
| 80-as port (XMPP + matchmaker) | nyitva, HTTP-próbára válaszol |
| `POST /account/api/oauth/token` – `grant_type=password` | `200`, `access_token` (`eg1~…`), `refresh_token`, `account_id`, `displayName` |
| `GET /account/api/oauth/verify` a kapott tokennel | `200`, helyes `account_id`, `display_name`, `auth_method=password` |
| Rossz jelszó | `400` |
| `grant_type=client_credentials` | `200`, `client_service=fortnite` |
| Fióklétrehozás (`create-account`) | létrejött a user + 12 profil + friends + userstats dokumentum |
| `start` / `stop` / `restart` / `status` | működik; átlagosan ~13 mp az indulás, ~7 mp a leállítás |
| Csővezetékbe tett kimenet (`b1.cmd start \| ...`) | a parancs azonnal visszatér, a háttérfolyamatok életben maradnak |
| `starless inject` (saját Rust injektor, ADR-013) | teszt-folyamatba 3 DLL (köztük ékezetes útvonalról) betöltve, a `DllMain`-ok lefutottak; hibás (`DllMain` = FALSE) és hiányzó DLL esetén tiszta hiba; több azonos nevű folyamatnál `--pid`-ot kér (13.40-es Fortnite-bal még nem tesztelt) |
| `starless local start`/`status`/`stop` (B2, 2026.12.20.) | csővezetékkel ~9 mp alatt visszatér, PID-fájlok létrejönnek, a backend `/unknown`-ra `200`; a `b1.cmd stop` leállítja a launcher/CLI által indított `node` + `mongod` folyamatokat, és fordítva: `b1.cmd start` után a `starless local stop` a `cmd` fát és a `mongod`-t is leállítja; a portok bezáródnak, PID-fájl nem marad |

A háttérfolyamatokat szándékosan a WMI `Win32_Process.Create` hívásával indítjuk (nem sima `Start-Process`-szel), mert Windows PowerShell 5.1 alatt az utóbbi örökli a hívó stdout-csővezetékét, és a `b1.cmd start | Tee-Object ...` típusú parancsok addig várnának, amíg a szerver le nem áll. A launcherből indított szolgáltatások ugyanezt a csővezeték-problémát natívan kerülik el: `CreateProcessW` + `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` (csak a saját `stdin`/`stdout`/`stderr` leíróikat örökítik, `CREATE_NO_WINDOW`-val, konzolablak nélkül) – lásd ADR-014.

**Mi nincs még tesztelve:** maga a Fortnite-játékindítás és a DLL-ek betöltése a 13.40-es Fortnite-ba (ehhez 13.40-es build kell). A launcher kártyája valódi Tauri ablakban, élő készlettel lefutott (állapot, backend indítás/leállítás, kapcsoló mentése) egy ideiglenes, hamis 13.40-as profil-mappával; a valódi játékkal való indítás és injektálás még hátra van. Az Erbium UDP 7777-es gameserver csak a játékban, az `Erbium.dll` betöltése után indul el.

## 7. Miért ezek a verziók?

- **Node.js 22.24.0 LTS a rendszer Node 26 helyett:** a Reload Backend által használt `jsonwebtoken` 8 → `buffer-equal-constant-time` csomag `Buffer.prototype.SlowBuffer`-t használ, amit az újabb Node-verziók eltávolítottak. Node 26-tal a backend induláskor ezzel áll meg: `TypeError: Cannot read properties of undefined (reading 'prototype')`. A hordozható Node 22 LTS-sel hibátlanul fut. (A `bcrypt` N-API-s binárisa miatt nincs fordítási gond.)
- **MongoDB 6.0.28:** a Reload Backend `mongoose` 6.6.5 driverét választottuk hozzá kompatibilisnek; a 7/8/9-es MongoDB-vel nem teszteltük. Hordozható zip, nem telepít Windows-szolgáltatást és nem ír a rendszerleltárba.
- **Rögzített commitok:** a fenti három upstream commit az, amit együtt, ezen a gépen kipróbáltunk. A `setup` ezekre állítja a klónokat; későbbi upstream frissítés külön tesztet érdemel.

## 8. LAN és több gép (előkészítés, még nem tesztelve)

A mostani beállítás **csak ugyanarra a gépre** szól (`127.0.0.1`). Ha egy második gépről is be szeretnétek lépni, a szerver-gépen (host) és a kliens-gépen is módosítani kell:

1. **Reload Backend** `starless-b1\components\reload-backend\Config\config.json` a hoston:
   - `matchmakerIP`: a host LAN IP-je és a 80-as port, pl. `"192.168.1.50:80"`
   - `gameServerIP`: `["192.168.1.50:7777:playlist_defaultsolo"]`
   - `port` marad `3551` (a HTTP API a `::` címre köt, tehát elvileg kívülről is elérhető; a MongoDB marad `127.0.0.1`-en, az nem megy ki a hálózatra)
   - A `setup` újrafuttatása visszaállítja ezeket `127.0.0.1`-re, utána újra kell írni.
2. **Tellurium** a kliens-gépen: `Options.h` → `Backend = L"http://192.168.1.50:3551"`, majd `tools\b1\b1.cmd build` (a `dist\Tellurium.dll`-t kell a játékba betölteni; a `setup` a saját gépeden a saját backendcímedre fordít, ezért a kliens-gépen külön kell buildelni).
3. **Windows tűzfal** a hoston: engedélyezd a TCP 80-at és 3551-et, valamint az UDP 7777-et (privát hálózaton).
4. Az Erbium `Configuration.h`-jában egyelőre nincs átírt cím; a `Port = 7777` marad. Ha a LAN-os teszt mást kíván, ott kell majd módosítani és buildelni.

Ez a rész a későbbi (B3 utáni) lépés feladata. A B2 launcher egyelőre a loopbackre (`127.0.0.1`) beállított készletet kezeli; a LAN-címek automatikus konfigurálása még nincs implementálva.

## 9. Hibaelhárítás

| Tünet | Ok / megoldás |
|---|---|
| `Port 80 is already in use by: ...` | Valami más fogja a 80-as portot (pl. IIS/„World Wide Web Publishing Service”, Skype, más webszerver). `Get-NetTCPConnection -State Listen -LocalPort 80` megmutatja, ki az; állítsd le, vagy szabadítsd fel a portot. |
| `Port 3551 is already in use by: ...` | Fut egy másik Reload Backend (esetleg kézzel indítottad), vagy más program használja. `tools\b1\b1.cmd stop`, majd nézd meg a `Get-PortListenerText`/`Get-NetTCPConnection` kimenetét. |
| A backend nem indul, `backend.err.log`-ban `buffer-equal-constant-time` / `SlowBuffer` hiba | Valami a rendszer Node.js 26-jával indította a backendet. A készletnek a hordozható Node 22-t kell használnia (`starless-b1\components\node22\node.exe`), ezt a `start` biztosítja. |
| `MongoDB failed to start` | Nézd meg a `starless-b1\logs\mongod.log` végét. Gyakori ok: egy másik `mongod` fogja a 27017-es portot, vagy sérült/zárolt az adatkönyvtár. |
| `Account creation failed` | Olvasd el a fenti hibaüzenetet: foglalt e-mail vagy felhasználónév, érvénytelen e-mail, rövid jelszó/felhasználónév. |
| A `status` „local changes”-t ír a Reload Backendnél | Normális: a `Config\config.json`-t a mi beállításainkra írtuk, az `npm install` pedig a `package-lock.json`-t és a `tokenManager\tokens.json`-t módosíthatja. |
| AV/SmartScreen riasztás a saját buildű DLL-ekre/exe-re | A DLL-injektáló komponensek (Erbium, Tellurium) és a saját fordítású binárisok aláíratlanok; ez ezeknél a közösségi komponenseknél várható. Csak megbízható forrásból származó fájlt futtass; a Starless repó nem terjeszt kész binárist. |
| „Nem indul a játék / nem történik semmi” | A DLL-eket még be kell tölteni a Fortnite folyamatába (launcherből a „Starless Local” kapcsolóval, vagy kézzel `starless inject`-tel; lásd 10–11. pont). Az Erbium UDP 7777 csak ezután figyel. |
| A launcher „Nem található a Starless Local készlet” hibát ír | A kártyán a „Tallózás…” gombbal válaszd ki a `starless-b1` mappát, állítsd be a `STARLESS_B1_ROOT` környezeti változót, vagy futtasd a `tools\b1\b1.cmd setup` parancsot. |
| A launcher „A(z) 80/3551 portot már más program használja” hibát ír | Ugyanaz, mint a `b1.cmd start`-nál: szabadítsd fel a portot (lásd a táblázat első sorait). |
| A launcher „Helyi szerver indítása” gomb szürke | A kártya állapotjelvényei és hiánylistája mutatja az okot: hiányzó készletelem (pl. `dist\Erbium.dll`), vagy a szerver már fut. |
| `starless inject`: „Nem található futó folyamat…” | A játék még nem indult el, vagy más a folyamat neve. Indítsd el a Fortnitét, vagy használd a `--wait <mp>` opciót. |
| `starless inject`: „Több folyamat is fut…” | Egyszerre több `FortniteClient-Win64-Shipping.exe` fut (pl. egy korábbi nem zárt be). Zárd be a feleslegeset, vagy add meg a cél PID-jét: `--pid <szám>`. |
| `starless inject`: „…NULL-t adott vissza” (`LoadLibraryW`) | A DLL nem tölthető be a folyamatba: nem 64 bites a DLL vagy a folyamat, hiányzó függőség, vagy a `DllMain` `FALSE`-t adott. Ellenőrizd, hogy a `starless-b1\dist\` friss buildjeit használod-e. |
| `starless inject`: „Nem sikerült megnyitni a(z) … PID-ű folyamatot (hibakód: 5)” | A folyamat zártabb jogosultsággal fut (vagy védett). Indítsd a terminált rendszergazdaként, vagy a launcherből indítsd a játékot. |
| `starless inject`: „A DLL-injektálás csak Windows alatt működik.” | A CLI `inject` parancsa csak Windowson használható (a `starless-core` többi része és a tesztek máshol is futnak). |

**Naplók:** `starless-b1\logs\backend.out.log`, `backend.err.log` (Node konzol), `mongod.log` (MongoDB JSON napló), `build-erbium.log`, `build-tellurium.log` (MSBuild). A `run\` mappában vannak a PID fájlok (`mongod.pid`, `backend.pid`) és a generált `backend-launch.cmd`. A `b1.cmd start`-nál a `backend.pid` a burkoló `cmd.exe` indító PID-je, ami alatt a Node fut; a launcherből (vagy a `starless local start`-tal) indított backendnél közvetlenül a `node.exe` PID-je – a `tools\b1` és a launcher is mindkettőt felismeri.

**Tiszta újrakezdés:** `tools\b1\b1.cmd stop`, majd töröld a `starless-b1\data\mongodb` mappa tartalmát, végül `tools\b1\b1.cmd start`. Ezzel minden fiók, token és beállítás elvész; a fiókokat újra kell létrehozni.

**Eltávolítás:** `tools\b1\b1.cmd stop`, majd a `starless-b1` mappa (és ha akarod, a `tools\b1` mappa) törlése. A készlet nem telepít Windows-szolgáltatást és nem ír a rendszerleltárba.

## 10. Starless Local a launcherből és a CLI-ból (B2)

A [Starless launcher](../../apps/launcher/README.md) **„Starless Local – helyi szerver”** kártyája ugyanazt a készletet kezeli, mint a `tools\b1` scriptek, csak PowerShell-ablak és kézi `inject` nélkül (ADR-014).

- **Kapcsoló:** „Helyi szerver használata indításkor” – alapból **ki** van kapcsolva. Bekapcsolva a profil „Indítás” gombja előbb elindítja a MongoDB-t és a Reload Backendet (ha még nem futnak), majd elindítja a játékot, 2 másodpercet vár, és betölti a DLL-eket (`Tellurium.dll` → `Erbium.dll`, opcionálisan `ErbiumClient.dll`). Kikapcsolva minden a régi: a launcher csak a játék exe-t indítja, szerver és injektálás nélkül. A „Leállítás” gomb csak a játékot állítja le, a helyi szerver tovább fut.
- **Készletmappa:** alapból automatikus felismerés (`STARLESS_B1_ROOT`, vagy a repó/launcher melletti `starless-b1`). A kártyán a „Tallózás…” gombbal kézzel is kiválasztható, az „Automatikus” gombbal visszaállítható a felismerés.
- **Állapot:** a kártya 3 másodpercenként frissíti a jelvényeket: készlet rendben/hiányos/hiányzik, MongoDB (27017 + PID), Reload Backend (3551 + `/unknown` egészség + PID), XMPP + matchmaker (80). Hiányzó elemeknél felsorolja, mi kell még (pl. `dist\Erbium.dll`), és a `tools\b1\b1.cmd setup` / `build` parancsot ajánlja.
- **Gombok:** „Helyi szerver indítása” és „Leállítás” a backend kézi kezeléséhez (játék nélkül is), „Állapot frissítése” az azonnali ellenőrzéshez. Minden lépés a launcher naplójába is bekerül; indításkor a napló a backend lépéseit és az injektált DLL-eket is mutatja.
- **Naplók és PID-fájlok:** a launcher ugyanazokat a fájlokat használja, mint a scriptek: `logs\mongod.log`, `logs\backend.out.log`, `logs\backend.err.log`, `run\mongod.pid`, `run\backend.pid`. A launcher által indított backendnél a `backend.pid` a `node.exe` PID-jét tartalmazza (a `b1.cmd start`-nál a burkoló `cmd.exe`-ét); a `tools\b1` mindkettőt felismeri, így a `b1.cmd status`/`stop` és a launcher gombjai egymás mellett, egymásra váltva is működnek.
- **Hibák:** foglalt port (más program a 80/3551/27017-en), nem válaszoló backend, hiányzó készletelem vagy sikertelen indítás esetén magyar hibaüzenet jelenik meg; indítási hiba után a napló utolsó sorai is látszanak. Ha egy DLL betöltése nem sikerül, a játék futva marad, és a napló jelzi, melyik DLL-ig jutott el.
- **Beállítás:** a launcher `%APPDATA%\hu.starless.launcher\settings.json` fájljának `local` mezője (`enabled`, `kitPath`, `withClient`); a régebbi, `local` nélküli beállításfájlok is betölthetők (ilyenkor minden kikapcsolva).

Ugyanez parancssorból (ugyanaz a `starless-core` kód, amit a launcher hív):

```powershell
# Állapot (a --with-client az opcionális ErbiumClient.dll-t is a készlet részének számolja)
cargo run -p starless-cli -- local status --kit-dir ..\starless-b1 --with-client

# MongoDB + Reload Backend indítása / leállítása a készletből
cargo run -p starless-cli -- local start --kit-dir ..\starless-b1
cargo run -p starless-cli -- local stop  --kit-dir ..\starless-b1
```

A `--kit-dir` elhagyható, ha a `STARLESS_B1_ROOT` be van állítva, vagy a `starless` mellett ott a `starless-b1` mappa. A CLI és a launcher ugyanazt a `run\*.pid` fájlt és portokat használja, mint a `b1.cmd`; a `starless local start` csővezetékbe kötve is azonnal visszatér, és nem hagy konzolablakot.

**Tesztelve (2026.12.20.):** `starless local start`/`status`/`stop` a valódi `starless-b1` készlettel, csővezetékkel és `b1.cmd start`/`stop` váltogatással; a `starless-core` 43 tesztje (köztük a Windows-os folyamatkezelés és a készlet-ellenőrzés); a launcher valódi Tauri ablakában a kártya automatikusan felismerte a készletet, a „Helyi szerver indítása” elindította a MongoDB-t és a Reload Backendet (zöld jelvények, PID-ok), a kapcsoló mentette a beállítást, a „Leállítás” pedig leállította a folyamatokat (ideiglenes, hamis 13.40-as profil-mappával; a próba után minden visszaállítva). **Még hátra van:** valódi 13.40-es játék indítása és injektálása a launcherből (ehhez a te 13.40-es builded kell).

## 11. Mi következik? (élő 13.40-es teszt)

Ami még hátra van, ahhoz a felhasználó saját, jogszerűen birtokolt **13.40-es (CL 14113327) Fortnite-telepítése** kell:

> A launcherből (B2) mindez egy lépés: a „Starless Local” kártyán kapcsold be a „Helyi szerver használata indításkor” opciót, majd a profilnál nyomd meg az „Indítás” gombot – a launcher elindítja a backendet, a játékot és injektál a `dist\` mappából (10. pont). Az alábbi lépések a kézi CLI-s vezérléshez és a hibakereséshez hasznosak.

1. **DLL-ek betöltése (`starless inject`):** a CLI `inject` parancsa a saját Rust injektorral (ADR-013) tölti be a `starless-b1\dist\` DLL-jeit a futó Fortnite-folyamatba (`FortniteClient-Win64-Shipping.exe`): először a `Tellurium.dll`-t (redirect), majd az `Erbium.dll`-t (gameserver + ImGui); az `ErbiumClient.dll` opcionális (`--with-client`). Indítsd el a saját 13.40-es játékodat, majd a `starless` mappából:

   ```powershell
   # DLL-ek betöltése a már futó játékba (Tellurium.dll, majd Erbium.dll)
   cargo run -p starless-cli -- inject --kit-dir ..\starless-b1\dist

   # Ha a játék még nem fut: vár rá legfeljebb 120 mp-et, és 5 mp késleltetéssel injektál
   cargo run -p starless-cli -- inject --kit-dir ..\starless-b1\dist --wait 120 --delay 5

   # Az opcionális ErbiumClient.dll is (F3/F4 kliensoldali javítások)
   cargo run -p starless-cli -- inject --kit-dir ..\starless-b1\dist --with-client

   # Kézi DLL-sorrend vagy több Fortnite-folyamat esetén PID-dal
   cargo run -p starless-cli -- inject --dll ..\starless-b1\dist\Tellurium.dll --dll ..\starless-b1\dist\Erbium.dll
   cargo run -p starless-cli -- inject --pid 12345 --kit-dir ..\starless-b1\dist
   ```

   A CLI kiírja a célfolyamatot és minden betöltött DLL-t (`[ok] ... betöltve`); hiba esetén magyar üzenettel áll le (nincs ilyen folyamat, hiányzó DLL, `LoadLibraryW` = 0, több azonos nevű folyamat). Az útvonalak és a DLL-ek ellenőrzése még az első injektálás előtt megtörténik. Ha a `LoadLibraryW` = 0 hibát ad, először 64 bites folyamatot/DLL-t és a jogosultságokat ellenőrizd (lásd 9. pont).
2. **Erbium:** a játékban megjelenő ImGui ablakban a solo playlist / „Start Bus Early” vezérlés, a szerver státusza „Joinable” kell legyen; a 7777-es UDP port ekkor kezd figyelni (`Get-NetUDPEndpoint -LocalPort 7777`).
3. **Bejelentkezés:** a `create-account`-tal létrehozott e-mail-címmel és jelszóval; a Telluriumnak köszönhetően a kliens a saját backendünket kéri. (A `create-account` előtt a backend fusson: `tools\b1\b1.cmd start`.)
4. **Teszt:** solo meccs végigjátszása, majd a tapasztalatok és a pontos indítási lépések rögzítése ebben a dokban (és egy angol összefoglaló a későbbi launcher-dokumentációhoz).
5. **B2:** a launcher „Starless Local” kártyája elkészült (backend indítás/leállítás, automatikus injektálás az `Indítás` gombbal); a launcherrel való élő indítás és injektálás a te 13.40-es buildeddel tesztelendő (a készlet és az injektor készen áll).

**Amit már most teszteltünk az injektorral (13.40 build nélkül, 2026.12.20.):** a `starless inject` egy 64 bites teszt-folyamatba 3 DLL-t töltött be – köztük ékezetes mappából –, mindhárom `DllMain`-ja lefutott; a szándékosan `FALSE`-t visszaadó `DllMain`-ú DLL-t hibaként jelezte; hiányzó DLL vagy elgépelt útvonal esetén egyetlen DLL-t sem töltött be; két azonos nevű folyamatnál `--pid`-ot kért. Részletek: ADR-013 a [`DECISIONS.md`](DECISIONS.md)-ben.

## 12. Jogi és licencmegjegyzések

- A Starless nem terjeszt Fortnite játékfájlt, kulcsot vagy Epic-tartalmat, és nem értékesít semmit. Minden komponens a felhasználó saját, jogszerűen birtokolt 13.40-es telepítésével működik.
- **Erbium / ErbiumClient:** GPL-3.0 (`plooshi/Erbium`). A készlet külön folyamatként/ DLL-ként tölti be, a forrását nem módosítottuk; terjesztés esetén a forrás és a licenc biztosítása, valamint a szerzők (pl. plooshi, Milxnor a Finders.cpp részekért) feltüntetése szükséges.
- **Reload Backend:** BSD-3-Clause (`Project-Reload/Reload-Backend`), a Lawin-féle backend alapján (Burlone / Lawin0129); a licenc- és copyright szöveget meg kell őrizni.
- **Tellurium:** BSD-3-Clause (`plooshi/Tellurium`); nyilvános projektben a szerző feltüntetése kért.
- **MongoDB:** SSPL-1.0 – különálló adatbázis-eszközként használjuk, nem része a Starless terjesztésnek.
- **Node.js:** MIT – hordozható futtatókörnyezetként használjuk, nem része a Starless terjesztésnek.
- A fenti komponensek forrása és binárisai a `starless-b1\` mappában, a repón kívül vannak; a `tools\b1\` scriptek csak letöltik, fordítják és futtatják őket.

Kapcsolódó dokumentumok: [`B0-KOMPONENSEK.md`](B0-KOMPONENSEK.md) · [`DECISIONS.md`](DECISIONS.md) (ADR-009, ADR-011, ADR-012, ADR-013, ADR-014) · [`ROADMAP.md`](ROADMAP.md) · [`../apps/launcher/README.md`](../apps/launcher/README.md)

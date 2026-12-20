# Starless – Fejlesztői környezet beállítása (Windows)

> Cél: a `starless/` workspace leforduljon és futhasson. Ezek az A0 fázis első lépései.

## 1. Mi kell?

| Eszköz | Miért? | Ellenőrzés |
|---|---|---|
| **Rust (rustup + stable MSVC toolchain)** | A projekt elsődleges nyelve | `rustc --version`, `cargo --version` |
| **Visual Studio Build Tools 2022 + „Desktop development with C++”** | Windows-on a Rust linkeléshez kell (`link.exe`, Windows SDK) | `rustc` build sikeres |
| **Git** | Verziókezelés, GitHub | `git --version` |
| **VS Code** (+ rust-analyzer, Even Better TOML, CodeLLDB) | Fejlesztői környezet | `code --version` |
| **Node.js LTS** | Weboldal és launcher UI (később) | `node --version` |

## 2. Telepítés winget-tel

Nyiss egy **rendszergazdaként futó** PowerShell-t (a Build Tools miatt), majd:

```powershell
# Rust toolchain (rustup)
winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements

# Visual Studio 2022 Build Tools a C++ munkaterheléssel
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-package-agreements --accept-source-agreements `
  --override "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

# Git
winget install --id Git.Git -e --accept-package-agreements --accept-source-agreements

# VS Code (felhasználói telepítés, nem kell hozzá admin)
winget install --id Microsoft.VisualStudioCode -e --scope user --accept-package-agreements --accept-source-agreements

# Node.js LTS (ha még nincs)
winget install --id OpenJS.NodeJS.LTS -e --accept-package-agreements --accept-source-agreements
```

> A Build Tools telepítése több GB letöltés és több perc is lehet. Ha a winget nem működik, töltsd le a
> [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/downloads/) oldalról, és pipáld be a
> **Desktop development with C++** munkaterhelést.

Utána **zárd be és nyisd újra a terminált** (hogy a PATH frissüljön), és ellenőrizd:

```powershell
rustc --version
cargo --version
rustup show
git --version
node --version
```

Ha a `cargo` még mindig nem található, nézd meg, hogy a `%USERPROFILE%\.cargo\bin` benne van-e a PATH-ban.

## 3. VS Code kiegészítők

```powershell
code --install-extension rust-lang.rust-analyzer
code --install-extension tamasfe.even-better-toml
code --install-extension vadimcn.vscode-lldb
```

Ajánlott beállítások (Settings → JSON):

```json
{
  "editor.formatOnSave": true,
  "rust-analyzer.check.command": "clippy"
}
```

## 4. Első build és futtatás

A `starless/` mappában:

```powershell
# Egész workspace lefordítása (az első build több perc is lehet)
cargo build

# Tesztek
cargo test

# Formázás és lint
cargo fmt --all
cargo clippy --workspace --all-targets

# Célverzió kiírása
cargo run -p starless-cli -- target

# Egy build mappa vizsgálata (példa)
cargo run -p starless-cli -- scan "C:\Games\Fortnite-13.40"

# Környezet-ellenőrzés
cargo run -p starless-cli -- doctor

# DLL-ek betöltése futó játékba (Windows; B1 készlet – részletek: B1-LOKALIS-SZERVER.md)
cargo run -p starless-cli -- inject --kit-dir ..\starless-b1\dist --wait 120 --delay 5

# API indítása
cargo run -p starless-api
```

Az API ellenőrzése egy másik terminálból:

```powershell
curl.exe http://127.0.0.1:8080/health
curl.exe http://127.0.0.1:8080/api/v1/meta
curl.exe http://127.0.0.1:8080/api/v1/builds
curl.exe http://127.0.0.1:8080/api/v1/news
```

## 5. Gyakori hibák

| Hiba | Megoldás |
|---|---|
| `linker 'link.exe' not found` | Hiányzik a VS Build Tools „Desktop development with C++” munkaterhelése. Telepítsd, majd indítsd újra a terminált. |
| `cargo` / `rustc` nem található | Nem frissült a PATH – új terminál, vagy ellenőrizd a `%USERPROFILE%\.cargo\bin` útvonalat. |
| `npm.ps1 cannot be loaded because running scripts is disabled` | Használj `npm.cmd`-t, vagy engedélyezd: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`. |
| Az első `cargo build` nagyon lassú | Normális: függőségeket tölt le és fordít. A következő buildek gyorsak. |
| `rustup` nem váltja a toolchaint | A `starless/rust-toolchain.toml` `stable` csatornát kér; `rustup default stable` után működnie kell. |

## 6. Első GitHub feltöltés (ha még nincs repo)

```powershell
cd starless
git init
git add .
git commit -m "Initial Starless workspace (docs + core/cli/api skeleton)"
# GitHubon hozz létre egy üres repót (pl. starless), majd:
git remote add origin https://github.com/<felhasznalonev>/starless.git
git branch -M main
git push -u origin main
```

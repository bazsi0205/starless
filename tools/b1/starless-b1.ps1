#requires -Version 5.1
<#
.SYNOPSIS
  Starless B1 - local 13.40 server kit controller (Erbium + Reload Backend + Tellurium).

.DESCRIPTION
  The third-party components live OUTSIDE the Starless repository, by default in
  <workspace>\starless-b1 (override with -B1Root or STARLESS_B1_ROOT).

  Commands:
    setup           Clone, build and configure all components (first run downloads ~550 MB: MongoDB + Node.js)
    build           Rebuild Erbium/Tellurium DLLs and copy them to dist\
    start           Start MongoDB and Reload Backend
    stop            Stop Reload Backend and MongoDB
    restart         stop + start
    status          Show components and service status
    create-account  Create a local backend account (-Email -Username [-Password])
    help            Show this help

  See docs/B1-LOKALIS-SZERVER.md in the repository for the Hungarian guide.
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet("setup", "build", "start", "stop", "restart", "status", "create-account", "help")]
    [string]$Command = "help",
    [string]$B1Root,
    [switch]$SkipBuild,
    [string]$Email,
    [string]$Username,
    [string]$Password
)

$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "common.ps1")

# Upstream revisions verified together on 2026-12-18.
$script:ErbiumRepo = "https://github.com/plooshi/Erbium.git"
$script:ErbiumRef = "f59521d"
$script:TelluriumRepo = "https://github.com/plooshi/Tellurium.git"
$script:TelluriumRef = "8750678"
$script:ReloadRepo = "https://github.com/Project-Reload/Reload-Backend.git"
$script:ReloadRef = "a0a35e7"
$script:MongoVersion = "6.0.28"
$script:MongoUrl = "https://fastdl.mongodb.org/windows/mongodb-windows-x86_64-6.0.28.zip"
# Reload Backend's pinned dependencies (jsonwebtoken 8 -> buffer-equal-constant-time)
# still use buffer.SlowBuffer, which was removed from newer Node.js releases.
# The kit therefore runs the backend on its own portable Node.js 22 LTS runtime.
$script:NodeVersion = "22.24.0"
$script:NodeUrl = "https://nodejs.org/dist/v22.24.0/node-v22.24.0-win-x64.zip"
$script:BackendUrl = "http://127.0.0.1:3551"
$script:Layout = Get-B1Layout -Override $B1Root

function Get-RemoteFile {
    param([string]$Url, [string]$Destination, [int64]$MinBytes = 1MB)
    if ((Test-Path $Destination) -and ((Get-Item $Destination).Length -ge $MinBytes)) { return }
    $curl = Get-Command curl.exe -ErrorAction SilentlyContinue
    if ($curl) {
        & $curl.Source -L --fail --retry 3 --silent --show-error -o $Destination $Url
        if ($LASTEXITCODE -ne 0) { throw "Download failed (curl exit $LASTEXITCODE): $Url" }
    } else {
        Invoke-WebRequest -Uri $Url -OutFile $Destination -UseBasicParsing
    }
}

function Expand-ZipFlattened {
    param([string]$Zip, [string]$Destination)
    $tmp = "$Destination.extract-tmp"
    if (Test-Path $tmp) { Remove-Item $tmp -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $tmp, $Destination | Out-Null
    $tar = Get-Command tar.exe -ErrorAction SilentlyContinue
    if ($tar) {
        & $tar.Source -xf $Zip -C $tmp
        if ($LASTEXITCODE -ne 0) { throw "Zip extraction failed (tar exit $LASTEXITCODE)" }
    } else {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [System.IO.Compression.ZipFile]::ExtractToDirectory($Zip, $tmp)
    }
    $inner = @(Get-ChildItem $tmp -Directory | Select-Object -First 1)
    if ($inner.Count -eq 0) { throw "Unexpected zip layout: no top-level folder in $Zip" }
    Get-ChildItem $inner[0].FullName -Force | ForEach-Object {
        Move-Item -Path $_.FullName -Destination $Destination -Force
    }
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

function Test-BackendHealth {
    try {
        $response = Invoke-WebRequest -Uri "$($script:BackendUrl)/unknown" -UseBasicParsing -TimeoutSec 2
        return ($response.StatusCode -eq 200)
    } catch {
        return $false
    }
}

function Ensure-Repos {
    $repos = @(
        @{ Name = "Erbium"; Url = $script:ErbiumRepo; Ref = $script:ErbiumRef; Dest = $script:Layout.ErbiumDir },
        @{ Name = "Tellurium"; Url = $script:TelluriumRepo; Ref = $script:TelluriumRef; Dest = $script:Layout.TelluriumDir },
        @{ Name = "Reload Backend"; Url = $script:ReloadRepo; Ref = $script:ReloadRef; Dest = $script:Layout.ReloadDir }
    )
    foreach ($r in $repos) {
        if (Test-Path (Join-Path $r.Dest ".git")) {
            Write-B1Ok "$($r.Name) repository present"
        } else {
            if (Test-Path $r.Dest) {
                $existing = @(Get-ChildItem $r.Dest -Force -ErrorAction SilentlyContinue)
                if ($existing.Count -gt 0) {
                    throw "$($r.Dest) exists but is not a git repository. Move it away and run setup again."
                }
            }
            Write-B1Info "Cloning $($r.Name) from $($r.Url) ..."
            & git clone --quiet $r.Url $r.Dest
            if ($LASTEXITCODE -ne 0) { throw "git clone failed for $($r.Url)" }
        }
        $current = (& git -C $r.Dest rev-parse --short HEAD 2>$null | Select-Object -First 1)
        if ($r.Ref -and ($current -ne $r.Ref)) {
            Write-B1Info "Checking out $($r.Name) @ $($r.Ref)"
            & git -C $r.Dest checkout --quiet $r.Ref
            if ($LASTEXITCODE -ne 0) { throw "Could not check out $($r.Ref) in $($r.Dest)" }
            $current = (& git -C $r.Dest rev-parse --short HEAD 2>$null | Select-Object -First 1)
        }
        Write-B1Ok "$($r.Name) @ $current"
    }
}

function Initialize-Mongo {
    if (Test-Path $script:Layout.MongoExe) {
        Write-B1Ok "MongoDB present (portable $($script:MongoVersion))"
        return
    }
    Write-B1Step "Downloading MongoDB $($script:MongoVersion) (portable zip, about 515 MB)"
    New-Item -ItemType Directory -Force -Path $script:Layout.DownloadsDir, $script:Layout.MongoDir | Out-Null
    $zip = Join-Path $script:Layout.DownloadsDir "mongodb-windows-x86_64-$($script:MongoVersion).zip"
    Get-RemoteFile -Url $script:MongoUrl -Destination $zip -MinBytes 100MB
    Write-B1Step "Extracting MongoDB"
    Expand-ZipFlattened -Zip $zip -Destination $script:Layout.MongoDir
    Remove-Item $zip -Force -ErrorAction SilentlyContinue
    if (-not (Test-Path $script:Layout.MongoExe)) { throw "MongoDB extraction failed: $($script:Layout.MongoExe) missing" }
    Write-B1Ok "MongoDB ready"
}

function Initialize-NodeRuntime {
    if (Test-Path $script:Layout.NodeExe) {
        Write-B1Ok "Node.js runtime present (portable $($script:NodeVersion) LTS)"
        return
    }
    Write-B1Step "Downloading Node.js $($script:NodeVersion) LTS runtime (portable zip, about 34 MB)"
    New-Item -ItemType Directory -Force -Path $script:Layout.DownloadsDir, $script:Layout.NodeDir | Out-Null
    $zip = Join-Path $script:Layout.DownloadsDir "node-v$($script:NodeVersion)-win-x64.zip"
    Get-RemoteFile -Url $script:NodeUrl -Destination $zip -MinBytes 15MB
    Expand-ZipFlattened -Zip $zip -Destination $script:Layout.NodeDir
    Remove-Item $zip -Force -ErrorAction SilentlyContinue
    if (-not (Test-Path $script:Layout.NodeExe)) { throw "Node.js extraction failed: $($script:Layout.NodeExe) missing" }
    $ver = & $script:Layout.NodeExe --version
    Write-B1Ok "Node.js runtime ready ($ver)"
}

function Initialize-ReloadBackend {
    $reloadDir = $script:Layout.ReloadDir
    if (-not (Test-Path (Join-Path $reloadDir "package.json"))) {
        throw "Reload Backend not found at $reloadDir. Run setup first."
    }

    $nodeModules = Join-Path $reloadDir "node_modules"
    if (-not (Test-Path (Join-Path $nodeModules "express")) -or -not (Test-Path (Join-Path $nodeModules "mongoose"))) {
        $npm = Get-NpmCmd -PreferDir $script:Layout.NodeDir
        if (-not $npm) { throw "npm.cmd not found." }
        Write-B1Step "Installing Reload Backend dependencies (npm install)"
        Push-Location $reloadDir
        try {
            & $npm install --no-audit --no-fund
            $code = $LASTEXITCODE
        } finally {
            Pop-Location
        }
        if ($code -ne 0) { throw "npm install failed (exit $code)" }
        Write-B1Ok "Node dependencies installed"
    } else {
        Write-B1Ok "Node dependencies already installed"
    }

    # Patch the upstream config idempotently; unrelated keys are preserved.
    $cfgPath = Join-Path $reloadDir "Config\config.json"
    $cfg = Get-Content $cfgPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $cfg.discord.bUseDiscordBot = $false
    $cfg.discord.bot_token = ""
    $cfg.mongodb.database = "mongodb://127.0.0.1:27017/Reload"
    $cfg.bEnableRebootUser = $false
    $cfg.port = 3551
    $cfg.matchmakerIP = "127.0.0.1:80"
    $cfg.gameServerIP = @("127.0.0.1:7777:playlist_defaultsolo")
    $cfg.chat.EnableGlobalChat = $false
    $cfg.Website.bUseWebsite = $false
    $cfg.bEnableHTTPS = $false
    $cfg.bEnableCalderaService = $false
    $cfg.bUseAutoRotate = $false
    $cfg.bEnableAutoBackendRestart = $false
    $cfg.bEnableDebugLogs = $false
    $json = $cfg | ConvertTo-Json -Depth 12
    [System.IO.File]::WriteAllText($cfgPath, ($json + "`n"), (New-Object System.Text.UTF8Encoding($false)))
    Write-B1Ok "Reload Backend config set (HTTP 3551, XMPP/matchmaker 80, Discord bot off)"
}

function Invoke-ComponentBuild {
    $msbuild = Get-MsBuildExe
    if (-not $msbuild) {
        throw "MSBuild not found. Install Visual Studio Build Tools 2022 with the 'Desktop development with C++' workload (docs/SETUP.md)."
    }
    Write-B1Info "MSBuild: $msbuild"
    New-Item -ItemType Directory -Force -Path $script:Layout.LogsDir, $script:Layout.DistDir | Out-Null

    $solutions = @(
        @{ Name = "Erbium"; Solution = (Join-Path $script:Layout.ErbiumDir "Erbium.sln"); Log = "build-erbium.log" },
        @{ Name = "Tellurium"; Solution = (Join-Path $script:Layout.TelluriumDir "Tellurium.sln"); Log = "build-tellurium.log" }
    )
    foreach ($s in $solutions) {
        if (-not (Test-Path $s.Solution)) { throw "Solution not found: $($s.Solution). Run setup first." }
        Write-B1Step "Building $($s.Name) (Release x64)"
        $log = Join-Path $script:Layout.LogsDir $s.Log
        $previous = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        & $msbuild $s.Solution /p:Configuration=Release /p:Platform=x64 /m /nologo /v:minimal *> $log
        $code = $LASTEXITCODE
        $ErrorActionPreference = $previous
        if ($code -ne 0) {
            Show-B1LogTail -Path $log -Lines 25
            throw "$($s.Name) build failed (exit $code). Full log: $log"
        }
        Write-B1Ok "$($s.Name) built"
    }

    $artifacts = @(
        @{ Source = (Join-Path $script:Layout.ErbiumDir "x64\Release\Erbium.dll"); Name = "Erbium.dll" },
        @{ Source = (Join-Path $script:Layout.ErbiumDir "x64\Release\ErbiumClient.dll"); Name = "ErbiumClient.dll" },
        @{ Source = (Join-Path $script:Layout.TelluriumDir "x64\Release\Tellurium.dll"); Name = "Tellurium.dll" }
    )
    foreach ($a in $artifacts) {
        if (-not (Test-Path $a.Source)) { throw "Build output missing: $($a.Source)" }
        Copy-Item -Path $a.Source -Destination (Join-Path $script:Layout.DistDir $a.Name) -Force
    }
    Write-B1Ok "DLLs copied to $($script:Layout.DistDir)"
}

function Write-VersionsFile {
    $lines = @()
    $lines += "# Starless B1 components (generated $(Get-Date -Format 'yyyy-MM-dd HH:mm'))"
    $repos = @(
        @{ Name = "Erbium"; Dir = $script:Layout.ErbiumDir },
        @{ Name = "Tellurium"; Dir = $script:Layout.TelluriumDir },
        @{ Name = "Reload Backend"; Dir = $script:Layout.ReloadDir }
    )
    foreach ($r in $repos) {
        $sha = (& git -C $r.Dir rev-parse HEAD 2>$null | Select-Object -First 1)
        $lines += "$($r.Name): $sha"
    }
    $lines += "MongoDB: $($script:MongoVersion) (portable zip)"
    $lines += "Node.js: $($script:NodeVersion) LTS (portable runtime for Reload Backend)"
    $path = Join-Path $script:Layout.Components "VERSIONS.txt"
    [System.IO.File]::WriteAllText($path, (($lines -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))
    Write-B1Ok "Component versions written to $path"
}

function Invoke-Setup {
    Write-B1Step "Checking prerequisites"
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw "git not found on PATH." }
    if (-not $SkipBuild -and -not (Get-MsBuildExe)) {
        throw "MSBuild not found. Install Visual Studio Build Tools 2022 with the 'Desktop development with C++' workload."
    }
    New-Item -ItemType Directory -Force -Path $script:Layout.Components, $script:Layout.DataDir, $script:Layout.LogsDir, $script:Layout.RunDir, $script:Layout.DistDir | Out-Null

    Ensure-Repos
    Initialize-Mongo
    Initialize-NodeRuntime
    Initialize-ReloadBackend
    if ($SkipBuild) { Write-B1Warn "DLL build skipped (-SkipBuild)" }
    else { Invoke-ComponentBuild }
    Write-VersionsFile
    Write-Host ""
    Write-B1Ok "Setup complete. Next: .\tools\b1\b1.cmd start"
}

function Start-Mongo {
    if (Test-TcpPort -Port 27017) {
        Write-B1Ok "MongoDB already listening on 127.0.0.1:27017"
        return
    }
    if (-not (Test-Path $script:Layout.MongoExe)) {
        throw "MongoDB is not installed at $($script:Layout.MongoExe). Run setup first."
    }
    New-Item -ItemType Directory -Force -Path $script:Layout.DataDir, $script:Layout.LogsDir, $script:Layout.RunDir | Out-Null
    $log = Join-Path $script:Layout.LogsDir "mongod.log"
    $arguments = '--dbpath "{0}" --bind_ip 127.0.0.1 --port 27017 --logpath "{1}" --logappend' -f $script:Layout.DataDir, $log
    Write-B1Step "Starting MongoDB (127.0.0.1:27017)"
    $mongoPid = Start-B1Detached -FilePath $script:Layout.MongoExe -Arguments $arguments -WorkingDirectory $script:Layout.Root
    Set-Content -Path (Join-Path $script:Layout.RunDir "mongod.pid") -Value $mongoPid -Encoding Ascii

    for ($i = 0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 500
        if (Test-TcpPort -Port 27017) {
            Write-B1Ok "MongoDB is up (PID $mongoPid)"
            return
        }
        if (-not (Get-Process -Id $mongoPid -ErrorAction SilentlyContinue)) { break }
    }
    if (Get-Process -Id $mongoPid -ErrorAction SilentlyContinue) {
        Stop-Process -Id $mongoPid -Force -ErrorAction SilentlyContinue
    }
    Remove-Item (Join-Path $script:Layout.RunDir "mongod.pid") -Force -ErrorAction SilentlyContinue
    Write-B1Warn "MongoDB did not start."
    Show-B1LogTail -Path $log -Lines 15
    throw "MongoDB failed to start. See $log"
}

function Start-Backend {
    if (-not (Test-TcpPort -Port 27017)) { throw "MongoDB is not running. Use 'start' (it starts MongoDB first)." }
    if (Test-TcpPort -Port 3551) {
        if (Test-BackendHealth) {
            Write-B1Ok "Reload Backend already running on 127.0.0.1:3551"
            return
        }
        throw "Port 3551 is already in use by: $(Get-PortListenerText -Port 3551)"
    }
    $port80Owner = Get-PortListenerText -Port 80
    if ($port80Owner) {
        throw "Port 80 is already in use by: $port80Owner. Reload Backend needs port 80 for XMPP and matchmaking."
    }
    if (-not (Test-Path $script:Layout.NodeExe)) { Initialize-NodeRuntime }
    if (-not (Test-Path $script:Layout.NodeExe)) { throw "Portable Node.js runtime missing at $($script:Layout.NodeExe)." }
    if (-not (Test-Path (Join-Path $script:Layout.ReloadDir "index.js"))) {
        throw "Reload Backend not found at $($script:Layout.ReloadDir). Run setup first."
    }

    New-Item -ItemType Directory -Force -Path $script:Layout.LogsDir, $script:Layout.RunDir | Out-Null
    $out = Join-Path $script:Layout.LogsDir "backend.out.log"
    $err = Join-Path $script:Layout.LogsDir "backend.err.log"
    # A tiny ASCII-only launcher in run\ redirects the backend's console output.
    # Relative paths keep it independent of the kit location and of non-ASCII
    # characters in the parent folder names.
    $launcher = Join-Path $script:Layout.RunDir "backend-launch.cmd"
    $launcherText = "@echo off`r`ncd /d `"..\components\reload-backend`"`r`n`"..\node22\node.exe`" index.js 1>`"..\..\logs\backend.out.log`" 2>`"..\..\logs\backend.err.log`"`r`n"
    [System.IO.File]::WriteAllText($launcher, $launcherText, [System.Text.Encoding]::ASCII)
    $cmdExe = Join-Path $env:SystemRoot "System32\cmd.exe"

    Write-B1Step "Starting Reload Backend (HTTP 3551, XMPP/matchmaker 80)"
    $backendPid = Start-B1Detached -FilePath $cmdExe -Arguments "/d /c backend-launch.cmd" -WorkingDirectory $script:Layout.RunDir
    Set-Content -Path (Join-Path $script:Layout.RunDir "backend.pid") -Value $backendPid -Encoding Ascii

    for ($i = 0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 500
        if (-not (Get-Process -Id $backendPid -ErrorAction SilentlyContinue)) { break }
        if ((Test-TcpPort -Port 3551) -and (Test-TcpPort -Port 80) -and (Test-BackendHealth)) {
            Write-B1Ok "Reload Backend is up"
            return
        }
    }
    if (Get-Process -Id $backendPid -ErrorAction SilentlyContinue) { Stop-B1Tree -ProcessId $backendPid }
    Remove-Item (Join-Path $script:Layout.RunDir "backend.pid") -Force -ErrorAction SilentlyContinue
    Write-B1Warn "Reload Backend did not become healthy."
    Show-B1LogTail -Path $out -Lines 15
    Show-B1LogTail -Path $err -Lines 15
    throw "Reload Backend failed to start. Logs: $($script:Layout.LogsDir)"
}

function Start-All {
    Start-Mongo
    Start-Backend
    Write-Host ""
    Write-Host "Starless Local backend is running." -ForegroundColor Green
    Write-B1Info "Reload Backend HTTP   http://127.0.0.1:3551   (Tellurium Backend URL)"
    Write-B1Info "XMPP + matchmaker     port 80                 (matchmakerIP ws://127.0.0.1:80)"
    Write-B1Info "Erbium gameserver     UDP 7777                (hosted inside Fortnite by Erbium.dll)"
    Write-B1Info "MongoDB               127.0.0.1:27017"
    Write-B1Info "Logs                  $($script:Layout.LogsDir)"
}

function Stop-Tracked {
    param([string]$Name, [string]$PidFile, [string[]]$ProcessNames, [switch]$Tree)
    # The backend PID file holds cmd.exe when tools\b1 started it (WMI wrapper)
    # and node.exe when the Starless launcher started it directly.
    $proc = Get-B1TrackedProcess -PidFile $PidFile -ExpectedName $ProcessNames
    if ($proc) {
        if ($Tree) { Stop-B1Tree -ProcessId $proc.Id }
        else { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
        for ($i = 0; $i -lt 20; $i++) {
            Start-Sleep -Milliseconds 250
            if (-not (Get-Process -Id $proc.Id -ErrorAction SilentlyContinue)) { break }
        }
        Write-B1Ok "Stopped $Name (PID $($proc.Id))"
    } else {
        Write-B1Info "$Name was not started by this kit (no live PID file)"
    }
    Remove-Item $PidFile -Force -ErrorAction SilentlyContinue
}

function Stop-All {
    # Reload Backend runs under a cmd.exe launcher (or directly as node.exe when
    # the Starless launcher started it), so stop the whole process tree.
    Stop-Tracked -Name "Reload Backend" -PidFile (Join-Path $script:Layout.RunDir "backend.pid") -ProcessNames @("cmd", "node") -Tree
    Stop-Tracked -Name "MongoDB" -PidFile (Join-Path $script:Layout.RunDir "mongod.pid") -ProcessNames @("mongod")
    foreach ($p in @(3551, 27017, 80)) {
        for ($i = 0; $i -lt 15 -and (Test-TcpPort -Port $p); $i++) { Start-Sleep -Milliseconds 200 }
        if (Test-TcpPort -Port $p) { Write-B1Warn "Port $p is still in use by: $(Get-PortListenerText -Port $p)" }
    }
}

function Show-Status {
    Write-Host "Starless B1 kit: $($script:Layout.Root)"
    Write-Host ""
    Write-Host "Components" -ForegroundColor Cyan
    if (Test-Path $script:Layout.MongoExe) { Write-B1Ok "MongoDB $($script:MongoVersion) (portable)" }
    else { Write-B1Warn "MongoDB not installed (run: setup)" }
    if (Test-Path $script:Layout.NodeExe) {
        $nodeVer = & $script:Layout.NodeExe --version
        Write-B1Ok "Node.js $nodeVer LTS (portable runtime for Reload Backend)"
    } else { Write-B1Warn "Portable Node.js $($script:NodeVersion) runtime not installed (run: setup)" }
    foreach ($dll in @("Erbium.dll", "ErbiumClient.dll", "Tellurium.dll")) {
        $p = Join-Path $script:Layout.DistDir $dll
        if (Test-Path $p) {
            $fi = Get-Item $p
            Write-B1Ok ("{0}  {1:N0} bytes  built {2}" -f $dll, $fi.Length, $fi.LastWriteTime.ToString("yyyy-MM-dd HH:mm"))
        } else {
            Write-B1Warn "$dll not built (run: build)"
        }
    }
    $repos = @(
        @{ Name = "Erbium"; Dir = $script:Layout.ErbiumDir },
        @{ Name = "Tellurium"; Dir = $script:Layout.TelluriumDir },
        @{ Name = "Reload Backend"; Dir = $script:Layout.ReloadDir }
    )
    foreach ($r in $repos) {
        if (Test-Path (Join-Path $r.Dir ".git")) {
            $sha = (& git -C $r.Dir rev-parse --short HEAD 2>$null | Select-Object -First 1)
            $dirty = (& git -C $r.Dir status --porcelain 2>$null | Select-Object -First 1)
            $suffix = ""
            if ($dirty) { $suffix = " (local changes)" }
            Write-B1Ok "$($r.Name) @ $sha$suffix"
        } else {
            Write-B1Warn "$($r.Name) not cloned"
        }
    }

    Write-Host ""
    Write-Host "Services" -ForegroundColor Cyan
    if (Test-TcpPort -Port 27017) {
        $mongoProc = Get-B1TrackedProcess -PidFile (Join-Path $script:Layout.RunDir "mongod.pid") -ExpectedName "mongod"
        if ($mongoProc) { Write-B1Ok "MongoDB 127.0.0.1:27017 - running (PID $($mongoProc.Id))" }
        else { Write-B1Ok "MongoDB 127.0.0.1:27017 - listening ($(Get-PortListenerText -Port 27017))" }
    } else {
        Write-B1Info "MongoDB 127.0.0.1:27017 - stopped"
    }
    if (Test-TcpPort -Port 3551) {
        if (Test-BackendHealth) { Write-B1Ok "Reload Backend HTTP 3551 - running (health OK)" }
        else { Write-B1Warn "Reload Backend HTTP 3551 - port in use, health check failed" }
    } else {
        Write-B1Info "Reload Backend HTTP 3551 - stopped"
    }
    if (Test-TcpPort -Port 80) { Write-B1Ok "XMPP + matchmaker port 80 - listening ($(Get-PortListenerText -Port 80))" }
    else { Write-B1Info "XMPP + matchmaker port 80 - not listening" }
    $udp = @(Get-NetUDPEndpoint -LocalPort 7777 -ErrorAction SilentlyContinue)
    if ($udp.Count -gt 0) { Write-B1Ok "Erbium gameserver UDP 7777 - listening" }
    else { Write-B1Info "Erbium gameserver UDP 7777 - not running (started by Erbium.dll inside Fortnite)" }
}

function New-LocalAccount {
    if (-not (Test-TcpPort -Port 27017)) {
        Write-B1Info "MongoDB is not running; starting it for account creation."
        Start-Mongo
    }
    $emailVal = $Email
    if (-not $emailVal) { $emailVal = (Read-Host "Account email").Trim() }
    $userVal = $Username
    if (-not $userVal) { $userVal = (Read-Host "In-game username").Trim() }
    $passVal = $Password
    if (-not $passVal) {
        $secure = Read-Host "Password (min 4 characters)" -AsSecureString
        $bstr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
        try { $passVal = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($bstr) }
        finally { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($bstr) }
    }
    $node = Get-NodeExe -PreferDir $script:Layout.NodeDir
    if (-not $node) { throw "node.exe not found. Run setup to install the portable runtime." }
    $helper = Join-Path $PSScriptRoot "reload-create-account.js"
    $env:STARLESS_ACCOUNT_PASSWORD = $passVal
    Push-Location $script:Layout.ReloadDir
    try {
        & $node $helper $emailVal $userVal
        $code = $LASTEXITCODE
    } finally {
        Pop-Location
        Remove-Item Env:\STARLESS_ACCOUNT_PASSWORD -ErrorAction SilentlyContinue
    }
    if ($code -ne 0) { throw "Account creation failed (exit $code)." }
    Write-B1Ok "Account created for $emailVal"
}

function Show-Help {
    @"
Starless B1 - local 13.40 server kit (Erbium + Reload Backend + Tellurium + MongoDB)

Usage: .\tools\b1\starless-b1.ps1 <command> [options]

Commands:
  setup            Clone, build and configure all components (first run downloads ~550 MB: MongoDB + Node.js)
  build            Rebuild Erbium/Tellurium DLLs and copy them to dist\
  start            Start MongoDB and Reload Backend
  stop             Stop Reload Backend and MongoDB
  restart          stop + start
  status           Show components and service status
  create-account   Create a local backend account (-Email, -Username, optional -Password)
  help             Show this help

Options:
  -B1Root <dir>    Kit directory (default: <workspace>\starless-b1, or STARLESS_B1_ROOT)
  -SkipBuild       Skip the C++ build during setup
  -Email, -Username, -Password   Values for create-account (prompted when omitted)

The kit lives outside the git repository; nothing from the third-party components is
committed to or redistributed with Starless.
"@ | Write-Host
}

try {
    switch ($Command) {
        "setup" { Invoke-Setup }
        "build" { Invoke-ComponentBuild; Write-VersionsFile }
        "start" { Start-All }
        "stop" { Stop-All }
        "restart" { Stop-All; Start-Sleep -Milliseconds 500; Start-All }
        "status" { Show-Status }
        "create-account" { New-LocalAccount }
        "help" { Show-Help }
    }
} catch {
    Write-Host ""
    Write-Host "ERROR: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}

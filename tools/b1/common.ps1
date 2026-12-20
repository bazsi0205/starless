# Starless B1 - shared helpers for the local 13.40 server kit.
# ASCII only on purpose: Windows PowerShell 5.1 reads BOM-less files as ANSI.

function Write-B1Step([string]$Message) { Write-Host "==> $Message" -ForegroundColor Cyan }
function Write-B1Ok([string]$Message) { Write-Host "  [ok] $Message" -ForegroundColor Green }
function Write-B1Info([string]$Message) { Write-Host "  $Message" }
function Write-B1Warn([string]$Message) { Write-Host "  [!] $Message" -ForegroundColor Yellow }

function Get-StarlessB1Root {
    param([string]$Override)
    if ($Override) { return [System.IO.Path]::GetFullPath($Override) }
    if ($env:STARLESS_B1_ROOT) { return [System.IO.Path]::GetFullPath($env:STARLESS_B1_ROOT) }
    $repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
    return [System.IO.Path]::GetFullPath((Join-Path (Split-Path -Parent $repoRoot) "starless-b1"))
}

function Get-B1Layout {
    param([string]$Override)
    $root = Get-StarlessB1Root -Override $Override
    [pscustomobject]@{
        Root         = $root
        Components   = Join-Path $root "components"
        MongoDir     = Join-Path $root "components\mongodb"
        MongoExe     = Join-Path $root "components\mongodb\bin\mongod.exe"
        ErbiumDir    = Join-Path $root "components\erbium"
        TelluriumDir = Join-Path $root "components\tellurium"
        ReloadDir    = Join-Path $root "components\reload-backend"
        NodeDir      = Join-Path $root "components\node22"
        NodeExe      = Join-Path $root "components\node22\node.exe"
        NpmCmd       = Join-Path $root "components\node22\npm.cmd"
        DataDir      = Join-Path $root "data\mongodb"
        LogsDir      = Join-Path $root "logs"
        RunDir       = Join-Path $root "run"
        DownloadsDir = Join-Path $root "downloads"
        DistDir      = Join-Path $root "dist"
    }
}

function Test-TcpPort {
    param([int]$Port, [string]$TargetHost = "127.0.0.1", [int]$TimeoutMs = 600)
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $async = $client.BeginConnect($TargetHost, $Port, $null, $null)
        if (-not $async.AsyncWaitHandle.WaitOne($TimeoutMs, $false)) { return $false }
        $client.EndConnect($async)
        return $true
    } catch {
        return $false
    } finally {
        $client.Close()
    }
}

function Get-PortListenerText {
    param([int]$Port)
    $result = @()
    try {
        $conns = @(Get-NetTCPConnection -State Listen -LocalPort $Port -ErrorAction Stop)
        foreach ($c in $conns) {
            $p = Get-Process -Id $c.OwningProcess -ErrorAction SilentlyContinue
            if ($p) { $result += "$($p.ProcessName) (PID $($c.OwningProcess))" }
            else { $result += "PID $($c.OwningProcess)" }
        }
    } catch { }
    return (($result | Select-Object -Unique) -join ", ")
}

function Get-B1TrackedProcess {
    param([string]$PidFile, [string[]]$ExpectedName)
    if (-not (Test-Path $PidFile)) { return $null }
    $raw = (Get-Content $PidFile -ErrorAction SilentlyContinue | Select-Object -First 1)
    $procId = 0
    if (-not [int]::TryParse((("" + $raw).Trim()), [ref]$procId)) { return $null }
    $proc = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if (-not $proc) { return $null }
    if ($ExpectedName -and ($ExpectedName -notcontains $proc.ProcessName)) { return $null }
    return $proc
}

function Show-B1LogTail {
    param([string]$Path, [int]$Lines = 12)
    if (Test-Path $Path) {
        Write-Host "  --- $Path (last $Lines lines) ---" -ForegroundColor DarkGray
        Get-Content $Path -Tail $Lines -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  $_" -ForegroundColor DarkGray }
    }
}

function Get-NodeExe {
    param([string]$PreferDir)
    if ($PreferDir) {
        $bundled = Join-Path $PreferDir "node.exe"
        if (Test-Path $bundled) { return $bundled }
    }
    $cmd = Get-Command node -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $fallback = Join-Path $env:ProgramFiles "nodejs\node.exe"
    if (Test-Path $fallback) { return $fallback }
    return $null
}

function Get-NpmCmd {
    param([string]$PreferDir)
    if ($PreferDir) {
        $bundled = Join-Path $PreferDir "npm.cmd"
        if (Test-Path $bundled) { return $bundled }
    }
    $cmd = Get-Command npm.cmd -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $fallback = Join-Path $env:ProgramFiles "nodejs\npm.cmd"
    if (Test-Path $fallback) { return $fallback }
    return $null
}

# Start a hidden background process that is fully detached from the caller.
# WMI is used on purpose: Windows PowerShell 5.1's Start-Process lets the child
# inherit the caller's stdout/stderr pipe handles, so anyone piping or
# redirecting b1.cmd output (e.g. "b1.cmd start | Tee-Object ...") would wait
# for the long-running server to exit. Win32_Process.Create inherits nothing.
function Start-B1Detached {
    param([string]$FilePath, [string]$Arguments = "", [string]$WorkingDirectory = "")
    $startup = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }
    $cmdLine = '"' + $FilePath + '"'
    if ($Arguments) { $cmdLine = $cmdLine + ' ' + $Arguments }
    $res = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
        CommandLine = $cmdLine
        CurrentDirectory = $WorkingDirectory
        ProcessStartupInformation = $startup
    } -ErrorAction Stop
    if ($res.ReturnValue -ne 0) {
        throw "Could not start background process $FilePath (Win32_Process.Create returned $($res.ReturnValue))."
    }
    return [int]$res.ProcessId
}

# Kill a process and all of its children (the backend runs under a small cmd.exe launcher).
function Stop-B1Tree {
    param([int]$ProcessId)
    $taskkill = Join-Path $env:SystemRoot "System32\taskkill.exe"
    if (Test-Path $taskkill) {
        & $taskkill /PID $ProcessId /T /F *> $null
    } else {
        Stop-Process -Id $ProcessId -Force -ErrorAction SilentlyContinue
    }
}

function Get-MsBuildExe {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vswhere) {
        $found = & $vswhere -latest -products * -requires Microsoft.Component.MSBuild -find "MSBuild\**\Bin\MSBuild.exe" 2>$null | Select-Object -First 1
        if ($found -and (Test-Path $found)) { return $found }
    }
    $candidates = @(
        "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\MSBuild\Current\Bin\MSBuild.exe",
        "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\MSBuild\Current\Bin\MSBuild.exe",
        "C:\Program Files\Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\MSBuild.exe",
        "C:\Program Files\Microsoft Visual Studio\2022\Professional\MSBuild\Current\Bin\MSBuild.exe"
    )
    foreach ($c in $candidates) { if (Test-Path $c) { return $c } }
    return $null
}

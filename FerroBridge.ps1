<#
FerroBridge launcher - starts the offline Ferrite dedicated server and the
Rust New Engine client under Intel SDE, then cleans up.

Found, researched and documented by Vortex Systems.

Offline use only: Easy Anti-Cheat is never started by this script. Do not use
an SDE-instrumented client with EAC or against EAC-protected servers.

Double-click FerroBridge.cmd, or run:
  powershell -NoProfile -ExecutionPolicy Bypass -File FerroBridge.ps1 [-GameDir <path>] [-SdeExe <path>]
#>
param(
  [string]$GameDir = 'I:\SteamLibrary\steamapps\common\RustStaging',
  [string]$SdeExe = '',
  [int]$Port = 28015,
  [int]$Seed = 12345,
  [int]$WorldSize = 1000,
  [int]$MaxPlayers = 8,
  [string]$Identity = 'ferrobridge',
  [string]$Hostname = 'FerroBridge',
  [string]$Level = 'Procedural Map',
  [string]$DataDir = (Join-Path $env:LOCALAPPDATA 'FerroBridge'),
  [switch]$NoServer,
  [switch]$NoClient,
  [switch]$KeepServer,
  [int]$ServerWaitSec = 180
)
$ErrorActionPreference = 'Stop'

function Say([string]$m) { Write-Host ("[{0}] {1}" -f (Get-Date).ToString('HH:mm:ss'), $m) }

Say 'FerroBridge v1.1.0 launcher - Rust New Engine (Ferrite) offline on Ivy Bridge and other x86-64-v2 CPUs'
Say 'EAC is never started. Offline servers only.'

$client = Join-Path $GameDir 'RustClient.exe'
$server = Join-Path $GameDir 'server\RustDedicated.exe'
if (-not $NoClient -and -not (Test-Path -LiteralPath $client)) {
  throw ("RustClient.exe not found in '{0}'. Use -GameDir <RustStaging folder>." -f $GameDir)
}
if (-not $NoServer -and -not (Test-Path -LiteralPath $server)) {
  throw ("RustDedicated.exe not found at '{0}'. Use -GameDir <RustStaging folder>." -f $server)
}

$eac = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'EasyAntiCheat*' }
if ($eac) {
  throw ("Easy Anti-Cheat is running ({0}). Close it before using FerroBridge." -f (($eac | ForEach-Object { $_.ProcessName } | Select-Object -Unique) -join ', '))
}

# Informational only - nothing here is a whitelist. See docs/HARDWARE_SUPPORT.md.
try {
  $cpu = Get-CimInstance Win32_Processor -ErrorAction Stop | Select-Object -First 1 -ExpandProperty Name
  if ($cpu) { Say ("Detected CPU: {0}" -f $cpu.Trim()) }
  $gpus = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue |
    Where-Object { $_.Name -and $_.Name -notmatch 'Basic Display|Remote' } |
    ForEach-Object { '{0} (driver {1})' -f $_.Name, $_.DriverVersion })
  if ($gpus.Count -gt 0) { Say ("Detected GPU: {0}" -f ($gpus -join '; ')) }
} catch { }

New-Item -ItemType Directory -Force -Path $DataDir, (Join-Path $DataDir 'userdata'), (Join-Path $DataDir 'work') | Out-Null
$serverLog = Join-Path $DataDir 'server.log'
$serverPidFile = Join-Path $DataDir 'server.pid'

$sde = ''
if (-not $NoClient) {
  $cands = @()
  if ($SdeExe) { $cands += $SdeExe }
  if ($env:FERROBRIDGE_SDE) { $cands += $env:FERROBRIDGE_SDE }
  if ($env:SDE_EXE) { $cands += $env:SDE_EXE }
  $cands += (Join-Path $PSScriptRoot 'sde*\sde.exe')
  $cands += 'C:\sde\sde.exe', 'C:\sde*\sde.exe', 'I:\sde\sde.exe', 'I:\sde*\sde.exe'
  foreach ($c in $cands) {
    $hit = Get-Item -Path $c -ErrorAction SilentlyContinue | Where-Object { -not $_.PSIsContainer } | Select-Object -First 1
    if ($hit) { $sde = $hit.FullName; break }
  }
  if (-not $sde) {
    throw 'Intel SDE not found. Pass -SdeExe <path\to\sde.exe>, set FERROBRIDGE_SDE, or place it at C:\sde\sde.exe (SDE 10.17.0 is an external Intel download, not included in this repo).'
  }
  Say ("SDE: {0}" -f $sde)
}

$startedServer = $false
$serverProc = $null
if (-not $NoServer) {
  $bound = Get-NetUDPEndpoint -LocalPort $Port -ErrorAction SilentlyContinue
  if ($bound) {
    Say ("UDP port {0} is already in use - reusing the running server (not started or stopped by FerroBridge)." -f $Port)
  } else {
    if (Test-Path -LiteralPath $serverLog) { Remove-Item -LiteralPath $serverLog -Force -ErrorAction SilentlyContinue }
    # FERRITE_RUSTBOOT_OFFLINE=1 installs the host's OfflineSteamAuth prefix so offline clients pass auth.
    $env:FERRITE_RUSTBOOT_OFFLINE = '1'
    $argStr = '--no-online-backends --user-data "' + (Join-Path $DataDir 'userdata') + '" --content-folder "' + $GameDir + '" --log "' + $serverLog + '" --log-level info -batchmode -nosteam -insecure' +
      ' +server.port ' + $Port + ' +server.identity ' + $Identity + ' +server.hostname ' + $Hostname +
      ' +server.seed ' + $Seed + ' +server.worldsize ' + $WorldSize + ' +server.maxplayers ' + $MaxPlayers +
      ' +server.saveinterval 120 +server.level "' + $Level + '"'
    Say ("Starting offline server on UDP {0} (first start generates a small world, ~20 s)..." -f $Port)
    $serverProc = Start-Process -FilePath $server -ArgumentList $argStr -WorkingDirectory (Join-Path $DataDir 'work') -PassThru -WindowStyle Hidden `
      -RedirectStandardOutput (Join-Path $DataDir 'server-out.txt') -RedirectStandardError (Join-Path $DataDir 'server-err.txt')
    $serverProc.Id | Set-Content -Encoding ASCII -LiteralPath $serverPidFile
    $startedServer = $true
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $ok = $false
    while ($sw.Elapsed.TotalSeconds -lt $ServerWaitSec) {
      Start-Sleep -Milliseconds 500
      if ($serverProc.HasExited) { break }
      if ((Test-Path -LiteralPath $serverLog) -and (Select-String -LiteralPath $serverLog -Pattern 'Server startup complete' -Quiet -ErrorAction SilentlyContinue)) { $ok = $true; break }
    }
    if (-not $ok) {
      $tail = ''
      if (Test-Path -LiteralPath $serverLog) { $tail = (Get-Content -LiteralPath $serverLog -Tail 12 -ErrorAction SilentlyContinue) -join "`n" }
      if ($startedServer -and -not $serverProc.HasExited) { try { Stop-Process -Id $serverProc.Id -Force -ErrorAction SilentlyContinue } catch {} }
      throw ("Server did not reach 'Server startup complete' within {0} s.`nLast log lines:`n{1}" -f $ServerWaitSec, $tail)
    }
    Say ("Server ready: PID {0}, UDP {1}, log {2}" -f $serverProc.Id, $Port, $serverLog)
  }
}

if ($NoClient) {
  Say 'Server-only mode (-NoClient): the server stays running in the background.'
  exit 0
}

try {
  $env:VK_LOADER_LAYERS_DISABLE = 'VK_LAYER_MEDAL_CAPTURE_V2'
  Say 'Starting client under Intel SDE. First boot to the main menu takes about 4.5-6 minutes.'
  Say ("JOIN: PLAY -> server browser -> SEARCH -> type 127.0.0.1:{0} -> Enter" -f $Port)
  Say 'Wake up: press Space. The "Missing vendor list" overlay is harmless. Bear deaths are normal on the default world.'
  $logDir = Join-Path $GameDir 'local\logs'
  $before = @{}
  Get-ChildItem -LiteralPath $logDir -Filter 'client-*.log' -ErrorAction SilentlyContinue | ForEach-Object { $before[$_.Name] = $true }
  $sdeArgs = @('-hsw', '-sync_avx512_state', '0', '-chip_check_disable', '1', '--', $client)
  $proc = Start-Process -FilePath $sde -ArgumentList $sdeArgs -WorkingDirectory $GameDir -NoNewWindow -PassThru
  $sw = [Diagnostics.Stopwatch]::StartNew()
  $logFile = $null
  $lastStage = ''
  $menu = $false
  $pos = [long]0
  while (-not $proc.HasExited) {
    Start-Sleep -Seconds 2
    if (-not $logFile) {
      $cand = Get-ChildItem -LiteralPath $logDir -Filter 'client-*.log' -ErrorAction SilentlyContinue |
        Where-Object { -not $before.ContainsKey($_.Name) } | Sort-Object LastWriteTime -Descending | Select-Object -First 1
      if ($cand) { $logFile = $cand.FullName }
    }
    if ($logFile -and (Test-Path -LiteralPath $logFile)) {
      try {
        $fs = New-Object IO.FileStream($logFile, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
        try {
          $fs.Seek($pos, [IO.SeekOrigin]::Begin) | Out-Null
          $sr = New-Object IO.StreamReader($fs)
          $chunk = $sr.ReadToEnd()
          $pos = $fs.Position
          $sr.Dispose()
        } finally { $fs.Dispose() }
        if ($chunk) {
          foreach ($line in ($chunk -split "`r?`n")) {
            if ($line -match '\[Bootstrap\] (.+)$' -and $line -notmatch 'DONE!') {
              $st = $Matches[1].Trim()
              if ($st -ne $lastStage) {
                $lastStage = $st
                Say ("boot: {0}  (t={1:n0}s)" -f $st, $sw.Elapsed.TotalSeconds)
              }
            }
            if (-not $menu -and $line -match '\[Bootstrap\] Done\s*$') {
              $menu = $true
              Say ("MAIN MENU REACHED after {0:n0}s" -f $sw.Elapsed.TotalSeconds)
              Say ("JOIN: PLAY -> SEARCH -> 127.0.0.1:{0} -> Enter" -f $Port)
            }
          }
        }
      } catch { }
    }
  }
  Say ("Client exited (code {0}) after {1:n0}s." -f $proc.ExitCode, $sw.Elapsed.TotalSeconds)
} finally {
  if ($startedServer) {
    if ($KeepServer) {
      Say ("Server left running (PID {0}, -KeepServer)." -f $serverProc.Id)
    } else {
      Say 'Stopping the server started by FerroBridge...'
      if ($serverProc -and -not $serverProc.HasExited) {
        try { Stop-Process -Id $serverProc.Id -Force -ErrorAction SilentlyContinue } catch { }
      }
      Remove-Item -LiteralPath $serverPidFile -Force -ErrorAction SilentlyContinue
    }
  }
}
Say 'Done.'

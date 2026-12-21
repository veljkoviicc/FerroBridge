param(
  [string]$Base = 'C:\compat-research',
  [string]$OutDir = 'C:\compat-research\phase4-local-server',
  [string]$GameDir = 'I:\SteamLibrary\steamapps\common\RustStaging',
  [int]$TimeoutSec = 5400,
  [string]$ConfigName = 'hsw_opt_nomedal_p4stay'
)
# Offline-only client launch under Intel SDE (no Steam, no EAC, direct RustClient.exe).
# Unlike the phase 3 script this one does NOT stop at the menu: it keeps sampling until
# the stop file ($OutDir\stop-client) appears or the timeout expires.
$ErrorActionPreference = 'Continue'
$sde = Join-Path $Base 'sde-external-10.17.0-2026-12-02-win\sde.exe'
$client = Join-Path $GameDir 'RustClient.exe'
$logDir = Join-Path $GameDir 'local\logs'
$samplesCsv = Join-Path $OutDir "PHASE4_CLIENT_SAMPLES_$ConfigName.csv"
$outFile = Join-Path $OutDir "client-p4-$ConfigName-stdout.txt"
$errFile = Join-Path $OutDir "client-p4-$ConfigName-stderr.txt"
$consoleLog = Join-Path $OutDir 'p4-client-console.txt'
$stopFile = Join-Path $OutDir 'stop-client'
if (Test-Path $stopFile) { Remove-Item $stopFile -Force }

$env:VK_LOADER_LAYERS_DISABLE = 'VK_LAYER_MEDAL_CAPTURE_V2'
$existingLogs = @{}
Get-ChildItem $logDir -Filter 'client-*.log' -ErrorAction SilentlyContinue | ForEach-Object { $existingLogs[$_.Name] = $true }

function Say($msg) {
  $line = ("[{0}] {1}" -f (Get-Date).ToString('HH:mm:ss.fff'), $msg)
  Write-Output $line
  Add-Content -LiteralPath $consoleLog -Value $line -Encoding UTF8
}
Set-Content -LiteralPath $consoleLog -Value "LAUNCH $(Get-Date -Format o) config=$ConfigName" -Encoding UTF8

$sw = [Diagnostics.Stopwatch]::StartNew()
$sdeArgs = @('-hsw', '-sync_avx512_state', '0', '-chip_check_disable', '1', '--', $client)
Say ("LAUNCH args={0}" -f ($sdeArgs -join ' '))
$proc = Start-Process -FilePath $sde -ArgumentList $sdeArgs -WorkingDirectory $GameDir `
  -RedirectStandardOutput $outFile -RedirectStandardError $errFile -PassThru

$samples = New-Object System.Collections.Generic.List[object]
$newLog = $null
$reachedMenu = $false
$peakWs = 0.0
$lastStage = ''
$sampleNo = 0

while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec) {
  Start-Sleep -Seconds 5
  $rc = Get-Process -Name 'RustClient' -ErrorAction SilentlyContinue | Select-Object -First 1
  $ws = if ($rc) { [math]::Round($rc.WorkingSet64 / 1MB, 1) } else { 0.0 }
  $priv = if ($rc) { [math]::Round($rc.PrivateMemorySize64 / 1MB, 1) } else { 0.0 }
  $th = if ($rc) { $rc.Threads.Count } else { 0 }
  if ($ws -gt $peakWs) { $peakWs = $ws }
  $cpuPct = $null
  $c = Get-Counter '\Processor Information(_Total)\% Processor Utility' -SampleInterval 1 -MaxSamples 1 -ErrorAction SilentlyContinue
  if ($c) { $cpuPct = [math]::Round($c.CounterSamples[0].CookedValue, 2) }
  $sampleNo++
  $samples.Add([pscustomobject]@{
    elapsed_s = [math]::Round($sw.Elapsed.TotalSeconds, 1)
    timestamp = (Get-Date).ToString('HH:mm:ss')
    ws_mb = $ws
    private_mb = $priv
    threads = $th
    cpu_util_pct = $cpuPct
  })

  if (-not $newLog) {
    $cand = Get-ChildItem $logDir -Filter 'client-*.log' -ErrorAction SilentlyContinue |
      Where-Object { -not $existingLogs.ContainsKey($_.Name) -and $_.Name -notmatch '\.stderr\.log$' } |
      Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($cand) { $newLog = $cand.FullName; Say ("NEW_LOG={0}" -f $newLog) }
  }

  if ($newLog -and (Test-Path $newLog)) {
    $tail = Get-Content $newLog -Tail 3 -ErrorAction SilentlyContinue
    if ($tail) {
      $stage = ($tail | Where-Object { $_ -match '\[Bootstrap\]' } | Select-Object -Last 1)
      if ($stage -and $stage -ne $lastStage) { $lastStage = $stage; Say ("STAGE {0}" -f $stage) }
    }
    if (-not $reachedMenu) {
      $txt = Get-Content $newLog -ErrorAction SilentlyContinue
      if ($txt | Where-Object { $_ -cmatch '\[Bootstrap\] Done$' }) {
        $reachedMenu = $true
        Say ("MENU_REACHED elapsed={0:n1}s" -f $sw.Elapsed.TotalSeconds)
      }
    }
  }

  if (Test-Path $stopFile) { Say ("STOP_FILE elapsed={0:n1}s" -f $sw.Elapsed.TotalSeconds); break }
  if ($proc.HasExited -and -not $rc) { Say ("PROCESS_EXITED exit={0} elapsed={1:n1}s" -f $proc.ExitCode, $sw.Elapsed.TotalSeconds); break }
}

$samples | Export-Csv -LiteralPath $samplesCsv -NoTypeInformation -Encoding UTF8
Say ("SUMMARY reached_menu={0} elapsed_s={1:n1} peak_ws_mb={2} samples={3}" -f $reachedMenu, $sw.Elapsed.TotalSeconds, $peakWs, $samples.Count)
if (-not $proc.HasExited) {
  taskkill /PID $proc.Id /T /F 2>&1 | Out-Null
  Say ("CLEANUP stopped SDE tree PID={0}" -f $proc.Id)
}

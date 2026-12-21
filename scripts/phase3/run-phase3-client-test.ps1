param(
  [string]$Base = 'C:\compat-research',
  [string]$GameDir = 'I:\SteamLibrary\steamapps\common\RustStaging',
  [int]$TimeoutSec = 360,
  [switch]$DisableMedalLayer = $true,
  [string]$ConfigName = 'hsw_opt_nomedal'
)
$ErrorActionPreference = 'Continue'
$sde = Join-Path $Base 'sde-external-10.17.0-2026-12-02-win\sde.exe'
$client = Join-Path $GameDir 'RustClient.exe'
$logDir = Join-Path $GameDir 'local\logs'
$sampleCsv = Join-Path $Base "PHASE3_CLIENT_SAMPLES_$ConfigName.csv"
$outFile = Join-Path $Base "client-p3-$ConfigName-stdout.txt"
$errFile = Join-Path $Base "client-p3-$ConfigName-stderr.txt"

if ($DisableMedalLayer) {
  $env:VK_LOADER_LAYERS_DISABLE = 'VK_LAYER_MEDAL_CAPTURE_V2'
  Write-Output "ENV: VK_LOADER_LAYERS_DISABLE=$env:VK_LOADER_LAYERS_DISABLE"
} else {
  Remove-Item Env:VK_LOADER_LAYERS_DISABLE -ErrorAction SilentlyContinue
}

$existingLogs = @{}
Get-ChildItem $logDir -Filter 'client-*.log' -ErrorAction SilentlyContinue | ForEach-Object { $existingLogs[$_.Name] = $true }

$launchTime = Get-Date
$sw = [Diagnostics.Stopwatch]::StartNew()
$sdeArgs = @('-hsw', '-sync_avx512_state', '0', '-chip_check_disable', '1', '--', $client)
Write-Output ("LAUNCH {0} config={1} args={2}" -f $launchTime.ToString('HH:mm:ss.fff'), $ConfigName, ($sdeArgs -join ' '))

$proc = Start-Process -FilePath $sde -ArgumentList $sdeArgs -WorkingDirectory $GameDir `
  -RedirectStandardOutput $outFile -RedirectStandardError $errFile -PassThru

$samples = New-Object System.Collections.Generic.List[object]
$newLog = $null
$reachedMenu = $false
$doneTime = $null
$bootstrapDoneLine = $null
$peakWs = 0.0
$peakThreads = 0
$medalSeen = $null
$vulkanLine = $null

while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec) {
  Start-Sleep -Seconds 5
  $rc = Get-Process -Name 'RustClient' -ErrorAction SilentlyContinue | Select-Object -First 1
  $ws = if ($rc) { [math]::Round($rc.WorkingSet64 / 1MB, 1) } else { 0.0 }
  $th = if ($rc) { $rc.Threads.Count } else { 0 }
  if ($ws -gt $peakWs) { $peakWs = $ws }
  if ($th -gt $peakThreads) { $peakThreads = $th }

  $cpuPct = $null
  $c = Get-Counter '\Processor Information(_Total)\% Processor Utility' -SampleInterval 1 -MaxSamples 1 -ErrorAction SilentlyContinue
  if ($c) { $cpuPct = [math]::Round($c.CounterSamples[0].CookedValue, 2) }

  $samples.Add([pscustomobject]@{
    elapsed_s = [math]::Round($sw.Elapsed.TotalSeconds, 1)
    timestamp = (Get-Date).ToString('HH:mm:ss')
    ws_mb = $ws
    threads = $th
    cpu_util_pct = $cpuPct
  })

  if (-not $newLog) {
    $cand = Get-ChildItem $logDir -Filter 'client-*.log' -ErrorAction SilentlyContinue |
      Where-Object { -not $existingLogs.ContainsKey($_.Name) -and $_.Name -notmatch '\.stderr\.log$' } |
      Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($cand) {
      $newLog = $cand.FullName
      Write-Output ("[{0:n1}s] NEW_LOG={1}" -f $sw.Elapsed.TotalSeconds, $newLog)
    }
  }

  if ($newLog -and (Test-Path $newLog)) {
    $txt = Get-Content $newLog -ErrorAction SilentlyContinue
    if (-not $vulkanLine) {
      $vl = $txt | Where-Object { $_ -match 'ferrite-client: NVIDIA' } | Select-Object -First 1
      if ($vl) { $vulkanLine = $vl; Write-Output ("[{0:n1}s] VULKAN: {1}" -f $sw.Elapsed.TotalSeconds, $vl) }
    }
    if ($null -eq $medalSeen) {
      $il = $txt | Where-Object { $_ -match 'implicit Vulkan layers' } | Select-Object -First 1
      if ($il) {
        $medalSeen = ($il -match 'MEDAL')
        Write-Output ("[{0:n1}s] LAYERS: {1}" -f $sw.Elapsed.TotalSeconds, $il)
      }
    }
    # Match exact final [Bootstrap] Done (case-sensitive, NOT [Bootstrap] DONE!)
    $doneMatch = $txt | Where-Object { $_ -cmatch '\[Bootstrap\] Done$' } | Select-Object -First 1
    if ($doneMatch) {
      $reachedMenu = $true
      $doneTime = $sw.Elapsed.TotalSeconds
      $bootstrapDoneLine = $doneMatch
      Write-Output ("[{0:n1}s] MENU_REACHED: {1}" -f $doneTime, $doneMatch)
      # Wait 5s more to capture '[Bootstrap] completed in Xs'
      Start-Sleep -Seconds 5
      break
    }
  }

  if ($proc.HasExited -and -not $rc) {
    Write-Output ("[{0:n1}s] PROCESS_EXITED exit={1}" -f $sw.Elapsed.TotalSeconds, $proc.ExitCode)
    break
  }
}

$samples | Export-Csv -LiteralPath $sampleCsv -NoTypeInformation -Encoding UTF8

$completedLine = $null
$tier0Line = $null
if ($newLog -and (Test-Path $newLog)) {
  $finalTxt = Get-Content $newLog -ErrorAction SilentlyContinue
  $completedLine = $finalTxt | Where-Object { $_ -match '\[Bootstrap\] completed in' } | Select-Object -First 1
  $tier0Line = $finalTxt | Where-Object { $_ -match 'Bootstrap Tier0 done in' } | Select-Object -First 1
  Write-Output "=== KEY MILESTONES ==="
  $finalTxt | Where-Object { $_ -match 'Vulkan|implicit Vulkan|Bootstrap Startup|done in|\[Bootstrap\] Done|completed in|Error|Exception' } | Select-Object -First 40 | ForEach-Object { Write-Output $_ }
}

Write-Output "=== SUMMARY ==="
Write-Output ("config={0} reached_menu={1} elapsed_s={2:n1} peak_ws_mb={3} peak_threads={4} medal_in_layers={5}" -f $ConfigName, $reachedMenu, $sw.Elapsed.TotalSeconds, $peakWs, $peakThreads, $medalSeen)
if ($completedLine) { Write-Output "COMPLETED_LINE: $completedLine" }
if ($tier0Line) { Write-Output "TIER0_LINE: $tier0Line" }
Write-Output "SAMPLES_CSV: $sampleCsv (rows=$($samples.Count))"

# Cleanly terminate the offline test process tree so it doesn't linger orphaned
if (-not $proc.HasExited) {
  taskkill /PID $proc.Id /T /F 2>&1 | Out-Null
  Write-Output "CLEANUP: stopped test SDE process tree PID=$($proc.Id)"
}

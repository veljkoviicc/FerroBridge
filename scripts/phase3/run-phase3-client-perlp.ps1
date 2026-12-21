param(
  [string]$Base = 'C:\compat-research',
  [string]$GameDir = 'I:\SteamLibrary\steamapps\common\RustStaging',
  [int]$TimeoutSec = 600,
  [switch]$DisableMedalLayer = $true,
  [string]$ConfigName = 'hsw_opt_nomedal_perlp'
)
# Offline-only compatibility test: launches RustClient.exe directly under Intel SDE.
# Never goes through Steam launch wrapper or Easy Anti-Cheat (EAC is not started).
$ErrorActionPreference = 'Continue'
$sde = Join-Path $Base 'sde-external-10.17.0-2026-12-02-win\sde.exe'
$client = Join-Path $GameDir 'RustClient.exe'
$logDir = Join-Path $GameDir 'local\logs'
$samplesCsv = Join-Path $Base "PHASE3_CLIENT_PERLP_SAMPLES_$ConfigName.csv"
$perlpCsv = Join-Path $Base "PHASE3_CLIENT_PERLP_CPU_$ConfigName.csv"
$outFile = Join-Path $Base "client-p3-$ConfigName-stdout.txt"
$errFile = Join-Path $Base "client-p3-$ConfigName-stderr.txt"

if ($DisableMedalLayer) {
  $env:VK_LOADER_LAYERS_DISABLE = 'VK_LAYER_MEDAL_CAPTURE_V2'
  Write-Output "ENV: VK_LOADER_LAYERS_DISABLE=$env:VK_LOADER_LAYERS_DISABLE"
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
$perLp = New-Object System.Collections.Generic.List[object]
$newLog = $null
$reachedMenu = $false
$doneTime = $null
$peakWs = 0.0
$prevProcCpu = $null
$prevProcT = $null
$sampleNo = 0

while ($sw.Elapsed.TotalSeconds -lt $TimeoutSec) {
  Start-Sleep -Seconds 5
  $rc = Get-Process -Name 'RustClient' -ErrorAction SilentlyContinue | Select-Object -First 1
  $ws = if ($rc) { [math]::Round($rc.WorkingSet64 / 1MB, 1) } else { 0.0 }
  $priv = if ($rc) { [math]::Round($rc.PrivateMemorySize64 / 1MB, 1) } else { 0.0 }
  $th = if ($rc) { $rc.Threads.Count } else { 0 }
  if ($ws -gt $peakWs) { $peakWs = $ws }

  $cpuPct = $null
  $procCpuPct = $null
  $c = Get-Counter '\Processor Information(_Total)\% Processor Utility' -SampleInterval 1 -MaxSamples 1 -ErrorAction SilentlyContinue
  if ($c) { $cpuPct = [math]::Round($c.CounterSamples[0].CookedValue, 2) }
  $nowT = $sw.Elapsed.TotalSeconds
  if ($rc) {
    try {
      $pc = $rc.TotalProcessorTime.TotalMilliseconds
      if ($null -ne $prevProcCpu -and $nowT -gt $prevProcT) {
        $procCpuPct = [math]::Round(($pc - $prevProcCpu) / (($nowT - $prevProcT) * 1000) * 100 / 48, 2)
      }
      $prevProcCpu = $pc; $prevProcT = $nowT
    } catch {}
  }

  $samples.Add([pscustomobject]@{
    elapsed_s = [math]::Round($sw.Elapsed.TotalSeconds, 1)
    timestamp = (Get-Date).ToString('HH:mm:ss')
    ws_mb = $ws
    private_mb = $priv
    threads = $th
    cpu_util_pct = $cpuPct
    proc_cpu_pct_of_total = $procCpuPct
  })

  # Per-logical-processor sample
  try {
    $sampleNo++
    $stamp = (Get-Date).ToString('HH:mm:ss.fff')
    $pc = Get-Counter '\Processor(*)\% Processor Time' -SampleInterval 1 -MaxSamples 1 -ErrorAction SilentlyContinue
    if ($pc) {
      foreach ($cs in $pc.CounterSamples) {
        $inst = $cs.InstanceName
        if ($inst -match '_Total') { continue }
        $idx = ($inst -split ',')[-1]
        $perLp.Add([pscustomobject]@{
          sample = $sampleNo
          elapsed_s = [math]::Round($sw.Elapsed.TotalSeconds, 1)
          timestamp = $stamp
          instance = $idx
          pct = [math]::Round($cs.CookedValue, 2)
        })
      }
    }
  } catch {}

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
    $doneMatch = $txt | Where-Object { $_ -cmatch '\[Bootstrap\] Done$' } | Select-Object -First 1
    if ($doneMatch) {
      $reachedMenu = $true
      $doneTime = $sw.Elapsed.TotalSeconds
      Write-Output ("[{0:n1}s] MENU_REACHED: {1}" -f $doneTime, $doneMatch)
      Start-Sleep -Seconds 5
      break
    }
  }

  if ($proc.HasExited -and -not $rc) {
    Write-Output ("[{0:n1}s] PROCESS_EXITED exit={1}" -f $sw.Elapsed.TotalSeconds, $proc.ExitCode)
    break
  }
}

$samples | Export-Csv -LiteralPath $samplesCsv -NoTypeInformation -Encoding UTF8
$perLp | Export-Csv -LiteralPath $perlpCsv -NoTypeInformation -Encoding UTF8

if ($newLog -and (Test-Path $newLog)) {
  $finalTxt = Get-Content $newLog -ErrorAction SilentlyContinue
  Write-Output "=== KEY MILESTONES ==="
  $finalTxt | Where-Object { $_ -match 'Vulkan|implicit Vulkan|Bootstrap Startup|done in|\[Bootstrap\] Done|completed in' } | Select-Object -First 60 | ForEach-Object { Write-Output $_ }
}

Write-Output "=== SUMMARY ==="
Write-Output ("config={0} reached_menu={1} elapsed_s={2:n1} peak_ws_mb={3} samples={4} perlp_rows={5}" -f $ConfigName, $reachedMenu, $sw.Elapsed.TotalSeconds, $peakWs, $samples.Count, $perLp.Count)
Write-Output "SAMPLES_CSV: $samplesCsv"
Write-Output "PERLP_CSV: $perlpCsv"

if (-not $proc.HasExited) {
  taskkill /PID $proc.Id /T /F 2>&1 | Out-Null
  Write-Output "CLEANUP: stopped test SDE process tree PID=$($proc.Id)"
}

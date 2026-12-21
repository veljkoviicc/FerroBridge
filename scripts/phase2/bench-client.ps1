param(
  [string]$Base = 'C:\compat-research',
  [string]$RustDir = 'I:\SteamLibrary\steamapps\common\RustStaging',
  [string]$OutCsv,
  [string]$Mode = 'sde',            # sde | native
  [string]$ConfigName = 'future_opt',
  [string[]]$SdeArgs = @('-future','-sync_avx512_state','0','-chip_check_disable','1'),
  [int]$TimeoutSec = 420,
  [string]$Affinity = '0'           # optional hex mask applied to launcher process at start (inherited)
)
$ErrorActionPreference = 'Stop'
$sde = Join-Path $Base 'sde-external-10.17.0-2026-12-02-win\sde.exe'
$client = Join-Path $RustDir 'RustClient.exe'
$logsDir = Join-Path $RustDir 'local\logs'
$start = Get-Date
$outFile = Join-Path $Base ("client-$Mode-$ConfigName-stdout.txt")
$errFile = Join-Path $Base ("client-$Mode-$ConfigName-stderr.txt")
if ($Mode -eq 'sde') {
  $exe = $sde
  $argList = @($SdeArgs) + @('--', $client)
} else {
  $exe = $client
  $argList = @()
}
$spHash = @{ FilePath = $exe; WorkingDirectory = $RustDir; PassThru = $true; WindowStyle = 'Hidden'; RedirectStandardOutput = $outFile; RedirectStandardError = $errFile }
if ($argList.Count -gt 0) { $spHash['ArgumentList'] = $argList }
$proc = Start-Process @spHash
if ($Affinity -and $Affinity -ne '0') {
  try { $proc.ProcessorAffinity = [IntPtr][Convert]::ToInt64($Affinity,16) } catch { Write-Warning "affinity: $_" }
}
$done = $false; $lastLog = ''; $bootstrapSec = $null; $peakWs = 0; $maxThreads = 0; $cpuSamples = @(); $perfSamples = @()
$prevCpu = 0.0; $prevT = Get-Date
$deadline = $start.AddSeconds($TimeoutSec)
$logFile = $null
while ((Get-Date) -lt $deadline) {
  Start-Sleep -Milliseconds 2000
  try {
    $rc = Get-Process -Name 'RustClient' -ErrorAction SilentlyContinue
    if ($rc) {
      foreach ($p in $rc) {
        if ($p.WorkingSet64 -gt $peakWs) { $peakWs = $p.WorkingSet64 }
        if ($p.Threads.Count -gt $maxThreads) { $maxThreads = $p.Threads.Count }
        $cpu = $p.TotalProcessorTime.TotalSeconds
        $now = Get-Date
        $dt = ($now - $prevT).TotalSeconds
        if ($dt -gt 0 -and $prevCpu -gt 0) { $cpuSamples += (($cpu - $prevCpu) / $dt) }
        $prevCpu = $cpu; $prevT = $now
      }
    }
    try {
      $s = Get-Counter '\Processor Information(_Total)\% Processor Performance' -ErrorAction Stop
      $perfSamples += $s.CounterSamples[0].CookedValue
    } catch {}
    if (-not $logFile) {
      $logFile = Get-ChildItem $logsDir -Filter 'client-*.log' -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $start.AddSeconds(-2) } | Sort-Object LastWriteTime -Descending | Select-Object -First 1 -ExpandProperty FullName
    }
    if ($logFile -and (Test-Path $logFile)) {
      $tail = Get-Content $logFile -Tail 200 -ErrorAction SilentlyContinue
      if ($tail -cmatch '\[Bootstrap\] completed in ([0-9.]+)s') { $bootstrapSec = [double]$Matches[1] }
      if ($tail -cmatch '\[Bootstrap\] Done') { $done = $true; break }
    }
    if ($proc.HasExited -and -not $done) { break }
  } catch {}
}
$end = Get-Date
$elapsed = ($end - $start).TotalSeconds
# If the log reached the real "[Bootstrap] Done" line, wait briefly for the follow-up
# "[Bootstrap] completed in Xs" line, or compute bootstrap span from log timestamps.
if ($done -and $logFile -and (Test-Path $logFile)) {
  if ($null -eq $bootstrapSec) {
    Start-Sleep -Milliseconds 2500
    $tail2 = Get-Content $logFile -Tail 250 -ErrorAction SilentlyContinue
    if ($tail2 -cmatch '\[Bootstrap\] completed in ([0-9.]+)s') { $bootstrapSec = [double]$Matches[1] }
  }
  if ($null -eq $bootstrapSec) {
    $all = Get-Content $logFile -ErrorAction SilentlyContinue
    $tStart = $all | Select-String -Pattern '^(\d\d:\d\d:\d\d\.\d+)\s+Bootstrap Startup' | Select-Object -First 1
    $tDone  = $all | Select-String -Pattern '^(\d\d:\d\d:\d\d\.\d+)\s+\[Bootstrap\] Done\s*$' | Select-Object -Last 1
    if ($tStart -and $tDone) {
      $a = [TimeSpan]::Parse($tStart.Matches[0].Groups[1].Value)
      $b = [TimeSpan]::Parse($tDone.Matches[0].Groups[1].Value)
      $bootstrapSec = [math]::Round(($b - $a).TotalSeconds, 2)
    }
  }
}
# Post-timeout recovery: if the loop timed out just after the client reached the menu
# (buffered log write or slightly late detection), scan the full log for the exact markers.
if (-not $done -and $logFile -and (Test-Path $logFile)) {
  $allFull = Get-Content $logFile -ErrorAction SilentlyContinue
  if ($allFull -cmatch '\[Bootstrap\] completed in ([0-9.]+)s') { $bootstrapSec = [double]$Matches[1] }
  $doneLine = $allFull | Select-String -Pattern '^(\d\d:\d\d:\d\d\.\d+)\s+\[Bootstrap\] Done\s*$' | Select-Object -Last 1
  if ($doneLine) { $done = $true }
  if ($done -and $null -eq $bootstrapSec) {
    $tStart = $allFull | Select-String -Pattern '^(\d\d:\d\d:\d\d\.\d+)\s+Bootstrap Startup' | Select-Object -First 1
    if ($tStart -and $doneLine) {
      $a = [TimeSpan]::Parse($tStart.Matches[0].Groups[1].Value)
      $b = [TimeSpan]::Parse($doneLine.Matches[0].Groups[1].Value)
      $bootstrapSec = [math]::Round(($b - $a).TotalSeconds, 2)
      $notesSuffix = 'Done detected in post-run full-log scan'
    }
  }
}
$exitCode = $null
try { $proc.Refresh() } catch {}
if ($proc.HasExited) { try { $exitCode = $proc.ExitCode } catch { $exitCode = $null } }
if (-not $proc.HasExited) {
  try { taskkill /PID $proc.Id /T /F | Out-Null } catch {}
  Start-Sleep -Milliseconds 1000
}
$cpuPctOfTotal = $null
if ($cpuSamples.Count -gt 0) {
  $cpuPctOfTotal = [math]::Round((($cpuSamples | Measure-Object -Average).Average / 48.0) * 100.0, 1)
}
$row = [pscustomobject]@{
  experiment = if ($Mode -eq 'sde') { 'rust_client_sde' } else { 'rust_client_native' }
  method = if ($Mode -eq 'sde') { 'intel_sde_10.17.0' } else { 'native' }
  config = $ConfigName
  threads = $maxThreads
  affinity = $Affinity
  iterations = $null
  elapsed_ms = [math]::Round($elapsed*1000,0)
  ops_per_sec = $null
  bootstrap_seconds = $bootstrapSec
  reached_menu = $done
  peak_working_set_mb = [math]::Round($peakWs/1MB,0)
  avg_cpu_pct_of_48_logical = $cpuPctOfTotal
  avg_cpu_freq_perf_pct = if ($perfSamples.Count -gt 0) { [math]::Round(($perfSamples | Measure-Object -Average).Average,1) } else { $null }
  sde_args = if ($Mode -eq 'sde') { ($SdeArgs -join ' ') } else { $null }
  log_file = $logFile
  exit_code = $exitCode
  notes = ''
}
$row | Format-List | Out-Host
if ($OutCsv) {
  $exists = Test-Path $OutCsv
  $row | Export-Csv -LiteralPath $OutCsv -NoTypeInformation -Encoding UTF8 -Append:$exists
}

param(
  [string]$Base = 'C:\compat-research',
  [string]$OutCsv = (Join-Path $Base 'PHASE3_SUPPLEMENT_RESULTS.csv'),
  [string]$CpuCsv = (Join-Path $Base 'PHASE3_CPU_PER_LOGICAL.csv')
)
$ErrorActionPreference = 'Continue'
$sde = Join-Path $Base 'sde-external-10.17.0-2026-12-02-win\sde.exe'
$d = Join-Path $Base 'PHASE3_BENCHMARK_SCRIPTS'
$rows = New-Object System.Collections.Generic.List[object]

function Add-Row($experiment,$method,$config,$threads,$affinity,$iterations,$elapsedMs,$loopMs,$opsPerSec,$gbPerS,$exitCode,$sdeArgs,$notes) {
  $rows.Add([pscustomobject]@{
    phase='phase3'; experiment=$experiment; method=$method; config=$config; threads=$threads; affinity=$affinity;
    iterations=$iterations; elapsed_ms=[math]::Round($elapsedMs,1); loop_ms=if ($null -eq $loopMs) { $null } else { [math]::Round($loopMs,1) };
    ops_per_sec=if ($null -eq $opsPerSec) { $null } else { [math]::Round($opsPerSec,0) };
    gb_per_s=if ($null -eq $gbPerS) { $null } else { [math]::Round($gbPerS,2) };
    bootstrap_seconds=$null; reached_menu=$null; peak_working_set_mb=$null; avg_cpu_pct_of_48_logical=$null;
    avg_cpu_freq_perf_pct=$null; sde_args=$sdeArgs; log_file=$null; exit_code=$exitCode; notes=$notes
  })
}

function Run-Exe($experiment,$method,$config,$exePath,[string[]]$exeArgs,$threads,$affinity,$iterations,$sdeArgs,$kind,$notesExtra) {
  $sw = [Diagnostics.Stopwatch]::StartNew()
  $out = & $exePath @exeArgs 2>&1 | ForEach-Object { "$_" }
  $code = $LASTEXITCODE
  $sw.Stop()
  $raw = ($out | Where-Object { $_ -match 'iters=|threads=|membench' } | Select-Object -Last 1)
  if (-not $raw) { $raw = ($out | Select-Object -First 1) }
  $raw = "$raw".Trim()
  $loopMs = $null; $ops = $null; $gbs = $null
  if ($kind -eq 'membench64') {
    if ($raw -match 'elapsed_ms=([0-9.]+)') { $loopMs = [double]$Matches[1] }
    if ($raw -match 'gb_per_s=([0-9.]+)') { $gbs = [double]$Matches[1] }
  } elseif ($kind -eq 'loop') {
    # single-instruction loop executables print nothing; use total process elapsed_ms
    $loopMs = $null
  } elseif ($kind -eq 'mtbench') {
    if ($raw -match 'elapsed_ms=([0-9.]+)') { $loopMs = [double]$Matches[1] }
    if ($raw -match 'ops_per_sec=([0-9.]+)') { $ops = [double]$Matches[1] }
  }
  $notes = if ($notesExtra) { $notesExtra + ' | ' + $raw } else { $raw }
  Add-Row $experiment $method $config $threads $affinity $iterations $sw.Elapsed.TotalMilliseconds $loopMs $ops $gbs $code $sdeArgs $notes
  Write-Output ("{0} | {1} | {2} | exit={3} | proc_ms={4:n1} | loop_ms={5} | gb/s={6}" -f $experiment,$config,$method,$code,$sw.Elapsed.TotalMilliseconds,$loopMs,$gbs)
}

Set-Location $Base

# ---------------- 1) Fixed Pin tax vs emulation tax (5M single-instruction loops, 3 reps) ----------------
$sdeFutureTuned = @('-future','-sync_avx512_state','0','-chip_check_disable','1')
$sdeHswTuned = @('-hsw','-sync_avx512_state','0','-chip_check_disable','1')
$retExe = Join-Path $Base 't-ret42.exe'
$loopCases = @(
  @{n='t-ret42.exe';      m='native';            e=$null; c='ret42_native';              a=@()},
  @{n='t-ret42.exe';      m='intel_sde_10.17.0'; e=$sde;  c='ret42_sde_future_tuned';    a=$sdeFutureTuned},
  @{n='t-ret42.exe';      m='intel_sde_10.17.0'; e=$sde;  c='ret42_sde_hsw_tuned';       a=$sdeHswTuned},
  @{n='t-loop5-avx1.exe'; m='native';            e=$null; c='avx1_native';               a=@()},
  @{n='t-loop5-avx1.exe'; m='intel_sde_10.17.0'; e=$sde;  c='avx1_sde_future_tuned';     a=$sdeFutureTuned},
  @{n='t-loop5-avx1.exe'; m='intel_sde_10.17.0'; e=$sde;  c='avx1_sde_hsw_tuned';        a=$sdeHswTuned},
  @{n='t-loop5-avx2.exe'; m='intel_sde_10.17.0'; e=$sde;  c='avx2_sde_future_tuned';     a=$sdeFutureTuned},
  @{n='t-loop5-avx2.exe'; m='intel_sde_10.17.0'; e=$sde;  c='avx2_sde_hsw_tuned';        a=$sdeHswTuned}
)
foreach ($t in $loopCases) {
  $target = Join-Path $Base $t.n
  $sdeArgStr = ''
  if ($t.e) { $sdeArgStr = ($t.a -join ' ') }
  $iters = if ($t.n -eq 't-ret42.exe') { 1 } else { 5000000 }
  for ($rep=1; $rep -le 3; $rep++) {
    if ($t.e) {
      $fullArgs = @($t.a) + @('--', $target)
      Run-Exe 'pin_vs_emulation_tax' $t.m "$($t.c) rep$rep" $sde $fullArgs 1 'all' $iters $sdeArgStr 'loop' 'Single-instruction loop / startup baseline; compare native vs SDE AVX1 (Pin tax) vs SDE AVX2 (emulation tax)'
    } else {
      Run-Exe 'pin_vs_emulation_tax' $t.m "$($t.c) rep$rep" $target @() 1 'all' $iters '' 'loop' 'Single-instruction loop / startup baseline (native Ivy Bridge)'
    }
  }
}

# Also test 50M loops (t-loop-avx1 / t-loop-avx2) if present — 2 reps
foreach ($t in @(
  @{n='t-loop-avx1.exe'; m='native';            e=$null; c='avx1_50m_native';           a=@()},
  @{n='t-loop-avx1.exe'; m='intel_sde_10.17.0'; e=$sde;  c='avx1_50m_sde_hsw_tuned';    a=$sdeHswTuned},
  @{n='t-loop-avx2.exe'; m='intel_sde_10.17.0'; e=$sde;  c='avx2_50m_sde_hsw_tuned';    a=$sdeHswTuned}
)) {
  $target = Join-Path $Base $t.n
  if (-not (Test-Path $target)) { continue }
  $sdeArgStr = if ($t.e) { ($t.a -join ' ') } else { '' }
  for ($rep=1; $rep -le 2; $rep++) {
    if ($t.e) {
      $fullArgs = @($t.a) + @('--', $target)
      Run-Exe 'pin_vs_emulation_tax_50m' $t.m "$($t.c) rep$rep" $sde $fullArgs 1 'all' 50000000 $sdeArgStr 'loop' '50M single-instruction loop; isolates steady-state Pin tax vs AVX2 emulation tax'
    } else {
      Run-Exe 'pin_vs_emulation_tax_50m' $t.m "$($t.c) rep$rep" $target @() 1 'all' 50000000 '' 'loop' '50M single-instruction loop (native Ivy Bridge)'
    }
  }
}

# ---------------- 2) 64-bit QWORD streaming membench64 (8 MB/thread, 2 iters, 2 reps) ----------------
$mem64 = Join-Path $d 'membench64.exe'
if (Test-Path $mem64) {
  foreach ($method in @('native','intel_sde_10.17.0')) {
    foreach ($thr in @(1,4,8,12,24,48)) {
      $mb = 8 * $thr
      for ($rep=1; $rep -le 2; $rep++) {
        if ($method -eq 'native') {
          Run-Exe 'membench64_scaling' 'native' "threads=$thr mb=$mb rep$rep" $mem64 @("$thr","$mb",'2','0') $thr 'all' 2 '' 'membench64' '64-bit QWORD 4x-unrolled RMW+Read (3x traffic); 8MB/thread'
        } else {
          $a = @($sdeHswTuned) + @('--',$mem64,"$thr","$mb",'2','0')
          Run-Exe 'membench64_scaling' 'intel_sde_10.17.0' "threads=$thr mb=$mb hsw_tuned rep$rep" $sde $a $thr 'all' 2 ($sdeHswTuned -join ' ') 'membench64' '64-bit QWORD 4x-unrolled RMW+Read (3x traffic); 8MB/thread'
        }
      }
    }
  }
}

# ---------------- 3) Per-logical CPU sampling during 48-thread SDE mtbench ----------------
$mtExe = Join-Path $Base 'mtbench_native.exe'
$cpuRows = New-Object System.Collections.Generic.List[object]
try {
  $job = Start-Job -ScriptBlock {
    param($sdePath,$mtPath)
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $out = & $sdePath -hsw -sync_avx512_state 0 -chip_check_disable 1 -- $mtPath 48 40000000 0 2>&1
    $sw.Stop()
    return "$($sw.Elapsed.TotalMilliseconds)|$($out -join ' ')"
  } -ArgumentList $sde,$mtExe

  $sampleIdx = 0
  while ($job.State -eq 'Running' -and $sampleIdx -lt 30) {
    $sampleIdx++
    $c = Get-Counter '\Processor(*)\% Processor Time' -SampleInterval 1 -MaxSamples 1 -ErrorAction SilentlyContinue
    if ($c) {
      $ts = (Get-Date).ToString('HH:mm:ss.fff')
      foreach ($s in $c.CounterSamples) {
        $cpuRows.Add([pscustomobject]@{
          sample=$sampleIdx; timestamp=$ts; instance=$s.InstanceName; pct=[math]::Round($s.CookedValue,2)
        })
      }
    } else {
      Start-Sleep -Seconds 1
    }
  }
  $res = Receive-Job $job -Wait
  Remove-Job $job -Force
  Write-Output "CPU_SAMPLE_JOB: $res"
  if ($cpuRows.Count -gt 0) {
    $cpuRows | Export-Csv -LiteralPath $CpuCsv -NoTypeInformation -Encoding UTF8
    Write-Output "WROTE $CpuCsv rows=$($cpuRows.Count)"
  }
} catch {
  Write-Output "CPU_SAMPLE_ERROR: $_"
}

$rows | Export-Csv -LiteralPath $OutCsv -NoTypeInformation -Encoding UTF8
Write-Output "WROTE $OutCsv rows=$($rows.Count)"

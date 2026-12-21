param(
  [string]$Base = 'C:\compat-research',
  [string]$OutCsv = (Join-Path $Base 'PHASE3_PERFORMANCE_RESULTS.csv')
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
  if ($kind -eq 'avx2mix') {
    if ($raw -match 'loop_elapsed_ms=([0-9.]+)') { $loopMs = [double]$Matches[1]; if ($loopMs -gt 0) { $ops = [double]$iterations / ($loopMs / 1000.0) } }
  } elseif ($kind -eq 'mtbench') {
    if ($raw -match 'elapsed_ms=([0-9.]+)') { $loopMs = [double]$Matches[1] }
    if ($raw -match 'ops_per_sec=([0-9.]+)') { $ops = [double]$Matches[1] }
  } elseif ($kind -eq 'membench') {
    if ($raw -match 'elapsed_ms=([0-9.]+)') { $loopMs = [double]$Matches[1] }
    if ($raw -match 'gb_per_s=([0-9.]+)') { $gbs = [double]$Matches[1] }
  }
  $notes = if ($notesExtra) { $notesExtra + ' | ' + $raw } else { $raw }
  Add-Row $experiment $method $config $threads $affinity $iterations $sw.Elapsed.TotalMilliseconds $loopMs $ops $gbs $code $sdeArgs $notes
  Write-Output ("{0} | {1} | {2} | exit={3} | proc_ms={4:n1} | loop_ms={5}" -f $experiment,$config,$method,$code,$sw.Elapsed.TotalMilliseconds,$loopMs)
}

Set-Location $Base

# ---------------- 1) avx2mix environment/config matrix (5M iterations, 3 reps) ----------------
$mixExe = Join-Path $d 'avx2mix.exe'
$configs = [ordered]@{
  'future(default)'                      = @('-future')
  'future+sync0'                         = @('-future','-sync_avx512_state','0')
  'future+chip_disable'                  = @('-future','-chip_check_disable','1')
  'future+sync0+chip_disable'            = @('-future','-sync_avx512_state','0','-chip_check_disable','1')
  'hsw'                                  = @('-hsw')
  'hsw+sync0+chip_disable'               = @('-hsw','-sync_avx512_state','0','-chip_check_disable','1')
  'future+sync0+chip_disable+fma_precise'= @('-future','-sync_avx512_state','0','-chip_check_disable','1','-fma_style','precise')
}
foreach ($name in $configs.Keys) {
  $a = @($configs[$name])
  for ($rep=1; $rep -le 3; $rep++) {
    Run-Exe 'avx2mix_config_matrix' 'intel_sde_10.17.0' "$name rep$rep" $sde (@($a) + @('--',$mixExe,'500000')) 1 'all' 500000 ($a -join ' ') 'avx2mix' '500k AVX2/FMA/BMI/F16C loop iterations; loop_ms from QPC'
  }
}
# Document rejected -fma_style sloppy (docs mismatch)
Run-Exe 'avx2mix_config_rejected' 'intel_sde_10.17.0' 'future+fma_sloppy' $sde @('-future','-fma_style','sloppy','--',$mixExe,'1000') 1 'all' 1000 '-future -fma_style sloppy' 'avx2mix' 'SDE 10.17.0 rejects sloppy model' | Out-Host
# Native failure baseline for avx2mix
Run-Exe 'avx2mix_native_failure' 'native' 'native_direct' $mixExe @('1000000') 1 'all' 1000000 $null 'avx2mix' 'Expected failure: AVX2 illegal instruction on Ivy Bridge' | Out-Host
# Sample a successful native AVX2 failure exit is already captured; also native x86 code baseline via t-loop5-avx1 below

# ---------------- 2) Pin tax vs emulation tax (5M-iteration single-instruction loops, 3 reps) ----------------
$sdeTuned = @('-future','-sync_avx512_state','0','-chip_check_disable','1')
foreach ($t in @(
  @{n='t-loop5-avx1.exe'; m='native'; e=$null; c='avx1_native'},
  @{n='t-loop5-avx1.exe'; m='intel_sde_10.17.0'; e=$sde; c='avx1_under_sde'},
  @{n='t-loop5-avx2.exe'; m='intel_sde_10.17.0'; e=$sde; c='avx2_emulated_under_sde'}
)) {
  for ($rep=1; $rep -le 3; $rep++) {
    $exe = if ($t.e) { $t.e } else { Join-Path $Base $t.n }
    $al = if ($t.e) { @($sdeTuned) + @('--',(Join-Path $Base $t.n)) } else { @() }
    Run-Exe 'pin_vs_emulation_tax' $t.m "$($t.c) rep$rep" $exe $al 1 'all' 5000000 (if ($t.e) { $sdeTuned -join ' ' } else { $null }) 'loop' '5M single-instruction loop; compare native AVX1 vs SDE AVX1 (Pin tax) vs SDE AVX2 (emulation tax)' | Out-Host
  }
}

# ---------------- 3) Memory bandwidth scaling + affinity (first-touch per thread, 4MB/thread, 1 iter, 2 reps) ----------------
$memExe = Join-Path $d 'membench.exe'
$sdeHsw = @('-hsw','-sync_avx512_state','0','-chip_check_disable','1')
foreach ($method in @('native','intel_sde_10.17.0')) {
  foreach ($thr in @(1,4,8,12,24,48)) {
    $memMb = 4 * $thr
    for ($rep=1; $rep -le 2; $rep++) {
      if ($method -eq 'native') {
        Run-Exe 'membench_scaling' 'native' "threads=$thr mb=$memMb rep$rep" $memExe @("$thr","$memMb",'1','0') $thr 'all' 1 $null 'membench' 'per-thread first-touch; 4MB/thread; write+read pass' | Out-Host
      } else {
        $a = @($sdeHsw) + @('--',$memExe,"$thr","$memMb",'1','0')
        Run-Exe 'membench_scaling' 'intel_sde_10.17.0' "threads=$thr mb=$memMb hsw+sync0+chip_disable rep$rep" $sde $a $thr 'all' 1 ($sdeHsw -join ' ') 'membench' 'per-thread first-touch; 4MB/thread; write+read pass' | Out-Host
      }
    }
  }
}
$affList = @(
  @{name='all'; mask='0'; threads=@(12,24,48)},
  @{name='all48'; mask='FFFFFFFFFFFF'; threads=@(12,24,48)},
  @{name='socket0'; mask='FFFFFF'; threads=@(12,24)},
  @{name='socket1'; mask='FFFFFF000000'; threads=@(12,24)}
)
foreach ($method in @('native','intel_sde_10.17.0')) {
  foreach ($af in $affList) {
    foreach ($thr in $af.threads) {
      $memMb = 4 * $thr
      for ($rep=1; $rep -le 2; $rep++) {
        if ($method -eq 'native') {
          Run-Exe 'membench_affinity' 'native' "$($af.name) threads=$thr mb=$memMb rep$rep" $memExe @("$thr","$memMb",'1',$af.mask) $thr $af.name 1 $null 'membench' 'per-thread first-touch; affinity mask applied at process start' | Out-Host
        } else {
          $a = @($sdeHsw) + @('--',$memExe,"$thr","$memMb",'1',$af.mask)
          Run-Exe 'membench_affinity' 'intel_sde_10.17.0' "$($af.name) threads=$thr mb=$memMb hsw rep$rep" $sde $a $thr $af.name 1 ($sdeHsw -join ' ') 'membench' 'per-thread first-touch; affinity mask applied at process start' | Out-Host
        }
      }
    }
  }
}

# ---------------- 4) Multithread CPU scaling with hsw tuned SDE (5M iterations/thread, 2 reps) ----------------
$mtExe = Join-Path $Base 'mtbench_native.exe'
foreach ($thr in @(1,2,4,8,12,24,48)) {
  $itersTotal = 5000000 * $thr
  for ($rep=1; $rep -le 2; $rep++) {
    Run-Exe 'mt_scaling_phase3' 'native' "threads=$thr rep$rep" $mtExe @("$thr",'5000000','0') $thr 'all' $itersTotal $null 'mtbench' 'xorshift64 loop; event-synchronized start' | Out-Host
    $a = @($sdeHsw) + @('--',$mtExe,"$thr",'5000000','0')
    Run-Exe 'mt_scaling_phase3' 'intel_sde_10.17.0' "threads=$thr hsw+sync0+chip_disable rep$rep" $sde $a $thr 'all' $itersTotal ($sdeHsw -join ' ') 'mtbench' 'xorshift64 loop; event-synchronized start' | Out-Host
  }
}

$rows | Export-Csv -LiteralPath $OutCsv -NoTypeInformation -Encoding UTF8
Write-Output "WROTE $OutCsv rows=$($rows.Count)"

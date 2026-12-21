param(
  [string]$Base = 'C:\compat-research',
  [string]$OutCsv = (Join-Path $Base 'PERFORMANCE_RESULTS.csv')
)
$ErrorActionPreference = 'Stop'
$sde = Join-Path $Base 'sde-external-10.17.0-2026-12-02-win\sde.exe'
$rows = New-Object System.Collections.Generic.List[object]
function Add-Row($experiment,$method,$config,$threads,$affinity,$iters,$elapsedMs,$opsPerSec,$exitCode,$notes) {
  $rows.Add([pscustomobject]@{
    experiment=$experiment; method=$method; config=$config; threads=$threads; affinity=$affinity;
    iterations=$iters; elapsed_ms=[math]::Round($elapsedMs,1); ops_per_sec=[math]::Round($opsPerSec,0);
    bootstrap_seconds=$null; reached_menu=$null; peak_working_set_mb=$null; avg_cpu_pct_of_48_logical=$null;
    avg_cpu_freq_perf_pct=$null; sde_args=$null; log_file=$null; exit_code=$exitCode; notes=$notes
  })
}
function Measure-Exe($experiment,$method,$config,$exe,$exeArgs,$iterations,$threads,$affinity) {
  $sw=[Diagnostics.Stopwatch]::StartNew()
  $out = & $exe @exeArgs 2>&1
  $code=$LASTEXITCODE
  $sw.Stop()
  $sec=$sw.Elapsed.TotalSeconds
  $ops = if ($iterations -gt 0) { $iterations } else { 0 }
  $opsPerSec = if ($iterations -gt 0 -and $sec -gt 0) { $iterations / $sec } else { 0 }
  Add-Row $experiment $method $config $threads $affinity $iterations $sw.Elapsed.TotalMilliseconds $opsPerSec $code (($out | Select-Object -First 1) -join '').Trim()
  Write-Output ("{0} | {1} | exit={2} | ms={3}" -f $experiment,$config,$code,[math]::Round($sw.Elapsed.TotalMilliseconds,1))
}
Set-Location $Base
# 1) SDE configuration matrix on a 5M-iteration AVX2 loop (3 reps each; startup ~0.67 s, loop ~0.18 s baseline)
$configs = [ordered]@{
  'future(default)'                    = @('-future')
  'future+sync_avx512_state=0'         = @('-future','-sync_avx512_state','0')
  'future+chip_check_disable=1'        = @('-future','-chip_check_disable','1')
  'future+chip_check_jit=1'            = @('-future','-chip_check_jit','1')
  'future+sync0+chip_disable'          = @('-future','-sync_avx512_state','0','-chip_check_disable','1')
  'hsw'                                = @('-hsw')
  'hsw+sync0+chip_disable'             = @('-hsw','-sync_avx512_state','0','-chip_check_disable','1')
}
foreach ($name in $configs.Keys) {
  $args = @($configs[$name])
  for ($rep=1; $rep -le 3; $rep++) {
    Measure-Exe 'sde_config_matrix' 'intel_sde_10.17.0' "$name rep$rep" $sde (@($args) + @('--',(Join-Path $Base 't-loop5-avx2.exe'))) 5000000 1 'all' | Out-Host
  }
}
# 2) Startup overhead: ret42 and AVX2 loop, native vs SDE default/-future
for ($rep=1; $rep -le 3; $rep++) {
  Measure-Exe 'startup_overhead' 'native' "rep$rep" (Join-Path $Base 't-ret42.exe') @() 42 1 'all' | Out-Host
  Measure-Exe 'startup_overhead' 'intel_sde_10.17.0' "future rep$rep" $sde @('-future','--',(Join-Path $Base 't-ret42.exe')) 42 1 'all' | Out-Host
}
# 3) Multithread scaling & NUMA affinity native vs SDE
$masks = @(
  @('all',       '0'),             # no explicit affinity
  @('socket0',   'FFFFFF'),
  @('socket1',   'FFFFFF000000'),
  @('all48',     'FFFFFFFFFFFF')
)
$threadCounts = @(1,2,4,8,12,24,48)
$sdeCfg = @('-future','-sync_avx512_state','0','-chip_check_disable','1')
foreach ($t in $threadCounts) {
  $itersPerThread = 5000000
  Measure-Exe 'mt_scaling' 'native' "threads=$t affinity=all" (Join-Path $Base 'mtbench_native.exe') @("$t", "$itersPerThread", '0') ($itersPerThread*$t) $t 'all' | Out-Host
  Measure-Exe 'mt_scaling' 'intel_sde_10.17.0' "threads=$t affinity=all sync0+chip_disable" $sde (@($sdeCfg) + @('--',(Join-Path $Base 'mtbench_native.exe'), "$t", "$itersPerThread", '0')) ($itersPerThread*$t) $t 'all' | Out-Host
}
foreach ($m in $masks) {
  foreach ($t in @(12,24,48)) {
    if ($m[0] -eq 'socket0' -or $m[0] -eq 'socket1') { if ($t -gt 24) { continue } }
    $itersPerThread = 5000000
    Measure-Exe 'mt_affinity' 'native' "threads=$t affinity=$($m[0])" (Join-Path $Base 'mtbench_native.exe') @("$t", "$itersPerThread", $m[1]) ($itersPerThread*$t) $t $m[0] | Out-Host
    Measure-Exe 'mt_affinity' 'intel_sde_10.17.0' "threads=$t affinity=$($m[0]) sync0+chip_disable" $sde (@($sdeCfg) + @('--',(Join-Path $Base 'mtbench_native.exe'), "$t", "$itersPerThread", $m[1])) ($itersPerThread*$t) $t $m[0] | Out-Host
  }
}
$rows | Export-Csv -NoTypeInformation -Encoding UTF8 $OutCsv
Write-Output "WROTE $OutCsv rows=$($rows.Count)"


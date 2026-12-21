param(
  [string]$OutDir = 'C:\compat-research\phase4-local-server',
  [int]$Minutes = 25
)
# System/process watchdog for the phase 4 offline test. Every 5 s logs:
# elapsed, focus window, system-wide CPU util, free RAM, RustClient (WS/threads/CPU%), SDE, RustDedicated,
# and any new Application-log Error/Warning events (crashes, app errors, WER).
$ErrorActionPreference = 'Continue'
$log = Join-Path $OutDir 'system-monitor.log'
$start = Get-Date
$end = $start.AddMinutes($Minutes)
$lastEvt = (Get-Date).AddMinutes(-1)
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public class Fgw { [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n); public static string Get(){ var sb=new StringBuilder(128); GetWindowText(GetForegroundWindow(), sb, 128); return sb.ToString(); } }
"@
function CpuDelta($name, $prevMap) {
  $p = Get-Process -Name $name -ErrorAction SilentlyContinue | Select-Object -First 1
  if (-not $p) { return @('', '', '') }
  $t = $p.TotalProcessorTime.TotalMilliseconds
  $key = "$name/$($p.Id)"
  $pct = ''
  if ($prevMap.ContainsKey($key)) {
    $dt = $nowT - $prevMap[$key].t
    if ($dt -gt 0.2) { $pct = [math]::Round(($t - $prevMap[$key].c) / ($dt * 1000) * 100 / 48, 1) }
  }
  $prevMap[$key] = @{ t = $nowT; c = $t }
  return @([math]::Round($p.WorkingSet64 / 1MB, 1), $p.Threads.Count, $pct)
}
"[{0}] monitor start {1}" -f (Get-Date -Format 'HH:mm:ss'), $start.ToString('o') | Add-Content -LiteralPath $log -Encoding UTF8
$prev = @{}
$sw = [Diagnostics.Stopwatch]::StartNew()
while ((Get-Date) -lt $end) {
  $nowT = $sw.Elapsed.TotalSeconds
  $c = Get-Counter '\Processor Information(_Total)\% Processor Utility' -SampleInterval 1 -MaxSamples 1 -ErrorAction SilentlyContinue
  $cpu = if ($c) { [math]::Round($c.CounterSamples[0].CookedValue, 1) } else { '' }
  $os = Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue
  $freeMb = if ($os) { [math]::Round($os.FreePhysicalMemory / 1024, 0) } else { '' }
  $rc = CpuDelta 'RustClient' $prev
  $sde = CpuDelta 'sde' $prev
  $rd = CpuDelta 'RustDedicated' $prev
  $l = "t={0:n1}s focus='{1}' sysCPU={2}% freeRAM={3}MB | RustClient ws={4}MB thr={5} cpu={6}% | sde ws={7}MB thr={8} cpu={9}% | RustDedicated ws={10}MB thr={11} cpu={12}%" -f $nowT, [Fgw]::Get(), $cpu, $freeMb, $rc[0], $rc[1], $rc[2], $sde[0], $sde[1], $sde[2], $rd[0], $rd[1], $rd[2]
  Add-Content -LiteralPath $log -Value $l -Encoding UTF8
  try {
    $evts = Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = $lastEvt; Level = 1, 2, 3 } -ErrorAction SilentlyContinue
    foreach ($e in $evts) {
      Add-Content -LiteralPath $log -Value ("EVENT {0} [{1}] id={2} {3}" -f $e.TimeCreated.ToString('HH:mm:ss'), $e.ProviderName, $e.Id, (($e.Message -replace '\r?\n', ' ') -replace '\s+', ' ').Substring(0, [Math]::Min(300, $e.Message.Length))) -Encoding UTF8
    }
    $lastEvt = Get-Date
  } catch {}
  Start-Sleep -Seconds 4
}
"[{0}] monitor end" -f (Get-Date -Format 'HH:mm:ss') | Add-Content -LiteralPath $log -Encoding UTF8

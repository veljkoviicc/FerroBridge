param([string]$Exe, [string[]]$ExeArgs = @(), [int]$TimeoutSec = 60, [string]$Tag = 'run', [string]$WorkingDir = '')
$out = "C:\compat-research\$Tag-out.txt"
$err = "C:\compat-research\$Tag-err.txt"
Remove-Item $out,$err -ErrorAction SilentlyContinue
$sw = [System.Diagnostics.Stopwatch]::StartNew()
if ($WorkingDir) { $p = Start-Process -FilePath $Exe -ArgumentList $ExeArgs -PassThru -RedirectStandardOutput $out -RedirectStandardError $err -WindowStyle Hidden -WorkingDirectory $WorkingDir } else { $p = Start-Process -FilePath $Exe -ArgumentList $ExeArgs -PassThru -RedirectStandardOutput $out -RedirectStandardError $err -WindowStyle Hidden }
$exited = $p.WaitForExit($TimeoutSec * 1000)
$sw.Stop()
if ($exited) {
  "RESULT tag=$Tag exited=true exit=$($p.ExitCode) (0x{0:X8}) elapsedMs=$([int]$sw.Elapsed.TotalMilliseconds)" -f $p.ExitCode
} else {
  "RESULT tag=$Tag exited=false still-running pid=$($p.Id) afterMs=$([int]$sw.Elapsed.TotalMilliseconds) (killing tree)"
  & taskkill /PID $p.Id /T /F | Out-Null
}
foreach ($f in $out,$err) {
  if (Test-Path $f) {
    $len = (Get-Item $f).Length
    "--- $(Split-Path $f -Leaf) ($len bytes) ---"
    if ($len -gt 0) { Get-Content $f -TotalCount 80 | ForEach-Object { if ($_.Length -gt 400) { $_.Substring(0,400) } else { $_ } } }
  }
}

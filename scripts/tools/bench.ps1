param([string]$Exe, [string[]]$Prefix = @(), [int]$Runs = 5)
$sde = "C:\compat-research\sde-external-10.17.0-2026-12-02-win\sde.exe"
$outFile = "C:\compat-research\bench-out.txt"
$errFile = "C:\compat-research\bench-err.txt"
$times = @()
$code = 'n/a'
for ($i = 0; $i -lt $Runs; $i++) {
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  if ($Prefix.Count -gt 0) {
    $p = Start-Process -FilePath $sde -ArgumentList ($Prefix + @('--', $Exe)) -PassThru -Wait -WindowStyle Hidden -RedirectStandardOutput $outFile -RedirectStandardError $errFile
  } else {
    $p = Start-Process -FilePath $Exe -PassThru -Wait -WindowStyle Hidden
  }
  $sw.Stop()
  $times += $sw.Elapsed.TotalMilliseconds
  $code = $p.ExitCode
}
$sorted = $times | Sort-Object
"RESULT exe=$([System.IO.Path]::GetFileName($Exe)) prefix=[$($Prefix -join ' ')] exit=$code runs=$Runs ms=" + (($times | ForEach-Object { '{0:F0}' -f $_ }) -join ',') + " median=" + ('{0:F1}' -f $sorted[[int]($Runs/2)])

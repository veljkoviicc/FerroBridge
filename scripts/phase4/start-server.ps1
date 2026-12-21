param(
  [string]$Base = 'C:\compat-research\phase4-local-server',
  [int]$Port = 28015,
  [string]$Identity = 'compat_local',
  [int]$Seed = 12345,
  [int]$WorldSize = 1000,
  [int]$MaxPlayers = 8,
  [string]$Level = 'Procedural Map'
)
# Starts the shipped Ferrite dedicated server (RustDedicated.exe) natively and fully offline:
# --no-online-backends keeps Steam/Epic libraries (master server, EAC) from loading.
# --user-data and the working directory keep every runtime file inside the research folder.
$ErrorActionPreference = 'Stop'
$exe = 'I:\SteamLibrary\steamapps\common\RustStaging\server\RustDedicated.exe'
$content = 'I:\SteamLibrary\steamapps\common\RustStaging'
$log = Join-Path $Base 'server-local.log'
$out = Join-Path $Base 'server-local-out.txt'
$err = Join-Path $Base 'server-local-err.txt'
$work = Join-Path $Base 'work'
$userData = Join-Path $Base 'userdata'
New-Item -ItemType Directory -Force -Path $work, $userData | Out-Null

# FERRITE_RUSTBOOT_OFFLINE=1 makes the host's DevelopmentBypass patch Auth_Steam.Run (OfflineSteamAuth prefix):
# without it, Auth_Steam calls Steamworks.SteamServer.BeginAuthSession, which throws NRE offline and the
# client disconnects with "Authentication Timed Out" after 60 s.
$env:FERRITE_RUSTBOOT_OFFLINE = '1'
$argStr = '--no-online-backends --user-data "' + $userData + '" --content-folder "' + $content + '" --log "' + $log + '" --log-level info -batchmode -nosteam -insecure' +
  ' +server.port ' + $Port +
  ' +server.identity ' + $Identity +
  ' +server.hostname CompatLocal' +
  ' +server.seed ' + $Seed +
  ' +server.worldsize ' + $WorldSize +
  ' +server.maxplayers ' + $MaxPlayers +
  ' +server.saveinterval 120' +
  ' +server.level "' + $Level + '"'

$p = Start-Process -FilePath $exe -ArgumentList $argStr -WorkingDirectory $work -PassThru -RedirectStandardOutput $out -RedirectStandardError $err -WindowStyle Hidden
$p.Id | Set-Content -Encoding ASCII (Join-Path $Base 'server.pid')
Write-Output ("STARTED pid={0} port={1} log={2}" -f $p.Id, $Port, $log)

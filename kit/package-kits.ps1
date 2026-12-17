<#
  Packages release binaries + baseline savegame + launcher scripts into:
    dist/Host-Kit/
    dist/Friend-Kit/
    dist/StoryCoop-Friend-Kit.zip
#>
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$Target = Join-Path $Root 'target\release'
$Kit = Join-Path $Root 'kit'
$Dist = Join-Path $Root 'dist'
$HostKit = Join-Path $Dist 'Host-Kit'
$FriendKit = Join-Path $Dist 'Friend-Kit'

$DllSrc = Join-Path $Target 'revived.dll'
$SrvSrc = Join-Path $Target 'revived-server.exe'
$LauncherSrc = Join-Path $Root 'launcher\target\release\story-coop-launcher.exe'
$Locations = Join-Path $Root 'tools\tester-release\locations.tsv'
$SharedSave = Join-Path $Root 'shared-save'

if (-not (Test-Path $DllSrc)) { throw "Missing release DLL: $DllSrc" }
if (-not (Test-Path $SrvSrc)) { throw "Missing release server: $SrvSrc" }
if (-not (Test-Path $LauncherSrc)) { throw "Missing release GUI launcher: $LauncherSrc" }

# Host-Kit is in use: it holds the shared save and its backups, the launcher's and server's settings and the
# players' logs. Only the files this script makes are replaced there.
if (Test-Path $FriendKit) { Remove-Item $FriendKit -Recurse -Force }
foreach ($d in @($HostKit, $FriendKit)) {
    New-Item -ItemType Directory -Path (Join-Path $d 'mods') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $d 'presets') -Force | Out-Null
}

# Host-Kit
Copy-Item $LauncherSrc (Join-Path $HostKit 'StoryCoop-Launcher.exe') -Force
Copy-Item $DllSrc (Join-Path $HostKit 'mods\story-coop.dll') -Force
Copy-Item $SrvSrc (Join-Path $HostKit 'story-coop-server.exe') -Force
if (Test-Path $Locations) { Copy-Item $Locations (Join-Path $HostKit 'presets\locations.tsv') -Force }
if (-not (Test-Path (Join-Path $HostKit 'shared-save'))) { Copy-Item $SharedSave (Join-Path $HostKit 'shared-save') -Recurse }
foreach ($f in @('Host-StoryCoop.cmd','Host-StoryCoop.ps1','Restore-Personal-Saves.cmd','Restore-Personal-Saves.ps1','STORY-COOP-README.md')) {
    Copy-Item (Join-Path $Kit $f) (Join-Path $HostKit $f) -Force
}
if (-not (Test-Path (Join-Path $HostKit 'story-coop-server.toml'))) { Copy-Item (Join-Path $Kit 'story-coop-server.toml') $HostKit }

# Friend-Kit (no server or baseline save needed — downloads directly from Host!)
Copy-Item $LauncherSrc (Join-Path $FriendKit 'StoryCoop-Launcher.exe') -Force
Copy-Item $DllSrc (Join-Path $FriendKit 'mods\story-coop.dll') -Force
if (Test-Path $Locations) { Copy-Item $Locations (Join-Path $FriendKit 'presets\locations.tsv') -Force }
foreach ($f in @('Join-StoryCoop.cmd','Join-StoryCoop.ps1','Restore-Personal-Saves.cmd','Restore-Personal-Saves.ps1','STORY-COOP-README.md')) {
    Copy-Item (Join-Path $Kit $f) (Join-Path $FriendKit $f) -Force
}

# Zip Friend-Kit for easy sharing
$FriendZip = Join-Path $Dist 'StoryCoop-Friend-Kit.zip'
if (Test-Path $FriendZip) { Remove-Item $FriendZip -Force }
Compress-Archive -Path (Join-Path $FriendKit '*') -DestinationPath $FriendZip -Force

# Print SHA-256 summary
Write-Host "=== Packaged Story Co-op Release Kits ===" -ForegroundColor Green
foreach ($p in @(
    (Join-Path $HostKit 'StoryCoop-Launcher.exe'),
    (Join-Path $HostKit 'mods\story-coop.dll'),
    (Join-Path $HostKit 'story-coop-server.exe'),
    (Join-Path $HostKit 'shared-save\baseline-save.zip'),
    $FriendZip
)) {
    $h = (Get-FileHash $p -Algorithm SHA256).Hash
    $sz = (Get-Item $p).Length
    Write-Host ("  {0,-68} {1,9} bytes  SHA256={2}" -f (Split-Path $p -Leaf), $sz, $h.Substring(0,16))
}

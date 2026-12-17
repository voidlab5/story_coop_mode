<#
  Restores your personal solo GTA VI saves from Larp\save-backups\ and disables story-coop.dll.
#>
$ErrorActionPreference = 'Stop'
# The new folder is built beside the old one and only then takes its place: deleted first, a locked file (the game
# still running) left half a save.
function Save-Previous($From, $Backups) {
    New-Item -ItemType Directory -Path $Backups -Force | Out-Null
    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    $n = 0
    do { $dst = Join-Path $Backups ("previous-{0}-{1:00}" -f $stamp, $n); $n++ } while (Test-Path -LiteralPath $dst)
    # (The saves can be a link to another drive, where a folder can't just be moved to.)
    try { [IO.Directory]::Move($From, $dst) }
    catch { Copy-Item -LiteralPath $From $dst -Recurse -Force; Remove-Item -LiteralPath $From -Recurse -Force }
    Get-ChildItem -LiteralPath $Backups -Directory -Filter 'previous-*' | Sort-Object Name | Select-Object -SkipLast 5 |
        Remove-Item -Recurse -Force
}

function Move-SaveIntoPlace($Incoming, $UserSave, $Backups) {
    $aside = Join-Path (Split-Path -Parent $UserSave) '.story-coop-previous'
    # Left by a run that was cut short: still somebody's save.
    if (Test-Path -LiteralPath $aside) { Save-Previous $aside $Backups }
    $had = Test-Path -LiteralPath $UserSave
    if ($had) {
        try { [IO.Directory]::Move($UserSave, $aside) }
        catch { throw "Close LarpCity first: the save folder is in use. Nothing was changed. ($($_.Exception.Message))" }
    }
    try { [IO.Directory]::Move($Incoming, $UserSave) }
    catch { if ($had) { [IO.Directory]::Move($aside, $UserSave) }; throw }
    if ($had) {
        try { Save-Previous $aside $Backups } catch { Write-Host "      (The replaced save stays at $aside.)" -ForegroundColor DarkYellow }
    }
}

$defaultLarp = if (Test-Path 'H:\Downloads\Larp\bin\larp.exe') { 'H:\Downloads\Larp' } else { '' }
$larp = Read-Host "LarpCity folder [$defaultLarp]"
if ([string]::IsNullOrWhiteSpace($larp)) { $larp = $defaultLarp }

$larp = (Resolve-Path -LiteralPath $larp).Path
$Backups = Join-Path $larp 'save-backups'
$LatestPtr = Join-Path $Backups 'LATEST-PERSONAL.txt'
if (-not (Test-Path $LatestPtr)) {
    throw "No personal save backup found at $LatestPtr."
}
$bakDir = (Get-Content $LatestPtr -Raw).Trim()
$bakUser = Join-Path $bakDir '0009000000000001'
if (-not (Test-Path $bakUser)) {
    throw "Backup folder missing: $bakUser"
}

$SavesRoot = Join-Path $larp 'data\7952987A\saves'
$UserSave  = Join-Path $SavesRoot '0009000000000001'
$Incoming = Join-Path $SavesRoot '.story-coop-incoming'
New-Item -ItemType Directory -Path $SavesRoot -Force | Out-Null
if (Test-Path -LiteralPath $Incoming) { Remove-Item -LiteralPath $Incoming -Recurse -Force }
Copy-Item $bakUser $Incoming -Recurse -Force
Move-SaveIntoPlace $Incoming $UserSave $Backups
Remove-Item (Join-Path $SavesRoot '.story-coop-active') -Force -ErrorAction SilentlyContinue

# Move story-coop.dll out of mods\ and bin\mods\ so solo play runs completely vanilla
foreach ($dir in @((Join-Path $larp 'mods'), (Join-Path $larp 'bin\mods'))) {
    $dll = Join-Path $dir 'story-coop.dll'
    if (Test-Path $dll) {
        $off = Join-Path $larp 'mods-off'
        New-Item -ItemType Directory -Path $off -Force | Out-Null
        Move-Item $dll (Join-Path $off 'story-coop.dll') -Force
    }
}
Write-Host "Personal saves restored from $bakDir and story-coop.dll disabled." -ForegroundColor Green

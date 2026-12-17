<#
  GTA VI Story Mode Co-op — FRIEND (JOIN) Launcher
  - Downloads the Host's exact shared savegame (SHA-256 verified) over HTTP.
  - Safely backs up your personal saves (restore anytime with Restore-Personal-Saves.cmd).
  - Preserves your own SettingsProfileSettings (graphics/audio/controls).
  - Installs story-coop.dll into Larp\mods\ and launches LarpCity.
  - Automatically switches you to Lucia (or Jason if Host picked Lucia) in-game!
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

$KitDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$CfgPath = Join-Path $KitDir 'friend-config.json'

function Read-Default($prompt, $default) {
    $ans = Read-Host "$prompt [$default]"
    if ([string]::IsNullOrWhiteSpace($ans)) { return $default }
    return $ans.Trim()
}

$cfg = @{
    larp_root = if (Test-Path 'H:\Downloads\Larp\bin\larp.exe') { 'H:\Downloads\Larp' } else { '' }
    host_ip   = ''
    port      = 7777
    sync_port = 7778
    name      = 'Lucia'
    console   = 'series-s'
    password  = ''
}
if (Test-Path $CfgPath) {
    try {
        $saved = Get-Content $CfgPath -Raw | ConvertFrom-Json
        foreach ($k in @('larp_root','host_ip','port','sync_port','name','console','password')) {
            if ($null -ne $saved.$k) { $cfg[$k] = $saved.$k }
        }
    } catch {}
}

Write-Host "============================================================" -ForegroundColor Magenta
Write-Host "  GTA VI STORY MODE CO-OP  |  JOIN LAUNCHER (Jason & Lucia)" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Magenta
Write-Host ""

$cfg.larp_root = Read-Default "Your LarpCity folder" $cfg.larp_root
if (-not (Test-Path (Join-Path $cfg.larp_root 'bin\larp.exe'))) {
    throw "Could not find bin\larp.exe inside '$($cfg.larp_root)'."
}
$cfg.larp_root = (Resolve-Path -LiteralPath $cfg.larp_root).Path
$cfg.host_ip   = Read-Default "Host IP address (Public IP / Radmin 26.x / Tailscale 100.x / LAN)" $cfg.host_ip
if ([string]::IsNullOrWhiteSpace($cfg.host_ip)) { throw "Host IP address is required." }
$prevPort      = [int]$cfg.port
$cfg.port      = [int](Read-Default "Host UDP game port" $cfg.port)
$defSyncPort   = if ($cfg.port -ne $prevPort) { $cfg.port + 1 } else { [int]$cfg.sync_port }
$cfg.sync_port = [int](Read-Default "Host TCP save-sync port" $defSyncPort)
$cfg.name      = Read-Default "Your player name" $cfg.name
$cfg.console   = (Read-Default "LarpCity preset (series-s or series-x)" $cfg.console).ToLower()
if ($cfg.console -notin @('series-s','series-x')) { $cfg.console = 'series-s' }
$cfg.password  = Read-Default "Session password (leave blank if none)" $cfg.password

$cfg | ConvertTo-Json | Set-Content $CfgPath -Encoding UTF8

# 1. Download latest canonical shared save from Host's Save Sync HTTP server
$headers = @{}
if (-not [string]::IsNullOrEmpty($cfg.password)) {
    $headers['X-Coop-Password'] = $cfg.password
}
$metaUrl = "http://$($cfg.host_ip):$($cfg.sync_port)/save/meta"
$dlUrl   = "http://$($cfg.host_ip):$($cfg.sync_port)/save/download"
$TmpZip  = Join-Path $env:TEMP ("story-coop-shared-save-" + $PID + ".zip")

Write-Host "[1/4] Fetching latest shared save from $metaUrl ..." -ForegroundColor Yellow
try {
    $meta = Invoke-RestMethod -Uri $metaUrl -Headers $headers -TimeoutSec 10
    Write-Host "      Shared save Rev #$($meta.revision): '$($meta.title)' ($([math]::Round($meta.size/1024, 1)) KB)" -ForegroundColor Green
    $dl = Invoke-WebRequest -Uri $dlUrl -Headers $headers -OutFile $TmpZip -TimeoutSec 30 -UseBasicParsing -PassThru
    # Checked against what came with it: the host may have saved between the two requests.
    if ($dl.Headers['X-Save-Sha256']) { $meta.sha256 = "$($dl.Headers['X-Save-Sha256'])" }
    if ($dl.Headers['X-Save-Revision']) { $meta.revision = [int]"$($dl.Headers['X-Save-Revision'])" }
    $actualHash = (Get-FileHash $TmpZip -Algorithm SHA256).Hash.ToLower()
    if ($meta.sha256 -and ($actualHash -ne $meta.sha256.ToLower())) {
        throw "SHA-256 verification failed! Expected $($meta.sha256), got $actualHash"
    }
    Write-Host "      SHA-256 verified OK." -ForegroundColor Green
} catch {
    throw "Could not download shared save from Host ($dlUrl). Make sure Host started Host-StoryCoop.cmd and TCP port $($cfg.sync_port) is reachable! Details: $($_.Exception.Message)"
}

# 2. Safely back up Friend's personal saves on first co-op run (marker kept OUTSIDE 0009000000000001)
$SavesRoot = Join-Path $cfg.larp_root 'data\7952987A\saves'
$UserSave  = Join-Path $SavesRoot '0009000000000001'
$Marker    = Join-Path $SavesRoot '.story-coop-active'
$OldMarker = Join-Path $UserSave '.story-coop-active'
$Backups   = Join-Path $cfg.larp_root 'save-backups'

if ((Test-Path $UserSave) -and -not (Test-Path $Marker) -and -not (Test-Path $OldMarker)) {
    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    $bak = Join-Path $Backups "personal-$stamp"
    New-Item -ItemType Directory -Path $bak -Force | Out-Null
    Write-Host "[2/4] Backing up your personal saves to $bak ..." -ForegroundColor Yellow
    Copy-Item $UserSave (Join-Path $bak '0009000000000001') -Recurse -Force
    Set-Content (Join-Path $Backups 'LATEST-PERSONAL.txt') $bak -Encoding UTF8
}

# 3. Extract Host's shared save into Friend's Larp (preserving Friend's original SettingsProfileSettings~* folder name!)
Write-Host "[3/4] Installing shared Story Co-op save..." -ForegroundColor Yellow
$TmpExtract = Join-Path $env:TEMP ("story-coop-friend-unpack-" + $PID)
if (Test-Path $TmpExtract) { Remove-Item $TmpExtract -Recurse -Force }
Expand-Archive -Path $TmpZip -DestinationPath $TmpExtract -Force
$UnpackedUser = Join-Path $TmpExtract '0009000000000001'
if (-not (Test-Path $UnpackedUser)) {
    throw "Downloaded save ZIP did not contain 0009000000000001/"
}

# Each player keeps their own graphics, controls and audio (SettingsProfileSettings~*), under its own folder name.
$Incoming = Join-Path $SavesRoot '.story-coop-incoming'
New-Item -ItemType Directory -Path $SavesRoot -Force | Out-Null
if (Test-Path -LiteralPath $Incoming) { Remove-Item -LiteralPath $Incoming -Recurse -Force }
Copy-Item $UnpackedUser $Incoming -Recurse -Force
Get-ChildItem -LiteralPath $Incoming -Directory | ForEach-Object {
    Get-ChildItem -LiteralPath $_.FullName -Directory -Filter 'SettingsProfileSettings*' | Remove-Item -Recurse -Force
}
if (Test-Path -LiteralPath $UserSave) {
    $existingCfg = @(Get-ChildItem -LiteralPath $UserSave -Directory)[0]
    $newCfg = @(Get-ChildItem -LiteralPath $Incoming -Directory)[0]
    if ($existingCfg -and $newCfg) {
        # (Not `Select-Object -First 1`: stopped early, a filtered listing keeps the folder open and it cannot be moved.)
        $sp = @(Get-ChildItem -LiteralPath $existingCfg.FullName -Directory -Filter 'SettingsProfileSettings*')[0]
        if ($sp) { Copy-Item -LiteralPath $sp.FullName (Join-Path $newCfg.FullName $sp.Name) -Recurse -Force }
    }
}
# The marker goes first: cut short between the two, the next run took the co-op save for the personal one.
$marked = Test-Path -LiteralPath $Marker
Set-Content $Marker "managed-by-story-coop" -Encoding UTF8
try { Move-SaveIntoPlace $Incoming $UserSave $Backups }
catch { if (-not $marked) { Remove-Item -LiteralPath $Marker -Force }; throw }
Remove-Item $TmpExtract -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item $TmpZip -Force -ErrorAction SilentlyContinue

# 4. Install story-coop.dll into Larp\mods\ (moving conflicting revived*.dll from both mods\ and bin\mods\ aside)
Write-Host "[4/4] Installing story-coop.dll and launching LarpCity..." -ForegroundColor Yellow
$ModsDir = Join-Path $cfg.larp_root 'mods'
$BinModsDir = Join-Path $cfg.larp_root 'bin\mods'
$ModsOff = Join-Path $cfg.larp_root 'mods-off'
New-Item -ItemType Directory -Path $ModsDir -Force | Out-Null
foreach ($dir in @($ModsDir, $BinModsDir)) {
    if (Test-Path $dir) {
        Get-ChildItem $dir -Filter 'revived*.dll' -ErrorAction SilentlyContinue | ForEach-Object {
            New-Item -ItemType Directory -Path $ModsOff -Force | Out-Null
            Move-Item $_.FullName (Join-Path $ModsOff $_.Name) -Force
        }
        $strayToml = Join-Path $dir 'revived.toml'
        if (Test-Path $strayToml) {
            New-Item -ItemType Directory -Path $ModsOff -Force | Out-Null
            Move-Item $strayToml (Join-Path $ModsOff 'revived.toml') -Force
        }
    }
}
$staleBinDll = Join-Path $BinModsDir 'story-coop.dll'
if (Test-Path $staleBinDll) { Remove-Item $staleBinDll -Force }
Copy-Item (Join-Path $KitDir 'mods\story-coop.dll') (Join-Path $ModsDir 'story-coop.dll') -Force

$env:REVIVED_SERVER        = "$($cfg.host_ip):$($cfg.port)"
$env:REVIVED_NAME          = $cfg.name
$env:REVIVED_PASSWORD      = $cfg.password
$env:REVIVED_ENABLED       = '1'
$env:REVIVED_PUPPETS       = '1'
$env:REVIVED_DEDICATED     = '1'
$env:REVIVED_OVERLAY       = '0'
$env:REVIVED_GAME_THREAD   = '0'
$env:REVIVED_AMBIENT       = '1'
$env:REVIVED_AMBIENT_PEDS  = '1'
$env:REVIVED_SAVE_DIR      = $UserSave
$env:REVIVED_INITIAL_SAVE_REV = "$($meta.revision)"
$env:REVIVED_LOG           = Join-Path $ModsDir 'story-coop-friend.log'

$presets = Join-Path $KitDir 'presets\locations.tsv'
if (Test-Path $presets) { $env:REVIVED_PRESETS = $presets }

$launchPs1 = Join-Path $cfg.larp_root 'bin\launch.ps1'
Write-Host "Connecting to $($cfg.host_ip):$($cfg.port) as $($cfg.name)..." -ForegroundColor Cyan
Push-Location $cfg.larp_root
if (Test-Path $launchPs1) {
    if ($cfg.console -eq 'series-s') {
        & $launchPs1 -SeriesS
    } else {
        & $launchPs1
    }
} else {
    & (Join-Path $cfg.larp_root "$($cfg.console).cmd")
}
Pop-Location

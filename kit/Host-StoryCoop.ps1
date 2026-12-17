<#
  GTA VI Story Mode Co-op — HOST Launcher
  - Safely backs up your personal saves (never overwrites them permanently).
  - Loads your shared Story Co-op save (baseline: Afternoon Delight 01:47 AM, SARC0005),
    preserving your exact SettingsProfileSettings folder.
  - Starts the Story Co-op Server (UDP 7777 game sync + TCP 7778 shared save sync).
  - Installs story-coop.dll into Larp\mods\ and launches LarpCity as Jason (Story Host).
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
$CfgPath = Join-Path $KitDir 'host-config.json'

function Read-Default($prompt, $default) {
    $ans = Read-Host "$prompt [$default]"
    if ([string]::IsNullOrWhiteSpace($ans)) { return $default }
    return $ans.Trim()
}

$cfg = @{
    larp_root = if (Test-Path 'H:\Downloads\Larp\bin\larp.exe') { 'H:\Downloads\Larp' } else { '' }
    name      = 'Jason'
    console   = 'series-x'
    port      = 7777
    sync_port = 7778
    character = 'jason'
    password  = ''
}
if (Test-Path $CfgPath) {
    try {
        $saved = Get-Content $CfgPath -Raw | ConvertFrom-Json
        foreach ($k in @('larp_root','name','console','port','sync_port','character','password')) {
            if ($null -ne $saved.$k) { $cfg[$k] = $saved.$k }
        }
    } catch {}
}

Write-Host "============================================================" -ForegroundColor Magenta
Write-Host "  GTA VI STORY MODE CO-OP  |  HOST LAUNCHER (Jason & Lucia)" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Magenta
Write-Host ""

$cfg.larp_root = Read-Default "LarpCity folder" $cfg.larp_root
if (-not (Test-Path (Join-Path $cfg.larp_root 'bin\larp.exe'))) {
    throw "Could not find bin\larp.exe inside '$($cfg.larp_root)'."
}
$cfg.larp_root = (Resolve-Path -LiteralPath $cfg.larp_root).Path
$cfg.name      = Read-Default "Your player name" $cfg.name
$cfg.character = (Read-Default "Your character (jason or lucia)" $cfg.character).ToLower()
if ($cfg.character -notin @('jason','lucia')) { $cfg.character = 'jason' }
$cfg.console   = (Read-Default "LarpCity preset (series-x or series-s)" $cfg.console).ToLower()
if ($cfg.console -notin @('series-x','series-s')) { $cfg.console = 'series-x' }
$cfg.password  = Read-Default "Session password (leave blank for none)" $cfg.password

$cfg | ConvertTo-Json | Set-Content $CfgPath -Encoding UTF8

# 1. Ensure shared-save\current.zip exists from baseline-save.zip
$SharedDir = Join-Path $KitDir 'shared-save'
$CurrentZip = Join-Path $SharedDir 'current.zip'
$BaselineZip = Join-Path $SharedDir 'baseline-save.zip'
if (-not (Test-Path $CurrentZip)) {
    if (-not (Test-Path $BaselineZip)) {
        throw "Missing baseline save at $BaselineZip"
    }
    Copy-Item $BaselineZip $CurrentZip -Force
}

# 2. Safely back up personal saves on first co-op run (marker kept OUTSIDE 0009000000000001)
$SavesRoot = Join-Path $cfg.larp_root 'data\7952987A\saves'
$UserSave  = Join-Path $SavesRoot '0009000000000001'
$Marker    = Join-Path $SavesRoot '.story-coop-active'
$OldMarker = Join-Path $UserSave '.story-coop-active'
$Backups   = Join-Path $cfg.larp_root 'save-backups'

$forceServerRestart = $false
if ((Test-Path $UserSave) -and -not (Test-Path $Marker) -and -not (Test-Path $OldMarker)) {
    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    $bak = Join-Path $Backups "personal-$stamp"
    New-Item -ItemType Directory -Path $bak -Force | Out-Null
    Write-Host "[1/4] Backing up your personal saves to $bak ..." -ForegroundColor Yellow
    Copy-Item $UserSave (Join-Path $bak '0009000000000001') -Recurse -Force
    Set-Content (Join-Path $Backups 'LATEST-PERSONAL.txt') $bak -Encoding UTF8
} elseif ((Test-Path $UserSave) -and ((Test-Path $Marker) -or (Test-Path $OldMarker))) {
    if (Test-Path $OldMarker) { Remove-Item $OldMarker -Force -ErrorAction SilentlyContinue }
    # Guard against closing the game right after a final save before live upload finished:
    # if any SARC* file on disk is newer than current.zip by > 3 s, back it up and offer to promote it!
    $curZipTime = (Get-Item $CurrentZip).LastWriteTimeUtc
    $newer = @(Get-ChildItem $UserSave -Recurse -File -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match 'SARC\d{4}' -and $_.LastWriteTimeUtc -gt $curZipTime.AddSeconds(3) })[0]
    if ($newer) {
        $bakDir = Join-Path $SharedDir 'backups'
        New-Item -ItemType Directory -Path $bakDir -Force | Out-Null
        $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
        $unsyncedZip = Join-Path $bakDir "unsynced-local-$stamp.zip"
        # Without this PC's own settings: what is in the shared save goes to the friend.
        $staging = Join-Path $env:TEMP ("story-coop-unsynced-" + $PID)
        if (Test-Path -LiteralPath $staging) { Remove-Item -LiteralPath $staging -Recurse -Force }
        New-Item -ItemType Directory -Path $staging -Force | Out-Null
        Copy-Item $UserSave (Join-Path $staging '0009000000000001') -Recurse -Force
        Get-ChildItem -LiteralPath $staging -Recurse -Directory -Filter 'SettingsProfileSettings*' | Remove-Item -Recurse -Force
        Compress-Archive -Path (Join-Path $staging '0009000000000001') -DestinationPath $unsyncedZip -CompressionLevel NoCompression -Force
        Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue
        Write-Host "[!] Detected a local co-op save newer than shared-save\current.zip (backed up to $unsyncedZip)." -ForegroundColor Yellow
        $useLocal = Read-Default "Is it from co-op? y: continue from it and share it; n: it is from playing alone, continue from the shared save" "n"
        if ($useLocal.ToLower() -eq 'y') {
            Copy-Item $CurrentZip (Join-Path $bakDir "before-switch-$stamp.zip") -Force
            Copy-Item $unsyncedZip $CurrentZip -Force
            $forceServerRestart = $true
            Write-Host "    Promoted newer local save into shared-save\current.zip." -ForegroundColor Green
        }
    }
}

# 3. Extract current shared save into Larp (preserving original SettingsProfileSettings~* folder name!)
Write-Host "[2/4] Loading shared Story Co-op save into LarpCity..." -ForegroundColor Yellow
$TmpExtract = Join-Path $env:TEMP ("story-coop-host-unpack-" + $PID)
if (Test-Path $TmpExtract) { Remove-Item $TmpExtract -Recurse -Force }
Expand-Archive -Path $CurrentZip -DestinationPath $TmpExtract -Force
$UnpackedUser = Join-Path $TmpExtract '0009000000000001'
if (-not (Test-Path $UnpackedUser)) {
    throw "Shared save ZIP did not contain 0009000000000001/"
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

# 4. Install story-coop.dll into Larp\mods\ (moving conflicting revived*.dll from both mods\ and bin\mods\ aside)
Write-Host "[3/4] Installing story-coop.dll into Larp\mods\ ..." -ForegroundColor Yellow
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

# 5. Write server config and launch (or restart if config changed) story-coop-server.exe
$SrvToml = Join-Path $KitDir 'story-coop-server.toml'
$prevToml = if (Test-Path $SrvToml) { Get-Content $SrvToml -Raw } else { '' }
$pwEsc = $cfg.password.Replace('\','\\').Replace('"','\"')
$newToml = @"
port = $($cfg.port)
save_sync_port = $($cfg.sync_port)
bind = "0.0.0.0"
password = "$pwEsc"
max_players = 2
name = "GTA VI Story Co-op (Jason & Lucia)"
description = "Online Story Mode Co-op with shared savegame"
tags = "story, coop, jason, lucia"
lobby = "local"
story_coop = true
host_character = "$($cfg.character)"
save_dir = "shared-save"
ambient = true
pvp = "off"
"@
[IO.File]::WriteAllText($SrvToml, $newToml, [Text.UTF8Encoding]::new($false))
$configChanged = ($prevToml.Trim() -ne $newToml.Trim())

# Show useful connection IPs & check Windows Firewall status
$ips = Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue |
    Where-Object { $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' } |
    Select-Object -ExpandProperty IPAddress
Write-Host ""
Write-Host "Connection info (Friend enters your Public IP if port-forwarded, or Radmin/Tailscale/LAN IP):" -ForegroundColor Green
foreach ($ip in $ips) { Write-Host "   Local/VPN IP -> $ip  (UDP $($cfg.port) + TCP $($cfg.sync_port))" -ForegroundColor White }
$fwUdp = Get-NetFirewallRule -DisplayName 'StoryCoop-Game' -ErrorAction SilentlyContinue
$fwTcp = Get-NetFirewallRule -DisplayName 'StoryCoop-SaveSync' -ErrorAction SilentlyContinue
if (-not $fwUdp -or -not $fwTcp) {
    Write-Host "   TIP: If your friend can't connect, allow Windows Firewall (run once in Admin PowerShell):" -ForegroundColor DarkYellow
    Write-Host "     New-NetFirewallRule -DisplayName 'StoryCoop-Game' -Direction Inbound -Protocol UDP -LocalPort $($cfg.port) -Action Allow" -ForegroundColor Gray
    Write-Host "     New-NetFirewallRule -DisplayName 'StoryCoop-SaveSync' -Direction Inbound -Protocol TCP -LocalPort $($cfg.sync_port) -Action Allow" -ForegroundColor Gray
}
Write-Host ""

$srvExe = Join-Path $KitDir 'story-coop-server.exe'
$existingSrv = Get-Process -Name 'story-coop-server' -ErrorAction SilentlyContinue
if ($existingSrv -and ($configChanged -or $forceServerRestart)) {
    Write-Host "[4/4] Config or shared save updated — restarting Story Co-op Server..." -ForegroundColor Yellow
    $existingSrv | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 400
    $existingSrv = $null
}
if (-not $existingSrv) {
    Write-Host "[4/4] Starting Story Co-op Server..." -ForegroundColor Yellow
    Start-Process -FilePath $srvExe -ArgumentList @('--config', $SrvToml) -WorkingDirectory $KitDir
    Start-Sleep -Seconds 1
} else {
    Write-Host "[4/4] Story Co-op Server is already running." -ForegroundColor Green
}

# 6. Launch LarpCity directly via bin\launch.ps1 (avoids double pause) connected to localhost as Story Host
$env:REVIVED_SERVER        = "127.0.0.1:$($cfg.port)"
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
$env:REVIVED_LOG           = Join-Path $ModsDir 'story-coop-host.log'

$presets = Join-Path $KitDir 'presets\locations.tsv'
if (Test-Path $presets) { $env:REVIVED_PRESETS = $presets }

$launchPs1 = Join-Path $cfg.larp_root 'bin\launch.ps1'
Write-Host "Launching LarpCity ($($cfg.console)) as $($cfg.name) [$($cfg.character.ToUpper())]..." -ForegroundColor Cyan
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

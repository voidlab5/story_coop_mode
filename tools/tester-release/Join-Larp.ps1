$ErrorActionPreference = 'Stop'
# What you typed last time is offered again (Enter takes it): %APPDATA%\ReVIved\join.json.
# The password is never saved.
$settingsFile = Join-Path $env:APPDATA 'ReVIved\join.json'
$saved = @{}
if (Test-Path -LiteralPath $settingsFile) {
    try { (Get-Content -LiteralPath $settingsFile -Raw | ConvertFrom-Json).PSObject.Properties | ForEach-Object { $saved[$_.Name] = [string]$_.Value } } catch { $saved = @{} }
}
function Ask([string]$text, [string]$key) {
    $old = $saved[$key]
    $answer = (Read-Host $(if ($old) { "$text [Enter = $old]" } else { $text })).Trim().Trim('"')
    if (!$answer -and $old) { $answer = $old }
    $answer
}
function Save-Answers {
    New-Item -ItemType Directory -Force (Split-Path -Parent $settingsFile) | Out-Null
    $saved | ConvertTo-Json | Set-Content -LiteralPath $settingsFile -Encoding UTF8
}
$larp = Ask 'Path to your Larp folder' 'larp'
$launch = Join-Path $larp 'series-s.cmd'
$mods = Join-Path $larp 'mods'
$source = Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'mods') -Filter 'revived-*.dll' | Select-Object -First 1 -ExpandProperty FullName
if (!$source) { throw 'Extract the whole tester ZIP before starting.' }
$presets = Join-Path $PSScriptRoot 'presets\locations.tsv'
$destination = Join-Path $mods (Split-Path -Leaf $source)
if (!(Test-Path -LiteralPath $launch -PathType Leaf) -or !(Test-Path -LiteralPath (Join-Path $larp 'bin\larp.exe') -PathType Leaf)) {
    throw 'Select the Larp folder that contains series-s.cmd and bin\larp.exe.'
}
$saved['larp'] = $larp; Save-Answers
if (Get-Process larp -ErrorAction SilentlyContinue) { throw 'Close larp before starting the tester client.' }
if (!(Test-Path -LiteralPath $source)) { throw 'Extract the whole tester ZIP before starting.' }
if (!(Test-Path -LiteralPath $mods)) { New-Item -ItemType Directory -Path $mods | Out-Null }
# Other ReVIved client DLLs are moved (never deleted) to Larp\mods-off so only this build loads.
$off = Join-Path $larp 'mods-off'
foreach ($old in @(Get-ChildItem -LiteralPath $mods -File -Filter '*.dll' | Where-Object {
    $_.Name -match '^revived(?:\.|-)' -and $_.Name -notlike 'revived-probe-*' -and $_.FullName -ne $destination
})) {
    if (!(Test-Path -LiteralPath $off)) { New-Item -ItemType Directory -Path $off | Out-Null }
    Move-Item -LiteralPath $old.FullName -Destination (Join-Path $off $old.Name) -Force
    Write-Host "Moved $($old.Name) to mods-off"
}
if (!(Test-Path -LiteralPath $destination)) { Copy-Item -LiteralPath $source -Destination $destination }
if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $destination).Hash) {
    throw 'The existing tester DLL differs from this ZIP. Move it aside and run this again.'
}
# Optional: start from a free-roam save (the story prologue locks the player into scripted scenes).
# larp's launch.ps1 always uses Larp\data, so the chosen save is copied into Larp\data\7952987A\saves;
# the current one is copied to Larp\save-backups\<time> first (nothing is deleted).
$suggest = Get-ChildItem -LiteralPath (Join-Path $env:USERPROFILE 'Downloads\revived\saves') -Directory -ErrorAction SilentlyContinue |
    Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName '0009000000000001') } | Select-Object -First 1 -ExpandProperty FullName
$prompt = 'Free-roam save to use: folder or .zip holding 0009000000000001 (Enter = keep your current save)'
if ($suggest) { $prompt = "Free-roam save to use (Enter = $suggest, '-' = keep your current save)" }
if ($saved['save']) { $prompt = "Free-roam save to use (Enter = same as last time: $($saved['save']); '-' = keep your current save)" }
$saveIn = (Read-Host $prompt).Trim().Trim('"')
if (!$saveIn -and $saved['save']) { $saveIn = $saved['save'] }
if (!$saveIn -and $suggest) { $saveIn = $suggest }
$saved['save'] = if ($saveIn) { $saveIn } else { '-' }; Save-Answers
if ($saveIn -and $saveIn -ne '-') {
    $saves = Join-Path $larp 'data\7952987A\saves'
    $tmp = $null
    if ($saveIn -match '\.zip$') {
        if (!(Test-Path -LiteralPath $saveIn -PathType Leaf)) { throw "No such file: $saveIn" }
        $tmp = Join-Path $env:TEMP ("revived-save-" + [Guid]::NewGuid().ToString('N'))
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory($saveIn, $tmp)
        $saveIn = $tmp
    }
    $src = if ((Split-Path -Leaf $saveIn) -eq '0009000000000001') { $saveIn } else { Join-Path $saveIn '0009000000000001' }
    if (!(Test-Path -LiteralPath $src -PathType Container)) {
        # e.g. a ZIP of "vice city cpt3\0009000000000001": look up to two folders down.
        $found = Get-ChildItem -LiteralPath $saveIn -Directory -Recurse -Depth 2 -Filter '0009000000000001' -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($found) { $src = $found.FullName }
    }
    if (!(Test-Path -LiteralPath $src -PathType Container)) { throw "That save has no 0009000000000001 folder: $saveIn" }
    $current = Join-Path $saves '0009000000000001'
    if (Test-Path -LiteralPath $current) {
        $backup = Join-Path $larp ("save-backups\{0:yyyyMMdd-HHmmss}" -f (Get-Date))
        New-Item -ItemType Directory -Force $backup | Out-Null
        Copy-Item -LiteralPath $current -Destination $backup -Recurse -Force
        Write-Host "Your current save was copied to $backup"
        Remove-Item -LiteralPath $current -Recurse -Force
    }
    New-Item -ItemType Directory -Force $saves | Out-Null
    Copy-Item -LiteralPath $src -Destination $saves -Recurse -Force
    if ($tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue }
    Write-Host "Using the save from $src"
}
$hostAddress = Ask 'Host VPN IPv4 (ask the host)' 'host'
$parsed = $null
if (![Net.IPAddress]::TryParse($hostAddress, [ref]$parsed) -or $parsed.AddressFamily -ne [Net.Sockets.AddressFamily]::InterNetwork -or $parsed.ToString() -ne $hostAddress -or $hostAddress -eq '0.0.0.0') { throw 'Enter the host VPN IPv4, without a port.' }
$player = Ask 'Your player name' 'name'
if (!$player -or [Text.Encoding]::UTF8.GetByteCount($player) -gt 24 -or $player -match '[\p{Cc}]') { throw 'Player name must be 1 to 24 UTF-8 bytes.' }
$saved['host'] = $hostAddress; $saved['name'] = $player; Save-Answers
$secret = Read-Host 'ReVIved server password (Enter when none)' -AsSecureString
$env:REVIVED_PASSWORD = [Net.NetworkCredential]::new('', $secret).Password
$env:REVIVED_SERVER = "${hostAddress}:7777"
$env:REVIVED_NAME = $player
$env:REVIVED_ENABLED = '1'
$env:REVIVED_PUPPETS = '1'
$env:REVIVED_DEDICATED = '1'
$env:REVIVED_OVERLAY = '0'
$env:REVIVED_GAME_THREAD = '0'
# World sync: on here always; it only does anything when the host's server has it switched on.
$env:REVIVED_AMBIENT = '1'
$env:REVIVED_AMBIENT_PEDS = '1'
if (Test-Path -LiteralPath $presets) { $env:REVIVED_PRESETS = $presets }
$env:REVIVED_LOG = Join-Path $mods 'revived-lan-client.log'
# The game replaces its logs at every start. The last session's are kept first (a crash is in them):
# Larp\revived-logs\<when that session ended>, the ten newest. Send-Logs.cmd zips them for the host.
$keep = Join-Path $larp 'revived-logs'
$last = @($env:REVIVED_LOG, (Join-Path $larp 'logs\play.log'), (Join-Path $larp 'logs\play.log.err'), (Join-Path $mods 'revived-lan-status.json')) |
    Where-Object { Test-Path -LiteralPath $_ -PathType Leaf }
if ($last) {
    $when = ($last | ForEach-Object { (Get-Item -LiteralPath $_).LastWriteTime } | Sort-Object | Select-Object -Last 1)
    $dir = Join-Path $keep ('{0:yyyyMMdd-HHmmss}' -f $when)
    if (!(Test-Path -LiteralPath $dir)) {
        New-Item -ItemType Directory -Force $dir | Out-Null
        $last | ForEach-Object { Copy-Item -LiteralPath $_ -Destination $dir -Force }
    }
    Get-ChildItem -LiteralPath $keep -Directory | Sort-Object Name -Descending | Select-Object -Skip 10 | ForEach-Object { Remove-Item -LiteralPath $_.FullName -Recurse -Force }
}
$env:REVIVED_CLIENT_STATUS = Join-Path $mods 'revived-lan-status.json'
Write-Host "Starting larp (Series S) as $player -> ${hostAddress}:7777. Client log: $env:REVIVED_LOG"
try { & $launch } finally { Remove-Item Env:REVIVED_PASSWORD -ErrorAction SilentlyContinue }

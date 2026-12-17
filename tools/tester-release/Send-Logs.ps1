$ErrorActionPreference = 'Stop'
# Puts this PC's ReVIved logs into one ZIP on the Desktop, to send to the host after a crash or a test.
# In it: the newest logs (client log, larp's play.log and play.log.err), the sessions Join-Larp kept
# (Larp\revived-logs, the five newest), the launcher's session logs and, on the host's PC, the server logs.
# Logs only: no game files, no saves, no password.
$settingsFile = Join-Path $env:APPDATA 'ReVIved\join.json'
$larp = $null; $name = 'player'
if (Test-Path -LiteralPath $settingsFile) {
    try { $s = Get-Content -LiteralPath $settingsFile -Raw | ConvertFrom-Json; $larp = $s.larp; if ($s.name) { $name = $s.name } } catch {}
}
if (!$larp -or !(Test-Path -LiteralPath $larp)) { $larp = (Read-Host 'Path to your Larp folder').Trim().Trim('"') }
if (!(Test-Path -LiteralPath $larp -PathType Container)) { throw "No such folder: $larp" }
$stamp = '{0:yyyyMMdd-HHmmss}' -f (Get-Date)
$safe = ($name -replace '[^A-Za-z0-9_-]', '_')
$work = Join-Path $env:TEMP "revived-logs-$stamp"
New-Item -ItemType Directory -Force $work | Out-Null
$count = 0
function Take([string]$path, [string]$into) {
    if (Test-Path -LiteralPath $path -PathType Leaf) {
        $to = Join-Path $work $into
        New-Item -ItemType Directory -Force $to | Out-Null
        Copy-Item -LiteralPath $path -Destination $to -Force
        $script:count++
    }
}
foreach ($f in @('mods\revived-lan-client.log', 'mods\revived-lan-status.json', 'logs\play.log', 'logs\play.log.err', 'logs\play-2.log', 'logs\play-2.log.err', 'BUILD.txt')) {
    Take (Join-Path $larp $f) 'newest'
}
$kept = Join-Path $larp 'revived-logs'
if (Test-Path -LiteralPath $kept) {
    Get-ChildItem -LiteralPath $kept -Directory | Sort-Object Name -Descending | Select-Object -First 5 | ForEach-Object {
        $d = $_; Get-ChildItem -LiteralPath $d.FullName -File | ForEach-Object { Take $_.FullName (Join-Path 'earlier' $d.Name) }
    }
}
$sessions = Join-Path $env:APPDATA 'ReVIved\sessions'
if (Test-Path -LiteralPath $sessions) {
    Get-ChildItem -LiteralPath $sessions -Directory | Sort-Object LastWriteTime -Descending | Select-Object -First 5 | ForEach-Object {
        $d = $_; Get-ChildItem -LiteralPath $d.FullName -File | Where-Object { $_.Length -lt 20MB } | ForEach-Object { Take $_.FullName (Join-Path 'launcher' $d.Name) }
    }
}
Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'server') -Filter 'server-*.log' -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 3 | ForEach-Object { Take $_.FullName 'server' }
if ($count -eq 0) { Remove-Item -LiteralPath $work -Recurse -Force; throw "No ReVIved logs found under $larp." }
$zip = Join-Path ([Environment]::GetFolderPath('Desktop')) "ReVIved-logs-$safe-$stamp.zip"
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($work, $zip)
Remove-Item -LiteralPath $work -Recurse -Force
Write-Host ''
Write-Host "$count log files are in: $zip"
Write-Host 'Send that ZIP to the host (Discord is fine). Say what you were doing and roughly when it crashed.'
Start-Process explorer.exe "/select,`"$zip`""

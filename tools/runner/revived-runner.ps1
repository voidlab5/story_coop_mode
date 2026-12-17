# revived-runner.ps1 - ReVIved's hands-off test runner for larp on the tester's PC (Agent A, task A69)
#
# Runs test jobs one after another with nobody at the PC. Agents drop job files (*.json) into
# runner\queue\ through the Claude desktop link. For each job this script:
#   1. copies the tester's saves (Larp\data, snapshotted once into runner\data-base) into the job's own
#      folder, so autosaves in a test never touch the tester's own saves;
#   2. starts Larp\bin\larp.exe the way series-s.cmd does (launch.ps1's switches), plus LARP_CONTROLS=mnk,
#      LARP_SKIP_INTRO=1 and the job's REVIVED_* / LARP_* env, with REVIVED_STATUS_FILE / REVIVED_SNAP_DIR
#      pointing into the job's results folder;
#   3. until the probe's status file says phase=in_world, taps Enter (= the A button in larp's default keys)
#      every 2 s, only while the larp window is in front (it brings it to the front first, and never sends
#      a key to any other window);
#   4. in the world, plays the job's scripted actions (hold a key, move the mouse), takes screenshots;
#   5. stops larp after the job's world time (or its cap), writes runner\results\<id>\result.json and moves
#      the job file to runner\done\.
#
# 0.2.0: job "saves_from" (a folder holding 0009000000000001\, or a .zip of it, under Downloads: the job's saves
# are replaced by a copy of it),
# job "mods" (the revived-*.dll names to keep in Larp\mods; other revived-*.dll are moved to Larp\mods-off\,
# never deleted), self-update (a new script in runner\update\ replaces this one between jobs; the old one is
# kept in runner\old\) and a STOP file left from before is cleared at start.
#
# 0.3.0: job "bot" (A69): starts revived-server and revived-bot from runner\bin\<bin>\ (checked against the job's
# SHA-256 when given) on loopback for the job: the server before larp, the bots when the world is reached (or at
# once with "bots_at": "start"); stdout to results\<id>\server.log / bot-<name>.log; all stopped at the end.
# 0.3.2 (A75): a bot entry may add latency_ms, jitter_ms, loss (0..1) and seed: passed to revived-bot as its
# --latency-ms/--jitter-ms/--loss/--seed bad-link simulation (bots from 0.0.21-a1 on).
# 0.3.4 (A74): die_at and respawn_after (seconds) too: --die-at/--respawn-after (bots from 0.0.25-a1 on).
# 0.3.5 (A77): model (hex, low 32 bits of a ped model hash): --model (bots from 0.0.31-a1 on).
# 0.3.6 (A70): speed, drive_from, drive_to (numbers) and vehicle (hex) for --speed/--drive-from/--drive-to/--vehicle.
# 0.3.7 (A77): outfit ("hash:variant,...") for --outfit (bots from 0.0.33-a1 on).
# 0.3.8: job "larp": another larp folder beside Larp (name Larp*, e.g. "Larp-1.2") for that job only; default Larp.
# 0.3.10 (B103): bot "weapon" (hex) -> --weapon, "shoot_every" (s) -> --shoot-every (bots from 0.0.41 on).
# 0.3.11 (A80): job bot "ambient": true -> revived-server --ambient; bot "ambient_host" (count) -> --ambient-host N
# (both from 0.0.47 on). A81: bot "vehicle_shape": "bot"|"client"|"client-0.0.34" -> --vehicle-shape (0.0.35 on).
# 0.3.12 (A90/B108): bot "hit_target" (name or id) -> --hit-target, "hit_every" (s), "hit_damage" (bots 0.0.49 on).
# 0.3.9 (A84): job "close_gracefully": true -> at the end, CloseMainWindow() on larp, wait up to 15 s for it to exit
# (result.json close_s / closed_by_itself), then the usual forced stop.
#
# Stop it: close this window, or create a file named STOP in the runner folder. While the tester plays
# (a larp.exe it didn't start is running), it waits. PAUSED.txt in the runner folder: it waits too.
#
# Safety: it only starts Larp\bin\larp.exe, with the game from Larp\game-dir.txt. Logs, screenshots and
# memory snapshots stay on this PC: agents read them through the desktop link, never commit them.
param(
    [string]$Root = $PSScriptRoot,
    [string]$Larp = (Join-Path (Split-Path -Parent $PSScriptRoot) 'Larp')
)
$ErrorActionPreference = 'Continue'
$Version = 'revived-runner 0.4.8 (A93: two games side by side, command files, live.txt: shot/fire/end; a hung game is not photographed)'
$Queue = Join-Path $Root 'queue'; $Done = Join-Path $Root 'done'; $Results = Join-Path $Root 'results'
$DataBase = Join-Path $Root 'data-base'
$LogFile = Join-Path $Root 'runner.log'; $StatusFile = Join-Path $Root 'status.json'
$LarpExe = Join-Path $Larp 'bin\larp.exe'
$LarpHome = $Larp
$Downloads = Split-Path -Parent (Split-Path -Parent $Root)   # ...\Downloads (saves_from must be under it)
foreach ($d in @($Queue, $Done, $Results)) { New-Item -ItemType Directory -Force $d | Out-Null }

function Say([string]$m) {
    $line = '{0:yyyy-MM-ddTHH:mm:ssZ} {1}' -f (Get-Date).ToUniversalTime(), $m
    Write-Host $line; Add-Content -LiteralPath $LogFile -Value $line -Encoding UTF8
}
function Set-Status([string]$state, [string]$job = '', $extra = @{}) {
    $o = [ordered]@{ runner = $Version; state = $state; job = $job; utc = (Get-Date).ToUniversalTime().ToString('o') }
    foreach ($k in $extra.Keys) { $o[$k] = $extra[$k] }
    ($o | ConvertTo-Json -Depth 5) | Set-Content -LiteralPath $StatusFile -Encoding UTF8
}

Add-Type -AssemblyName System.Drawing, System.Windows.Forms -ErrorAction SilentlyContinue
Add-Type -ErrorAction SilentlyContinue -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class RvWin {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [StructLayout(LayoutKind.Sequential)] public struct KEYBDINPUT { public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
    [StructLayout(LayoutKind.Sequential)] public struct MOUSEINPUT { public int dx; public int dy; public uint mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
    [StructLayout(LayoutKind.Explicit)] public struct INPUTUNION { [FieldOffset(0)] public MOUSEINPUT mi; [FieldOffset(0)] public KEYBDINPUT ki; }
    [StructLayout(LayoutKind.Sequential)] public struct INPUT { public uint type; public INPUTUNION u; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll", SetLastError = true)] public static extern uint SendInput(uint n, INPUT[] inputs, int size);
    [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint code, uint mapType);
    public static uint Key(ushort vk, bool up) {
        INPUT[] i = new INPUT[1]; i[0].type = 1; i[0].u.ki.wVk = vk; i[0].u.ki.wScan = (ushort)MapVirtualKey(vk, 0);
        i[0].u.ki.dwFlags = up ? 2u : 0u; return SendInput(1, i, Marshal.SizeOf(typeof(INPUT)));
    }
    public static uint MouseMove(int dx, int dy) {
        INPUT[] i = new INPUT[1]; i[0].type = 0; i[0].u.mi.dx = dx; i[0].u.mi.dy = dy; i[0].u.mi.dwFlags = 1;
        return SendInput(1, i, Marshal.SizeOf(typeof(INPUT)));
    }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern IntPtr GetDesktopWindow();
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    public static void Center(IntPtr h) { RECT r; if (GetWindowRect(h, out r)) { SetCursorPos((r.L + r.R) / 2, (r.T + r.B) / 2); } }
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hh, bool repaint);
    [DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint action, uint param, out RECT r, uint winini);
    public static uint MouseBtn(uint flags) {
        INPUT[] i = new INPUT[1]; i[0].type = 0; i[0].u.mi.dwFlags = flags;
        return SendInput(1, i, Marshal.SizeOf(typeof(INPUT)));
    }
    public static uint PidOf(IntPtr h) { uint p; GetWindowThreadProcessId(h, out p); return p; }
}
"@
try { [void][RvWin]::SetProcessDPIAware() } catch {}

function Get-LarpProcs { @(Get-Process -Name larp -ErrorAction SilentlyContinue) }

# The larp window in front, or $false. Alt tap first: Windows lets a process that just "pressed a key" take
# the foreground.
function Focus-Larp($proc) {
    try { $proc.Refresh() } catch { return $false }
    $h = $proc.MainWindowHandle
    if ($h -eq [IntPtr]::Zero) { return $false }
    if ([RvWin]::PidOf([RvWin]::GetForegroundWindow()) -eq [uint32]$proc.Id) { return $true }
    if ([RvWin]::IsIconic($h)) { [void][RvWin]::ShowWindow($h, 9) }
    [RvWin]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero); [RvWin]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)
    [void][RvWin]::SetForegroundWindow($h)
    Start-Sleep -Milliseconds 150
    return ([RvWin]::PidOf([RvWin]::GetForegroundWindow()) -eq [uint32]$proc.Id)
}

# A key tap or hold, only into larp. Returns $true if sent.
function Send-Key($proc, [int]$vk, [double]$holdSeconds = 0.08) {
    if (-not (Focus-Larp $proc)) { return $false }
    [void][RvWin]::Key([uint16]$vk, $false)
    Start-Sleep -Milliseconds ([int]([math]::Max(0.03, $holdSeconds) * 1000))
    [void][RvWin]::Key([uint16]$vk, $true)
    return $true
}

# 0.4.7 (tester, 2026-12-07): two-game jobs sit side by side, nothing overlapping: game 1 fills the left half of
# the work area (the desktop without the taskbar), game 2 the right half. $side is 0 (left) or 1 (right).
function Place-Game($p, [int]$side) {
    try {
        $p.Refresh(); $h = $p.MainWindowHandle
        if ($h -eq [IntPtr]::Zero) { return $false }
        $dr = New-Object RvWin+RECT
        [void][RvWin]::GetWindowRect([RvWin]::GetDesktopWindow(), [ref]$dr)
        $wa = New-Object RvWin+RECT
        $got = [RvWin]::SystemParametersInfo(0x30, 0, [ref]$wa, 0)
        # The work area must be in the units GetWindowRect uses (0.4.3: another API reported a scaled size).
        if (-not $got -or [math]::Abs(($wa.R - $wa.L) - ($dr.R - $dr.L)) -gt 4) {
            $wa = $dr; $wa.B = $dr.B - [int](($dr.B - $dr.T) * 0.045)
        }
        $hw = [int](($wa.R - $wa.L) / 2); $hh = [int]($wa.B - $wa.T)
        [void][RvWin]::ShowWindow($h, 4)
        [void][RvWin]::MoveWindow($h, $wa.L + $side * $hw, $wa.T, $hw, $hh, $true)
        Say "window placed: game $($side + 1) at x $($wa.L + $side * $hw), ${hw}x${hh}"
        return $true
    } catch { Say "placing a window failed: $($_.Exception.Message)"; return $false }
}

function Save-Shot([string]$path, $proc) {
    try {
        $proc.Refresh(); $h = $proc.MainWindowHandle
        $r = New-Object RvWin+RECT
        if ($h -eq [IntPtr]::Zero -or -not [RvWin]::GetWindowRect($h, [ref]$r)) { return }
        $w = $r.R - $r.L; $hh = $r.B - $r.T
        if ($w -lt 100 -or $hh -lt 100) { return }
        $bmp = New-Object System.Drawing.Bitmap $w, $hh
        $g = [System.Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc()
        $ok = [RvWin]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
        # A flip-model D3D12 window can come back black from PrintWindow: copy the screen area instead when
        # larp is in front.
        if (-not $ok -or [RvWin]::PidOf([RvWin]::GetForegroundWindow()) -eq [uint32]$proc.Id) {
            $g2 = [System.Drawing.Graphics]::FromImage($bmp)
            $g2.CopyFromScreen($r.L, $r.T, 0, 0, (New-Object System.Drawing.Size $w, $hh)); $g2.Dispose()
        }
        $div = if ($w -gt 1600) { 2 } else { 1 }
        $small = New-Object System.Drawing.Bitmap $bmp, ([int]($w / $div)), ([int]($hh / $div))
        $codec = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object { $_.MimeType -eq 'image/jpeg' }
        $ep = New-Object System.Drawing.Imaging.EncoderParameters 1
        $ep.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter ([System.Drawing.Imaging.Encoder]::Quality), 75L
        $small.Save($path, $codec, $ep); $small.Dispose(); $bmp.Dispose()
    } catch { Say "screenshot failed: $($_.Exception.Message)" }
}

function Read-Probe([string]$path) {
    $o = @{}
    if (Test-Path -LiteralPath $path) {
        foreach ($l in @(Get-Content -LiteralPath $path -ErrorAction SilentlyContinue)) {
            $k, $v = $l -split '=', 2; if ($k) { $o[$k.Trim()] = "$v".Trim() }
        }
    }
    return $o
}

function Hash([string]$p) { try { (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash } catch { '' } }

# A69 bot step: an exe from runner\bin\<bin>\ only, its SHA-256 checked when the job gives one.
function Bot-Exe($bot, [string]$name) {
    $bin = [string]$bot.bin
    if ($bin -notmatch '^[A-Za-z0-9._-]+$') { throw "bot.bin '$bin': letters, digits, . _ - only" }
    $exe = Join-Path (Join-Path (Join-Path $Root 'bin') $bin) $name
    if (-not (Test-Path -LiteralPath $exe)) { throw "bot: no $exe" }
    $want = $null; if ($bot.sha256) { $want = [string]$bot.sha256.$name }
    $have = Hash $exe
    if ($want -and $have -ne $want.ToUpper()) { throw "bot: $name SHA-256 $have, job wants $want" }
    return @{ path = $exe; sha256 = $have }
}
function Start-Logged([string]$exe, [string[]]$argv, [string]$log) {
    return Start-Process -FilePath $exe -ArgumentList $argv -PassThru -NoNewWindow -WorkingDirectory (Split-Path -Parent $exe) `
        -RedirectStandardOutput $log -RedirectStandardError ($log + '.err')
}

function Run-Job($jobFile) {
    $job = Get-Content -LiteralPath $jobFile.FullName -Raw | ConvertFrom-Json
    $id = if ($job.id) { [string]$job.id } else { $jobFile.BaseName }
    if ($id -notmatch '^[A-Za-z0-9._-]+$') { throw "job id '$id': letters, digits, . _ - only" }
    # 0.3.8: a job may name another larp folder beside the default one (Larp*), for that job only.
    if ($job.larp) {
        $ln = [string]$job.larp
        if ($ln -notmatch '^Larp[A-Za-z0-9._-]*$') { throw "larp '$ln': a folder name starting with Larp" }
        $script:Larp = Join-Path (Split-Path -Parent $LarpHome) $ln
        $script:LarpExe = Join-Path $script:Larp 'bin\larp.exe'
        if (-not (Test-Path -LiteralPath $script:LarpExe)) { throw "larp '$ln': no bin\larp.exe" }
        Say "job ${id}: larp folder $($script:Larp)"
    }
    $out = Join-Path $Results $id
    if (Test-Path -LiteralPath $out) { $out = "$out-$((Get-Date).ToString('yyyyMMddHHmmss'))" }
    New-Item -ItemType Directory -Force $out | Out-Null
    $maxSeconds = if ($job.max_seconds) { [int]$job.max_seconds } else { 900 }
    $worldSeconds = if ($job.world_seconds) { [int]$job.world_seconds } else { 60 }
    $shotEvery = if ($job.screenshot_every) { [int]$job.screenshot_every } else { 30 }
    $console = if ($job.console) { [string]$job.console } else { 'series-s' }
    $pressEnter = -not ($job.press_enter -eq $false)

    $result = [ordered]@{ id = $id; runner = $Version; started_utc = (Get-Date).ToUniversalTime().ToString('o'); console = $console
        larp_exe_sha256 = (Hash $LarpExe); mods = @() }
    foreach ($m in @(Get-ChildItem -LiteralPath (Join-Path $Larp 'mods') -File -ErrorAction SilentlyContinue)) {
        $result.mods += [ordered]@{ name = $m.Name; sha256 = (Hash $m.FullName) }
    }

    # The job's own copy of the tester's saves, or of the job's saves_from.
    $data = Join-Path $out 'data'
    Copy-Item -LiteralPath $DataBase -Destination $data -Recurse -Force
    if ($job.saves_from) {
        $src = [string]$job.saves_from
        if (-not ($src.StartsWith($Downloads, [StringComparison]::OrdinalIgnoreCase))) { throw "saves_from must be under $Downloads" }
        $saves = Join-Path $data '7952987A\saves'
        Remove-Item -LiteralPath $saves -Recurse -Force -ErrorAction SilentlyContinue
        New-Item -ItemType Directory -Force $saves | Out-Null
        if ($src -match '\.zip$') {
            # A zip of the 0009000000000001 folder (as the tester keeps saves): read, never changed.
            if (-not (Test-Path -LiteralPath $src)) { throw "saves_from: no $src" }
            # Two-argument ExtractToDirectory: works in Windows PowerShell 5.1 and 7 ($saves was just emptied).
            Add-Type -AssemblyName System.IO.Compression.FileSystem
            [IO.Compression.ZipFile]::ExtractToDirectory($src, $saves)
            if (-not (Test-Path -LiteralPath (Join-Path $saves '0009000000000001'))) { throw "saves_from: $src has no 0009000000000001 folder" }
        } else {
            if ((Split-Path -Leaf $src) -ne '0009000000000001') { $src = Join-Path $src '0009000000000001' }
            if (-not (Test-Path -LiteralPath $src)) { throw "saves_from: no $src" }
            Copy-Item -LiteralPath $src -Destination $saves -Recurse -Force
        }
        $result.saves_from = $src
        Say "job ${id}: saves from $src"
    }
    # 0.4.0 (A93): a second game gets its own copy of the same saves, made before the first game opens them.
    if ($job.second) { Copy-Item -LiteralPath $data -Destination (Join-Path $out 'data2') -Recurse -Force }
    # Only the job's mods active: other revived-*.dll go to Larp\mods-off\ (moved, never deleted).
    if ($job.mods) {
        $keep = @($job.mods | ForEach-Object { [string]$_ })
        $off = Join-Path $Larp 'mods-off'; New-Item -ItemType Directory -Force $off | Out-Null
        foreach ($m in @(Get-ChildItem -LiteralPath (Join-Path $Larp 'mods') -Filter 'revived-*.dll' -File -ErrorAction SilentlyContinue)) {
            if ($keep -notcontains $m.Name) { Move-Item -LiteralPath $m.FullName -Destination (Join-Path $off $m.Name) -Force; Say "mods: $($m.Name) moved to mods-off" }
        }
        foreach ($k in $keep) {
            $p = Join-Path (Join-Path $Larp 'mods') $k
            if (-not (Test-Path -LiteralPath $p)) {
                $o = Join-Path $off $k
                if (Test-Path -LiteralPath $o) { Move-Item -LiteralPath $o -Destination $p -Force; Say "mods: $k moved back from mods-off" }
                else { throw "mods: $k is in neither Larp\mods nor Larp\mods-off" }
            }
        }
        $result.mods = @()
        foreach ($m in @(Get-ChildItem -LiteralPath (Join-Path $Larp 'mods') -File -ErrorAction SilentlyContinue)) {
            $result.mods += [ordered]@{ name = $m.Name; sha256 = (Hash $m.FullName) }
        }
    }

    # larp's switches as launch.ps1 sets them (Series S), nothing from this shell.
    $gameDir = (Get-Content (Join-Path $Larp 'game-dir.txt') -TotalCount 1).Trim()
    $title = Join-Path $gameDir 'game_scarlett_master.exe'
    $envs = [ordered]@{
        LARP_CACHE_DIR = (Join-Path $Larp 'cache'); LARP_DATA_DIR = $data; LARP_FRAME_RATE = '60'
        LARP_DLSS_PATH = (Join-Path $Larp 'bin\dlss'); LARP_FSR_PATH = (Join-Path $Larp 'bin\fsr')
        LARP_DS_TRIGGERS = '1'; LARP_PROMPTS = 'auto'; LARP_TRAINER = '1'
        LARP_CONTROLS = 'mnk'; LARP_SKIP_INTRO = '1'
        REVIVED_STATUS_FILE = (Join-Path $out 'probe-status.txt'); REVIVED_SNAP_DIR = $out; REVIVED_PROBE_SECONDS = [string]($maxSeconds + 60)
        REVIVED_LOG = (Join-Path $out 'revived.log'); REVIVED_CLIENT_STATUS = (Join-Path $out 'client-status.json')
        REVIVED_CMD_FILE = (Join-Path $out 'cmd.txt')
    }
    # 0.4.5 (A93): the client's command file (client/src/game/cmd.rs) and the job's live control file.
    Set-Content -LiteralPath (Join-Path $out 'cmd.txt') -Value '# commands for game 1' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $out 'cmd-2.txt') -Value '# commands for game 2' -Encoding ASCII
    Set-Content -LiteralPath (Join-Path $out 'live.txt') -Value '# shot NAME | fire NAME N [second] | on LABEL <line> | end' -Encoding ASCII
    $liveDone = 0
    if ($job.env) { foreach ($p in $job.env.PSObject.Properties) {
        if ($p.Name -notmatch '^(LARP|REVIVED)_[A-Z0-9_]+$') { throw "env $($p.Name): only LARP_* and REVIVED_*" }
        $envs[$p.Name] = [string]$p.Value } }
    $saved = @{}
    Get-ChildItem env:LARP_*, env:REVIVED_* -ErrorAction SilentlyContinue | ForEach-Object { $saved[$_.Name] = $_.Value; Remove-Item "env:$($_.Name)" }
    foreach ($k in $envs.Keys) { Set-Item "env:$k" $envs[$k] }
    $result.env = $envs

    # A69 bot step: the server first (loopback only).
    $server = $null; $script:bots = @(); $botSpecs = @(); $botsAt = 'world'; $port = 7777
    if ($job.bot) {
        $port = if ($job.bot.port) { [int]$job.bot.port } else { 7777 }
        $srv = Bot-Exe $job.bot 'revived-server.exe'; $botExe = Bot-Exe $job.bot 'revived-bot.exe'
        $result.bot = [ordered]@{ bin = [string]$job.bot.bin; server_sha256 = $srv.sha256; bot_sha256 = $botExe.sha256; port = $port; bots = @() }
        $srvArgs = @('--bind', '127.0.0.1', '--port', [string]$port)
        if ($job.bot.ambient -eq $true) { $srvArgs += @('--ambient') }
        $server = Start-Logged $srv.path $srvArgs (Join-Path $out 'server.log')
        Say "job ${id}: revived-server on 127.0.0.1:$port (pid $($server.Id))"
        $botSpecs = @($job.bot.bots)
        $botsAt = if ($job.bot.bots_at) { [string]$job.bot.bots_at } else { 'world' }
    }
    $startBots = {
        foreach ($b in $botSpecs) {
            $n = if ($b.name) { [string]$b.name } else { 'bot' }
            if ($n -notmatch '^[A-Za-z0-9._-]+$') { Say "bot name '$n' refused"; continue }
            $argv = @('--server', "127.0.0.1:$port", '--name', $n)
            if ($b.circle) { $argv += @('--circle', [string]$b.circle) }
            if ($b.offset) { $argv += @('--offset', [string]$b.offset) }
            if ($b.path) { $argv += @('--path', (Join-Path (Join-Path (Join-Path $Root 'bin') ([string]$job.bot.bin)) ([string]$b.path))) }
            if ($b.chat) { $argv += @('--chat', [string]$b.chat) }
            if ($null -ne $b.vehicle) { if ([string]$b.vehicle -match '^(0x)?[0-9A-Fa-f]{1,8}$') { $argv += @('--vehicle', [string]$b.vehicle) } else { Say "bot '$n': vehicle '$($b.vehicle)' refused" } }
            if ($b.weapon) { if ([string]$b.weapon -match '^(0x)?[0-9A-Fa-f]{1,8}$') { $argv += @('--weapon', [string]$b.weapon) } else { Say "bot '$n': weapon refused" } }
            if ($b.outfit) { if ([string]$b.outfit -match '^[0-9A-Fa-fx:,]+$') { $argv += @('--outfit', [string]$b.outfit) } else { Say "bot '$n': outfit refused" } }
            if ($b.hit_target) { if ([string]$b.hit_target -match '^[A-Za-z0-9._-]+$') { $argv += @('--hit-target', [string]$b.hit_target) } else { Say "bot '$n': hit_target refused" } }
            if ($b.vehicle_shape) { if ([string]$b.vehicle_shape -match '^(bot|client|client-0\.0\.34)$') { $argv += @('--vehicle-shape', [string]$b.vehicle_shape) } else { Say "bot '$n': vehicle_shape refused" } }
            if ($b.model) { if ([string]$b.model -match '^(0x)?[0-9A-Fa-f]{1,8}$') { $argv += @('--model', [string]$b.model) } else { Say "bot '$n': model '$($b.model)' refused" } }
            foreach ($k in @(@('latency_ms','--latency-ms'), @('jitter_ms','--jitter-ms'), @('loss','--loss'), @('seed','--seed'), @('die_at','--die-at'), @('respawn_after','--respawn-after'), @('speed','--speed'), @('drive_from','--drive-from'), @('drive_to','--drive-to'), @('shoot_every','--shoot-every'), @('ambient_host','--ambient-host'), @('hit_every','--hit-every'), @('hit_damage','--hit-damage'))) {
                $v = $b.($k[0])
                if ($null -ne $v) {
                    $d = 0.0
                    if ([double]::TryParse([string]$v, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$d) -and $d -ge 0) {
                        $argv += @($k[1], $d.ToString([Globalization.CultureInfo]::InvariantCulture))
                    } else { Say "bot '$n': $($k[0]) '$v' refused" }
                }
            }
            $p = Start-Logged $botExe.path $argv (Join-Path $out "bot-$n.log")
            $script:bots += $p; Say "job ${id}: bot '$n' started (pid $($p.Id))"
        }
    }
    if ($job.bot -and $botsAt -eq 'start') { & $startBots }

    $args_ = @('run', "`"$title`"", '--execute')
    if ($console -eq 'series-s') { $args_ += @('--console', 'series-s') }
    $args_ += @('--', '-skipToIIS')
    Say "job ${id}: starting larp ($console), cap $maxSeconds s, $worldSeconds s in the world"
    $start = Get-Date
    $proc = Start-Process -FilePath $LarpExe -ArgumentList $args_ -WorkingDirectory $Larp -PassThru -NoNewWindow `
        -RedirectStandardOutput (Join-Path $out 'play.log') -RedirectStandardError (Join-Path $out 'play.log.err')
    foreach ($k in $envs.Keys) { Remove-Item "env:$k" -ErrorAction SilentlyContinue }
    foreach ($k in $saved.Keys) { Set-Item "env:$k" $saved[$k] }

    $worldAt = $null; $reason = ''; $lastEnter = Get-Date '2000-01-01'; $lastShot = Get-Date '2000-01-01'
    $enters = 0; $enterRefused = 0; $done = @{}; $probe = @{}
    $proc2 = $null; $world2At = $null; $start2 = $null; $lastEnter2 = Get-Date '2000-01-01'; $enters2 = 0; $envs2 = $null; $probe2 = @{}
    $script:Tiled = $false; $script:TileState = 0
    while ($true) {
        Start-Sleep -Milliseconds 500
        $now = Get-Date; $t = ($now - $start).TotalSeconds
        if (Test-Path -LiteralPath (Join-Path $Root 'STOP')) { $reason = 'stop_file'; break }
        if ($proc.HasExited) { $reason = "larp_exited_$($proc.ExitCode)"; break }
        if ($t -ge $maxSeconds) { $reason = if ($worldAt) { 'cap' } else { 'never_world' }; break }
        $probe = Read-Probe $envs.REVIVED_STATUS_FILE
        if (-not $worldAt -and $probe.phase -eq 'in_world') {
            $worldAt = $now; $result.world_after_s = [int]$t; Say "world reached after $([int]$t) s (pos $($probe.pos))"
            if ($job.bot -and $botsAt -ne 'start') { & $startBots }
        }
        # 0.4.7: side by side from the start: game 1 left as soon as it has a window, game 2 right as soon as it has.
        if ($job.second -and $job.second.tile -ne $false) {
            if ($script:TileState -lt 1 -and $proc -and -not $proc.HasExited) { if (Place-Game $proc 0) { $script:TileState = 1 } }
            if ($script:TileState -eq 1 -and $proc2 -and -not $proc2.HasExited) { if (Place-Game $proc2 1) { $script:TileState = 2 } }
        }
        # 0.4.0 (A93): the second game. Started once the first is in the world, on its own data folder, log and
        # status files and its own player name; Enter until it is in the world too; then both windows are tiled
        # side by side so each can be screenshotted from the screen without taking the other's focus.
        if ($job.second -and $worldAt -and -not $proc2) {
            $envs2 = [ordered]@{}
            foreach ($k in $envs.Keys) { $envs2[$k] = $envs[$k] }
            $envs2['LARP_DATA_DIR'] = (Join-Path $out 'data2')
            $envs2['REVIVED_STATUS_FILE'] = (Join-Path $out 'probe-status-2.txt')
            $envs2['REVIVED_LOG'] = (Join-Path $out 'revived-2.log')
            $envs2['REVIVED_CLIENT_STATUS'] = (Join-Path $out 'client-status-2.json')
            $envs2['REVIVED_CMD_FILE'] = (Join-Path $out 'cmd-2.txt')
            $snap2 = Join-Path $out 'p2'; New-Item -ItemType Directory -Force $snap2 | Out-Null
            $envs2['REVIVED_SNAP_DIR'] = $snap2
            $envs2['REVIVED_NAME'] = $(if ($job.second.name) { [string]$job.second.name } else { 'player2' })
            if ($job.second.env) { foreach ($p2 in $job.second.env.PSObject.Properties) {
                if ($p2.Name -match '^(LARP|REVIVED)_[A-Z0-9_]+$') { $envs2[$p2.Name] = [string]$p2.Value } } }
            $saved2 = @{}
            Get-ChildItem env:LARP_*, env:REVIVED_* -ErrorAction SilentlyContinue | ForEach-Object { $saved2[$_.Name] = $_.Value; Remove-Item "env:$($_.Name)" }
            foreach ($k in $envs2.Keys) { Set-Item "env:$k" $envs2[$k] }
            $proc2 = Start-Process -FilePath $LarpExe -ArgumentList $args_ -WorkingDirectory $Larp -PassThru -NoNewWindow `
                -RedirectStandardOutput (Join-Path $out 'play-2.log') -RedirectStandardError (Join-Path $out 'play-2.log.err')
            foreach ($k in $envs2.Keys) { Remove-Item "env:$k" -ErrorAction SilentlyContinue }
            foreach ($k in $saved2.Keys) { Set-Item "env:$k" $saved2[$k] }
            $start2 = $now; $result.second = [ordered]@{ name = $envs2['REVIVED_NAME']; pid = $proc2.Id }
            Say "job ${id}: second game started (pid $($proc2.Id), name $($envs2['REVIVED_NAME']))"
        }
        if ($proc2 -and -not $world2At) {
            if ($proc2.HasExited) { $reason = "second_larp_exited_$($proc2.ExitCode)"; break }
            $probe2 = Read-Probe $envs2['REVIVED_STATUS_FILE']
            if ($probe2.phase -eq 'in_world') {
                $world2At = $now; $result.second.world_after_s = [int]($now - $start2).TotalSeconds
                Say "second game in the world after $([int]($now - $start2).TotalSeconds) s (pos $($probe2.pos))"
                # 0.4.7: place both again now that both are in the world (a window can change size on the way).
                if ($job.second.tile -ne $false) { [void](Place-Game $proc 0); [void](Place-Game $proc2 1) }
            } elseif (($now - $lastEnter2).TotalSeconds -ge 2 -and ($now - $start2).TotalSeconds -ge 15) {
                if (Send-Key $proc2 0x0D) { $enters2++ }
                $lastEnter2 = $now
            }
        }
        if (-not $worldAt -and $pressEnter -and ($now - $lastEnter).TotalSeconds -ge 2 -and $t -ge 15) {
            if (Send-Key $proc 0x0D) { $enters++ } else { $enterRefused++ }
            $lastEnter = $now
        }
        if ($shotEvery -gt 0 -and ($now - $lastShot).TotalSeconds -ge $shotEvery) {
            Save-Shot (Join-Path $out ('shot-{0:D4}s.jpg' -f [int]$t)) $proc; $lastShot = $now
        }
        # 0.4.5: live control. Lines of live.txt are run once each, in order: "shot NAME" screenshots every game
        # now, "end" finishes the job. Written by the agent while the job runs (the games stay loaded).
        if ($worldAt) {
            $live = @(Get-Content -LiteralPath (Join-Path $out 'live.txt') -ErrorAction SilentlyContinue | Where-Object { $_ -and $_.Trim() -and -not $_.StartsWith('#') })
            while ($liveDone -lt $live.Count) {
                $ll = ([string]$live[$liveDone]).Trim(); $liveDone++
                # 0.4.7: "on LABEL <line>" holds this line (and the ones after it) until game 1's command log has
                # a "report LABEL", so screenshots and clicks can be written up front and happen at the right step.
                if ($ll -match '^on\s+([A-Za-z0-9._-]+)\s+(.+)$') {
                    $onLabel = $Matches[1]; $onRest = ([string]$Matches[2]).Trim()
                    $onHit = $false
                    try {
                        $onLog = Join-Path $out 'cmd.txt.log'
                        if (Test-Path -LiteralPath $onLog) { $onHit = [bool](Select-String -LiteralPath $onLog -SimpleMatch "label=$onLabel " -Quiet) }
                    } catch {}
                    if (-not $onHit) { $liveDone--; break }
                    $ll = $onRest
                }
                if ($ll -eq 'end') { $reason = 'live_end' }
                elseif ($ll -match '^shot\s+([A-Za-z0-9._-]+)$') {
                    $sn = $Matches[1]
                    Save-Shot (Join-Path $out ("live-${sn}.jpg")) $proc
                    # 0.4.8 (c93-69): game 2 had stopped (unhandled exception, window still there); PrintWindow on
                    # it blocked the runner for 225 s and markers 2-13 were never photographed. A window that
                    # does not answer is skipped.
                    if ($proc2 -and -not $proc2.HasExited) {
                        $proc2.Refresh()
                        if ($proc2.Responding) { Save-Shot (Join-Path $out ("live-${sn}-p2.jpg")) $proc2 } else { Say "live: shot ${sn}: game 2 does not respond, not photographed" }
                    }
                    Say "live: shot $sn"
                } elseif ($ll -match '^fire\s+([A-Za-z0-9._-]+)\s+(\d+)(\s+second)?$') {
                    # 0.4.6: real input. Holds the right mouse button on game 1 (or "second"), screenshots every
                    # game 1.5 s in (live-NAME-aim), clicks N times, screenshots again (live-NAME-fired), releases.
                    $sn = $Matches[1]; $fn = [int]$Matches[2]
                    $ft = if ($Matches[3] -and $proc2 -and -not $proc2.HasExited) { $proc2 } else { $proc }
                    $fok = Focus-Larp $ft
                    if ($fok) {
                        try { $ft.Refresh(); [RvWin]::Center($ft.MainWindowHandle) } catch {}
                        Start-Sleep -Milliseconds 200
                        [void][RvWin]::MouseBtn(8)
                        Start-Sleep -Milliseconds 1500
                        Save-Shot (Join-Path $out ("live-${sn}-aim.jpg")) $proc
                        if ($proc2 -and -not $proc2.HasExited) { Save-Shot (Join-Path $out ("live-${sn}-aim-p2.jpg")) $proc2 }
                        for ($fs = 0; $fs -lt $fn; $fs++) { [void][RvWin]::MouseBtn(2); Start-Sleep -Milliseconds 80; [void][RvWin]::MouseBtn(4); Start-Sleep -Milliseconds 450 }
                        Save-Shot (Join-Path $out ("live-${sn}-fired.jpg")) $proc
                        if ($proc2 -and -not $proc2.HasExited) { Save-Shot (Join-Path $out ("live-${sn}-fired-p2.jpg")) $proc2 }
                        Start-Sleep -Milliseconds 400
                        [void][RvWin]::MouseBtn(16)
                    }
                    Say "live: fire $sn, $fn clicks ($(if ($fok) { 'sent' } else { 'NOT sent: larp not in front' }))"
                } else { Say "live: unknown line '$ll'" }
            }
            if ($reason -eq 'live_end') { break }
        }
        if ($worldAt) {
            # With a second game, the job's action clock starts when that one is in the world too.
            # 0.4.1: minus `second.settle` s (default 45): the probe says in_world while the save's load-in
            # flyover still plays (c93-02: game 2 showed the skyline camera for the first actions).
            $settle = [double]$(if ($job.second -and $job.second.settle) { $job.second.settle } else { 45 })
            $w = if ($job.second) { if ($world2At) { ($now - $world2At).TotalSeconds - $settle } else { -99999 } } else { ($now - $worldAt).TotalSeconds }
            $i = 0
            foreach ($a in @($job.actions)) {
                # 0.4.2: "clock": "first" times an action from game 1 reaching the world, "second" from game 2
                # reaching it (no settle); default is the job clock.
                $wa = if ($a -and $a.clock -eq 'first') { ($now - $worldAt).TotalSeconds } elseif ($a -and $a.clock -eq 'second') { if ($world2At) { ($now - $world2At).TotalSeconds } else { -99999 } } else { $w }
                if ($a -and -not $done.ContainsKey($i) -and $wa -ge [double]$a.at) {
                    $done[$i] = $true
                    $tp = if ($a.to -eq 'second' -and $proc2) { $proc2 } else { $proc }
                    if ($a.aim) {
                        # 0.4.0: hold the right mouse button for `aim` s; `shots` left clicks from 1.2 s in; an
                        # optional `shot` name takes screenshots (both windows when tiled) 1 s into the aim.
                        $ok = Focus-Larp $tp
                        if ($ok) {
                            try { $tp.Refresh(); [RvWin]::Center($tp.MainWindowHandle) } catch {}
                            Start-Sleep -Milliseconds 200
                            [void][RvWin]::MouseBtn(8)
                            Start-Sleep -Milliseconds 1000
                            if ($a.shot) {
                                Save-Shot (Join-Path $out ('shot-w{0:D4}s-{1}.jpg' -f [int]$w, $a.shot)) $proc
                                if ($proc2 -and -not $proc2.HasExited) { Save-Shot (Join-Path $out ('shot-w{0:D4}s-{1}-p2.jpg' -f [int]$w, $a.shot)) $proc2 }
                            }
                            $nshots = [int]$(if ($a.shots) { $a.shots } else { 0 })
                            for ($s = 0; $s -lt $nshots; $s++) { [void][RvWin]::MouseBtn(2); Start-Sleep -Milliseconds 80; [void][RvWin]::MouseBtn(4); Start-Sleep -Milliseconds 500 }
                            Start-Sleep -Milliseconds ([int]([math]::Max(0.2, [double]$a.aim - 1.0 - 0.58 * $nshots) * 1000))
                            [void][RvWin]::MouseBtn(16)
                        }
                        Say "action at $([int]$w) s: aim $($a.aim) s, shots $($a.shots) ($(if ($ok) { 'sent' } else { 'NOT sent: larp not in front' }))"
                    } elseif ($a.key -and ($a.mouse_dx -or $a.mouse_dy)) {
                        # 0.3.13 (A93): a key held while the mouse moves (weapon wheel: Tab + drag).
                        $vk = if ([string]$a.key -match '^0x') { [Convert]::ToInt32([string]$a.key, 16) } else { [int][char]([string]$a.key).ToUpper() }
                        $hold = [double]$(if ($a.hold) { $a.hold } else { 1.5 })
                        $ok = Focus-Larp $tp
                        if ($ok) {
                            try { $tp.Refresh(); [RvWin]::Center($tp.MainWindowHandle) } catch {}
                            Start-Sleep -Milliseconds 200
                            [void][RvWin]::Key([uint16]$vk, $false)
                            Start-Sleep -Milliseconds 350
                            $steps = 20; for ($s = 0; $s -lt $steps; $s++) { [void][RvWin]::MouseMove([int]($a.mouse_dx / $steps), [int]($a.mouse_dy / $steps)); Start-Sleep -Milliseconds 25 }
                            Start-Sleep -Milliseconds ([int]([math]::Max(0.1, $hold - 0.85) * 1000))
                            [void][RvWin]::Key([uint16]$vk, $true)
                        }
                        Say "action at $([int]$w) s: key $($a.key) held $hold s with mouse $($a.mouse_dx),$($a.mouse_dy) ($(if ($ok) { 'sent' } else { 'NOT sent: larp not in front' }))"
                    } elseif ($a.key) {
                        $vk = if ([string]$a.key -match '^0x') { [Convert]::ToInt32([string]$a.key, 16) } else { [int][char]([string]$a.key).ToUpper() }
                        $ok = $false
                        for ($try = 0; $try -lt 4 -and -not $ok; $try++) {
                            $ok = Send-Key $tp $vk ([double]$(if ($a.hold) { $a.hold } else { 0.1 }))
                            if (-not $ok) { Start-Sleep -Milliseconds 500 }
                        }
                        Say "action at $([int]$w) s: key $($a.key) hold $($a.hold) s ($(if ($ok) { 'sent' } else { 'NOT sent: larp not in front' }))"
                    } elseif ($a.mouse_dx -or $a.mouse_dy) {
                        $ok = Focus-Larp $tp
                        if ($ok) { $steps = 20; for ($s = 0; $s -lt $steps; $s++) { [void][RvWin]::MouseMove([int]($a.mouse_dx / $steps), [int]($a.mouse_dy / $steps)); Start-Sleep -Milliseconds 25 } }
                        Say "action at $([int]$w) s: mouse $($a.mouse_dx),$($a.mouse_dy) ($(if ($ok) { 'sent' } else { 'NOT sent' }))"
                    } elseif ($a.shot) {
                        Save-Shot (Join-Path $out ('shot-w{0:D4}s-{1}.jpg' -f [int]$w, $a.shot)) $proc
                        if ($proc2 -and -not $proc2.HasExited) { Save-Shot (Join-Path $out ('shot-w{0:D4}s-{1}-p2.jpg' -f [int]$w, $a.shot)) $proc2 }
                    }
                }
                $i++
            }
            if ($w -ge $worldSeconds) { $reason = 'time_up'; break }
        }
        Set-Status 'running' $id @{ seconds = [int]$t; in_world = $(if ($worldAt) { [int]($now - $worldAt).TotalSeconds } else { $null }); probe_phase = $probe.phase; enters = $enters }
    }
    Say "stopping ${id} ($reason)"
    if (-not $proc.HasExited) { Save-Shot (Join-Path $out 'shot-last.jpg') $proc }
    if ($job.close_gracefully -and -not $proc.HasExited) {
        $c0 = Get-Date
        try { [void]$proc.CloseMainWindow() } catch {}
        $closed = $proc.WaitForExit(15000)
        $result.close_s = [math]::Round(((Get-Date) - $c0).TotalSeconds, 2); $result.closed_by_itself = $closed
        Say "graceful close: exited=$closed after $($result.close_s) s"
        Start-Sleep -Seconds 2
    }
    foreach ($p in Get-LarpProcs) { if ($p.Id -eq $proc.Id) { try { Stop-Process -Id $p.Id -Force } catch {} } }
    if ($proc2) {
        if (-not $proc2.HasExited) { try { Stop-Process -Id $proc2.Id -Force } catch {} }
        $result.second.enters_sent = $enters2; $result.second.probe_last = $probe2
    }
    $script:Tiled = $false; $script:TileState = 0
    foreach ($p in @($script:bots)) { if ($p -and -not $p.HasExited) { try { Stop-Process -Id $p.Id -Force } catch {} } }
    if ($server -and -not $server.HasExited) { try { Stop-Process -Id $server.Id -Force } catch {} }
    if ($job.bot) {
        $result.bot.bots = @($script:bots | ForEach-Object { [ordered]@{ pid = $_.Id; exit = $(if ($_.HasExited) { $_.ExitCode } else { $null }) } })
        $sl = Join-Path $out 'server.log'
        if (Test-Path -LiteralPath $sl) {
            $lines = @(Get-Content -LiteralPath $sl -ErrorAction SilentlyContinue)
            $result.bot.server_joins = @($lines | Where-Object { $_ -match ' join ' }).Count
            $result.bot.server_leaves = @($lines | Where-Object { $_ -match ' leave ' }).Count
            $result.bot.server_lines = $lines.Count
        }
    }
    Start-Sleep -Seconds 3
    $result.reason = $reason; $result.seconds = [int]((Get-Date) - $start).TotalSeconds
    $result.enters_sent = $enters; $result.enters_refused_not_in_front = $enterRefused
    $result.probe_last = $probe
    $cs = Join-Path $out 'client-status.json'
    if (Test-Path -LiteralPath $cs) { try { $result.client_last = (Get-Content -LiteralPath $cs -Raw | ConvertFrom-Json) } catch { $result.client_last = 'unreadable' } }
    $probeLogs = @(Get-ChildItem -LiteralPath (Join-Path $Larp 'logs') -Filter 'revived-probe-*.log' -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $start })
    foreach ($l in $probeLogs) { Copy-Item -LiteralPath $l.FullName -Destination $out -Force }
    $result.probe_logs = @($probeLogs | ForEach-Object { $_.Name })
    $snap = Join-Path $out 'snapshots.bin'
    if (Test-Path -LiteralPath $snap) { $result.snapshot_bytes = (Get-Item -LiteralPath $snap).Length }
    Remove-Item -LiteralPath $data -Recurse -Force -ErrorAction SilentlyContinue
    ($result | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath (Join-Path $out 'result.json') -Encoding UTF8
    Say "job ${id}: $reason; world after $($result.world_after_s) s; enters $enters (refused $enterRefused)"
}

Remove-Item -LiteralPath (Join-Path $Root 'PAUSED.txt') -ErrorAction SilentlyContinue
Remove-Item -LiteralPath (Join-Path $Root 'STOP') -ErrorAction SilentlyContinue

# Self-update between jobs: runner\update\revived-runner.ps1 replaces this script (old copy in runner\old\),
# then a new window starts it and this one exits.
function Check-Update {
    $new = Join-Path $Root 'update\revived-runner.ps1'
    if (-not (Test-Path -LiteralPath $new)) { return }
    $me = Join-Path $Root 'revived-runner.ps1'
    $oldDir = Join-Path $Root 'old'; New-Item -ItemType Directory -Force $oldDir | Out-Null
    Copy-Item -LiteralPath $me -Destination (Join-Path $oldDir ('revived-runner-{0}.ps1' -f (Get-Date).ToUniversalTime().ToString('yyyyMMddHHmmss'))) -Force
    Move-Item -LiteralPath $new -Destination $me -Force
    Say "self-update: new revived-runner.ps1 in place (SHA-256 $(Hash $me)); restarting"
    Set-Status 'restarting'
    Start-Process -FilePath 'cmd.exe' -ArgumentList '/c', "`"$(Join-Path $Root 'START-RUNNER.cmd')`"" -WorkingDirectory $Root
    exit
}
if (-not (Test-Path -LiteralPath $DataBase)) {
    Copy-Item -LiteralPath (Join-Path $Larp 'data') -Destination $DataBase -Recurse -Force
    Say "saves snapshot: $(Join-Path $Larp 'data') copied to $DataBase (jobs start from copies of it)"
}
Say "$Version started; larp $LarpExe; queue $Queue"
while ($true) {
    if (Test-Path -LiteralPath (Join-Path $Root 'STOP')) { Say 'STOP file: exiting'; Set-Status 'stopped'; break }
    if (Test-Path -LiteralPath (Join-Path $Root 'PAUSED.txt')) { Set-Status 'paused'; Start-Sleep -Seconds 10; continue }
    Check-Update
    if ((Get-LarpProcs).Count -gt 0) { Set-Status 'waiting_tester_playing'; Start-Sleep -Seconds 15; continue }
    $next = Get-ChildItem -LiteralPath $Queue -Filter '*.json' -File -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -First 1
    if (-not $next) { Set-Status 'idle'; Start-Sleep -Seconds 10; continue }
    Set-Status 'starting' $next.BaseName
    try { Run-Job $next } catch { Say "job $($next.Name) failed: $($_.Exception.Message)"; $err = $_.Exception.Message
        $o = Join-Path $Results ($next.BaseName + '-error.txt'); Set-Content -LiteralPath $o -Value $err -Encoding UTF8 }
    $script:Larp = $LarpHome; $script:LarpExe = Join-Path $LarpHome 'bin\larp.exe'
    Move-Item -LiteralPath $next.FullName -Destination (Join-Path $Done $next.Name) -Force
}

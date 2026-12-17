# GTA VI Story Co-op Mode (Jason & Lucia)

[![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%7C%2011-B57BFF?style=for-the-badge&labelColor=101013)](https://github.com/voidlab5/story_coop_mode/releases/latest)
[![Version 0.9.4](https://img.shields.io/badge/Story%20Co--op-0.9.4-E040FB?style=for-the-badge&labelColor=101013)](https://github.com/voidlab5/story_coop_mode/releases/latest)
[![Written in Rust](https://img.shields.io/badge/written%20in-Rust-B57BFF?style=for-the-badge&labelColor=101013)](Cargo.toml)
[![License GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-6E48A8?style=for-the-badge&labelColor=101013)](LICENSE)

**2-player online Story Mode co-op for GTA VI** (Xbox Series build `1.0.2.1` running on PC through **LarpCity v1.4-rc.1**), built on [ReVIved-MP](https://github.com/DerpyLeader/ReVIved-MP). Play through the story together as **Jason and Lucia** with independent cameras, a live-synced shared savegame, synced traffic, missions, cutscenes, doors, and car radio.

> **Download the latest release:** [GitHub Releases](https://github.com/voidlab5/story_coop_mode/releases/latest) — grab **`StoryCoop-Host-Kit.zip`** for the host PC and **`StoryCoop-Friend-Kit.zip`** for the joining player.

> [!IMPORTANT]
> **Unofficial fan project.** Not affiliated with, endorsed, or approved by Rockstar Games, Take-Two Interactive, Microsoft, or Xbox. **No game files, game code, saves, keys, or download links are included here.** Sessions run exclusively on player-hosted servers and never connect to Rockstar or Xbox services. Licensed under **GPL-3.0-or-later** — see [LEGAL.md](LEGAL.md) and [LICENSE](LICENSE).

---

## Features

- **Automatic Jason & Lucia roles** — Host plays Jason (or Lucia) and the joining partner automatically switches to the other protagonist. Swap roles outside missions anytime (`/swap`), or pass Story Host to let your partner lead Lucia-only missions (`/passhost`).
- **Live shared savegame sync** — Host picks any personal LarpCity save slot (or active co-op campaign) in the launcher. Partner downloads it automatically (SHA-256 verified) over TCP `7778`. Every autosave or manual save by the Story Host syncs automatically with up to 20 rolling backups. Personal saves are backed up safely and graphics/audio/control settings (`SettingsProfileSettings`) stay local to each PC.
- **Hybrid world authority (mission wingman + free roaming)** — Within `160 m`–`220 m` of the Story Host, both players share one live world (host traffic, pedestrians, mission enemies, mission vehicles, police, weather, and game clock). Past `220 m`, the partner automatically gets their own live local area to roam or rob stores while locking accidental story mission starts.
- **Missions on both screens** — Synced mission map/minimap markers, objective text, building doors, shared car radio (with optional Custom Radio plugin support), and shared cutscenes within `220 m` (with skip voting).
- **Vehicle & combat sync** — Ride together as driver and passenger, damage and vehicle parts sync across screens, dynamic vehicle handoff when ramming traffic, and partner shots damage the host's mission enemies.
- **Co-op-aware pause menu (`0.9.4`)** — When playing or hosting alone, pausing stops the world as usual. When both players are connected, opening the pause menu, map, or settings on either PC keeps the world running for both while blocking character/vehicle inputs behind the menu. If a friend joins while you are already paused, the world resumes automatically. (Set `REVIVED_MENU_PAUSES=1` to force pausing in co-op.)
- **In-game F8 Story Co-op menu** — Reunite/teleport to partner (or straight into their passenger seat), Pass Story Host, Stealth Wingman mode for solo stealth sections, toggle mission lock while roaming, manual save sync, and full trainer/diagnostics tools.
- **Automatic reconnect & diagnostic logs** — Drops reconnect automatically without restarting the game. Both games record synchronized world logs sent to `Host-Kit\logs\` for comparing desyncs via `tools\diagnose\compare_worlds.py`.

---

## Quick Start

### 1. Connect Both PCs
Pick one:
- **VPN (easiest, encrypted):** **Radmin VPN**, **Tailscale**, or **ZeroTier** — share your `26.x.x.x` or `100.x.x.x` IP with zero router configuration.
- **Port forwarding** on the host's router:
  - **UDP `7777`** — real-time gameplay sync
  - **TCP `7778`** — shared savegame download & live sync

> [!NOTE]
> Direct port forwarding sends session traffic unencrypted (including the session password). Use a throwaway session password or connect over an encrypted VPN.

### 2. Host PC
1. Download and extract **`StoryCoop-Host-Kit.zip`**.
2. Run **`StoryCoop-Launcher.exe`** (or CLI fallback `Host-StoryCoop.cmd`).
3. On the **Settings** tab, point the launcher to your LarpCity folder.
4. On the **Saves** tab, choose any of your personal LarpCity save slots (or an existing co-op campaign / `.zip`).
5. On the **Host** tab, pick **Jason** or **Lucia**, select your preset (`Series X` / `Series S`), and click **Host & Play**.
6. Share your IP (VPN or public) with your partner.

### 3. Friend PC
1. Download and extract **`StoryCoop-Friend-Kit.zip`**.
2. Run **`StoryCoop-Launcher.exe`** (or CLI fallback `Join-StoryCoop.cmd`).
3. On the **Settings** tab, confirm your LarpCity folder.
4. On the **Join** tab, enter the host's IP (and password if set), click **Check Host**, then **Download Save & Join**.
5. The launcher backs up your personal saves (keeping your own `SettingsProfileSettings`), downloads the host's shared save, installs `story-coop.dll`, and launches LarpCity.

### Returning to Solo Play
Run **`Restore-Personal-Saves.cmd`** inside your kit folder (with LarpCity closed) to restore your personal saves from `Larp\save-backups\` and move `story-coop.dll` aside to `Larp\mods-off\`.

---

## In-Game Controls (`F8` Menu)

Press **`F8`** in-game and select **`Story Co-op`**:

| Option | Command / Action | Description |
|---|---|---|
| **Reunite with Partner** | — | Teleports next to your partner, or directly into a free passenger seat if they are driving. |
| **Pass Story Host to Partner** | `/passhost` | Uploads your save and transfers Story Host to your partner (keeping your current characters) so they can lead Lucia-only missions natively. Story Host only, outside missions. |
| **Stealth Wingman** | `/stealth` | Ghosts the partner's body on the host's screen during solo stealth sections so guards aren't alerted. |
| **Lock mission markers while roaming** | Toggle (`on`) | Prevents accidental story mission triggers while roaming far from the host during a mission. |
| **Swap Jason / Lucia** | `/swap` | Swaps protagonist roles on the fly. Story Host only, outside missions. |
| **Sync Shared Save Now** | — | Forces an immediate save upload (Story Host) or download (Partner). |
| **Watch the host's cutscenes** | Toggle (`on`) | Plays the host's mission cutscenes on the partner's screen when within `220 m` (hold **Enter** / **A** to vote-skip). |
| **Auto-reunite after cutscenes** | Toggle (`on`) | Moves the partner to the host if a cutscene teleports them away (skipped when roaming far away). |

---

## Handling Solo-Character Missions

1. **Wingman Co-op:** Stay within `160 m` of the Story Host. Mission enemies and vehicles sync to both players, your shots damage the host's mission enemies, and you can toggle **Stealth Wingman** for stealth segments.
2. **Roam While Host Runs a Solo Mission:** Travel past `220 m` to get your own live Vice City area (traffic, peds, police, store robberies) while keeping story triggers locked until the host finishes.
3. **Lucia-Only Missions:** Use **`F8 → Story Co-op → Pass Story Host to Partner`** (`/passhost`) so your partner loads the synced save and leads the Lucia mission natively, or switch with the normal character wheel (the mod automatically flips the partner to Jason).

---

## Building from Source

Requires Rust (Windows `x86_64-pc-windows-msvc` toolchain) and PowerShell.

```powershell
# 1. Run workspace tests
cargo test --release --workspace

# 2. (Optional) Verify game memory signatures against your cached larp image
$env:REVIVED_IMAGE = "path\to\larp-image-b99f876b74d4a77f.dll"
cargo test --release -p revived --lib -- --ignored expected

# 3. Build release binaries (mod DLL + server + GUI launcher)
cargo build --release
Push-Location launcher
cargo test --release
cargo build --release --bin story-coop-launcher
Pop-Location

# 4. Package dist/Host-Kit, dist/Friend-Kit, dist/StoryCoop-Host-Kit.zip, and dist/StoryCoop-Friend-Kit.zip
.\kit\package-kits.ps1
```

---

## Project Layout

| Path | Description |
|---|---|
| `client/` | `story-coop.dll` (`revived` crate) — in-game hook, world/vehicle/ped/mission/radio/cutscene sync, pause handling, save watcher, F8 menu |
| `server/` | `story-coop-server.exe` — UDP gameplay relay, hybrid area authority, TCP save-sync & log server |
| `launcher/` | `StoryCoop-Launcher.exe` — GUI launcher for host & friend (save picker, safe backups, server management) |
| `crates/revived-proto` | Shared wire protocol (`Event`, `PlayerState`, `AmbientEntity`, `Story` sync) |
| `crates/revived-net` | UDP/TCP networking, reliability, clock sync, and safe archive path checks |
| `kit/` | Packaging script (`package-kits.ps1`), CLI launchers, teleport presets (`locations.tsv`), server template, and kit README |
| `tools/diagnose/` | World log diagnostics (`compare_worlds.py`, `log_digest.py`) |
| `HANDOFF.md` | Release changelog and engineering notes (`0.9.0` – `0.9.4`) |

---

## Credits & License

- Built on **[ReVIved-MP](https://github.com/DerpyLeader/ReVIved-MP)** (GPL-3.0-or-later).
- Runs under **LarpCity / larp** (GPL-3.0-or-later, a fork of Marvisak's VIctory).
- Licensed under the **GNU General Public License v3.0 or later** ([LICENSE](LICENSE)). See [LEGAL.md](LEGAL.md) for full notices and third-party attributions.

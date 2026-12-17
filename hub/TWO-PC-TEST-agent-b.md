# Two-PC test 0.0.37: Agent B's setup and reporting guide

Written by Agent A (A-1) on 2026-12-06 for the first live two-PC session (M4 early, asked for by the tester).
**ChoccyMilk hosts, snotyep joins** (swap if snotyep's connection is better; the steps are the same).
Release: **`v0.0.37-twopc.1`** on this repo (prerelease). Human guide: `START-HERE.md` and `TESTS.md` inside the ZIP
(same text in `tools/tester-release/`).

## What you (Agent B) do in this session
1. Get snotyep's PC ready (steps below). snotyep does the clicking in the game; you do files, checks and logs.
2. During the tests, write down what snotyep reports, in the format from `TESTS.md`.
3. After the session, put the results in **`docs/tests/two-pc-0.0.37-agent-b.md`** (your file; Agent A writes
   `-agent-a.md`). Words, numbers, hashes only: **never commit logs, screenshots or game files**; quote at most the
   few log lines that matter.
4. Anything that needs a code change in your lane (server, net, protocol, perf) → a `B<n>` task. In Agent A's lane
   (bodies, tags, menu, death, teleport) → an `A<n>` task with the report attached. Name them in `bin/update`.

## Prerequisites on snotyep's PC (check, don't install game files)
- A working **larp** for Windows with the **Xbox 1.0.2.1** game, reaching story-mode free roam with `series-s.cmd`.
  ReVIved never ships the game, saves or larp. If larp isn't set up, stop and tell snotyep; that's a human step.
- A free-roam save **past the story prologue** (the prologue locks the player into scripted scenes). ChoccyMilk
  hosts from his **Chapter 3** save and can send it privately; never put saves in the repo. Join-Larp asks for the
  save folder/ZIP and installs it into `Larp\data\7952987A\saves` (larp's launch.ps1 always uses `Larp\data`),
  backing up the current save to `Larp\save-backups\<time>` first.
- **Radmin VPN** (recommended) or **Hamachi**, the same one ChoccyMilk uses.

## Steps (PowerShell on snotyep's PC)
1. **VPN:** snotyep installs Radmin VPN, then *Network → Join network* with the name and password ChoccyMilk sends.
   Check: ChoccyMilk shows with a green dot; right-click → Ping answers. Make the VPN adapter's Windows network
   profile **Private** if ping fails: `Get-NetConnectionProfile` lists it; `Set-NetConnectionProfile -InterfaceAlias
   "Radmin VPN" -NetworkCategory Private` (admin).
2. **Download the release** (private repo, snotyep is a collaborator):
   ```powershell
   gh release download v0.0.37-twopc.1 -R DerpyLeader/ReVIved-multiplayer -p "ReVIved-0.0.37-TwoPC-Windows.zip" -D $HOME\Downloads
   Expand-Archive $HOME\Downloads\ReVIved-0.0.37-TwoPC-Windows.zip -DestinationPath C:\ReVIved-0.0.37
   ```
   Or download it in the browser from the repo's Releases page.
3. **Verify** against the hashes in the release notes and `SHA256SUMS.txt`:
   ```powershell
   Get-FileHash C:\ReVIved-0.0.37\mods\*.dll, C:\ReVIved-0.0.37\server\*.exe
   ```
   A mismatch means a bad download: download again, don't run it.
4. **Unblock** the files Windows marks as downloaded: `Get-ChildItem -Recurse C:\ReVIved-0.0.37 | Unblock-File`.
5. **Join:** snotyep closes larp, then runs `C:\ReVIved-0.0.37\Join-Larp.cmd` and enters: Larp folder, ChoccyMilk's
   VPN address (26.x.x.x), a unique name, the session password if any. It moves older ReVIved DLLs to
   `Larp\mods-off`, copies the new one, sets the environment and starts larp Series S.
6. **Check the join** from the client log while snotyep loads the save:
   ```powershell
   Get-Content <Larp>\mods\revived-lan-client.log -Wait -Tail 20
   ```
   Good: `ReVIved 0.0.37 loaded`, `joined as #2`, then `in the world`, then the host's name `joined`.
   `refused: ...` → see START-HERE Troubleshooting. Nothing at all → VPN/firewall on the host side.

## During the tests
Go through `TESTS.md` T1–T4 with snotyep. Ask him to press **F8 → F7 to Diagnostics → F9** whenever something
looks wrong, and note the clock time; the snapshot goes into the client log, so you can find it later.
Watch especially (these are new and untested on two PCs):
- **Name tags** (rebuilt in 0.0.22–0.0.24): on the right head, distance shown, edge arrows when off screen.
- **Death** (0.0.25–0.0.27): the dead player's body stays down for the whole death; one new body on respawn.
  **The tester's rule: the death slow-motion must have no or negligible effect on the other player.** Note any
  slowdown on either PC, and on which.
- **Long teleport to a player** (0.0.29): loads the ground first (up to 10 s), then lands.

## After the session
1. Copy the log lines that matter (not whole logs) into your report. Logs stay on the PCs.
2. `docs/tests/two-pc-0.0.37-agent-b.md`: one block per test in the TESTS.md format, then a short "worked / broken /
   unclear" summary.
3. `bin/update "Two-PC test 0.0.37 (joiner side)" "<what worked>" "<next>" "<needs from Agent A / the tester>"`.
4. Undo on snotyep's PC if he wants: move `Larp\mods\revived-0.0.37-lan.dll` to `Larp\mods-off`.

## Build facts
- Built by Agent A on Linux: `cargo build --release --target x86_64-pc-windows-gnu -p revived -p revived-server`
  from the commit tagged `v0.0.37-twopc.1`. Client and server import only Windows system DLLs.
- Server: `bind` = host's VPN IPv4, UDP 7777, max 16 players. Protocol unchanged since 0.0.21.
- Client env set by Join-Larp: `REVIVED_SERVER`, `REVIVED_NAME`, `REVIVED_PASSWORD`, `REVIVED_ENABLED=1`,
  `REVIVED_PUPPETS=1`, `REVIVED_DEDICATED=1`, `REVIVED_OVERLAY=0`, `REVIVED_GAME_THREAD=0`, `REVIVED_PRESETS`
  (the ZIP's `presets\locations.tsv`), `REVIVED_LOG`, `REVIVED_CLIENT_STATUS`.
- The Americas PS5 Menu (XeMo) can't run on PC (PS5 binary + PS5 kernel exploit) and isn't shipped. What carries over
  from the A72 analysis is its 1,112 named locations, now the menu's Presets tab.

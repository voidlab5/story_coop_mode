# A65: larp deep dive (Agent A, 2026-12-06)

What larp already gives ReVIved, and the answers to the five open items of blueprint §3. These come from larp's
source (github.com/gamingwithhomie/larp at `459db13`, checked against the tester's installed `c048b3a`: the 16
commits between them only add the `LARP_TITLE_WATCHDOG` switch) and from the tester's larp install. The probe
(`tools/probe/`) confirms the timing items on the PC. Words, addresses, hashes and numbers only.

## The tester's larp install
| | |
|---|---|
| Folder | `C:\Users\<user>\Downloads\revived\Larp` |
| Build | larp **v1.1.6** [Windows NVIDIA / Stable], main `c048b3a` (`BUILD.txt`) |
| `bin\larp.exe` SHA-256 | `AC64BEA2F372CD341448E34CF246C9B3773B736FE71B84EDC25BDBB9A5673D12` |
| Game | `<dump folder>\GTA6.Xbox.v1.0.2.1` (`game-dir.txt`) |
| Title | identified as "Xbox Series master", BLAKE3 `b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93` (= build 1.0.2.1 in larp's tables) |
| Start | **`series-s.cmd`: the tester's choice ("series s runs better", 2026-12-06).** The runner's larp profile (A69) uses it too. `options.ini`: frame_rate 60, stream_budget default |
| Last run (06:45 UTC) | mapped at `0x7ffa56f80000`, not the preferred `0x140000000`: **always base + RVA**. No `mods\` folder yet (A65 made it) |

`bin\launch.ps1` (what both `.cmd` files run):
- **removes every `LARP_*` variable** inherited from the shell, then sets its own: cache, data, frame rate,
  DLSS/FSR paths, `LARP_DS_TRIGGERS=1`, `LARP_PROMPTS=auto`, `LARP_TRAINER=1`;
- **leaves `REVIVED_*` variables alone**, so the runner can pass ReVIved settings through `series-s.cmd`;
- starts `bin\larp.exe run "<game>" --execute [--console series-s] -- -skipToIIS`;
- logs to `logs\play.log`.

The startup advisor warns that NVIDIA's shader heap is at its 512 MiB default. larp suggests running
`larp.exe nv-profile --mb 2048` once, from an Administrator PowerShell, against 0x887A0005 device-lost crashes.

## Blueprint §3, answered
1. **When mods load: before the title is even read.** `main.rs` (`Command::Run`, `--execute`) calls
   `mods::load_all` before `run::run` reads, prepares and maps the title. Mods load with `LoadLibraryW`,
   from three places in this order: `<Larp>\mods`, `<Larp>\bin\mods`, then `%LOCALAPPDATA%\larp\mods`.
   Files are sorted by name within each folder, and a file name already loaded is skipped. **`DllMain`
   cannot see the title**: ReVIved's client core must wait for it.
2. **Finding the title image.** It is not `game_scarlett_master.exe`.
   - larp writes a prepared copy to `cache\images\larp-image-<first 16 hex of BLAKE3>.dll` and maps it
     with `LoadLibraryExW` (`larp-loader/src/windows.rs` `load`). That copy has the `DLL` flag set, its
     entry point cleared, and no imports or TLS callbacks.
   - **Find it** by enumerating modules for the `larp-image-` prefix, or with an `LdrRegisterDllNotification`
     callback.
   - It's relocated, so every address is base + RVA.
3. **Network: larp already keeps the title offline.**
   - `larp-hle/src/modules/net.rs` vets every Winsock and WinHTTP export the title imports or looks up:
     connects and datagram sends go to loopback (127/8, ::1) only, lookups to `localhost` and IP literals
     only, `WinHttpConnect` only to loopback, and binds to all interfaces are narrowed to loopback.
   - **This covers the title's imports only.** `revived.dll` imports Windows' real `ws2_32.dll`, so our
     sockets are unaffected. ReVIved needs no blocking of its own (unlike xVIce's `net.rs` plan).
4. **Addresses: same build, and larp uses many of ours.** larp reads `LOCAL_PLAYER` `0x0ab56e38`, the
   pause and UI flags, engine time, the ped component tables, the ped and entity pools, and the
   pause-map functions, at the RVAs in game-facts.md. That's an independent source agreeing with xVIce.
   The probe still checks prologue bytes live.
5. **Overlay: a plain DXGI swap chain.**
   - larp presents with `IDXGISwapChain3::Present(0, flags)` (`larp-gpu/src/host.rs` ~13358). The swap
     chain is made by `CreateSwapChainForHwnd` on larp's D3D12 graphics queue.
   - Its F9/F10 panels (`larp-gpu/src/overlay.rs`) are opaque blocks copied into the back buffer just
     before Present, so **a Present hook (B) draws on top of them**.
   - Frame generation presents on its own path (DLSS FG through Streamline, FSR FG), so with FG on the
     hook sees more presents. FG is off at start (`play.log`); M1 tests keep it off.

## When ReVIved may hook: the title's main thread
`run.rs` installs all of larp's own title hooks first: subrender, settings, first person, pause-map
mouse, heap events, mouse camera, vehicle. Then `spawn_main` starts the title on a new `std::thread`
named `title-main`, with stack reserve = the title header's `SizeOfStackReserve` (at least 1 MiB).
That thread binds title DLLs, runs TLS callbacks, and then calls the entry point.

So the first `DLL_THREAD_ATTACH` that our DLL gets **on that thread** comes after every larp hook and
before any title code runs. That's the safe moment to hook. The probe logs every thread start with its
stack reserve, to confirm the title-main thread can be told apart by its reserve.
**Proposal for B92:** install hooks there.

## Hook sites larp already uses (never hook these)
| Site (VA at preferred base) | larp hooks it | When |
|---|---|---|
| `look_pull` entry `0x140e4e3d0` | `mousehook.rs` entry hook | only `LARP_MOUSE_CAMERA` = `direct`, `1` or `native`, with mouse & keyboard (launcher: unset) |
| Pause-map update entry `0x142322ea0` | `mapmouse.rs` | **default with mouse & keyboard** (`play.log`: "map mouse hooks installed") |
| Pause-map bind / unbind / dtor entries `0x142323df0` / `0x142322a20` / `0x142322dc0` | `mapmouse.rs` | same |
| Pause-map get-camera call `0x142322ec3` → `0x142324020` | `mapmouse.rs` call redirect | same |
| Pause-map hover call `0x142323009` → `0x142324d50`, center-cursor call `0x142323392` | `mapmouse.rs` | same |
| Follow-cam auto-centre call `0x1407c5ee1` → `0x140b69900` | `vehicle.rs` | only `vehicle_auto_center = 0` |
| Many render-side sites (subrender, heap events, settings, first person, key caps) | `apps/larp/src/hooks.rs`, `larp-game/src/{hooks,subrender}.rs` | always |

**Consequences:**
- **Map blips (A67)** can't hook the map update. Read the map manager (`0x074fc260`) and call
  `screen-normalized→world` (`0x1422da8c0`) or its inverse from our own frame tick.
- **A66's per-frame function** stays open: `look_pull` is free unless direct mouse camera is on.
- Every ReVIved hook keeps the xVIce/larp rule: compare the bytes first, and refuse if they aren't the
  original ones.

## Reusable code (all GPL-3.0, like ReVIved)
- **`callhook` (entry hooks, call-site redirects, `after_stub`).** It's identical in larp
  (`larp-loader/src/callhook.rs`) and xVIce. Both are from Darner (TrustNo1), so it's the natural port
  for B92.
- **Player position and memory reads.** xVIce `victory-loader/src/teleport.rs`:
  - the `PLAYER_PED` pattern and the `Packed` position decode (x, y, z + i16 sectors × 32 m);
  - reads and writes through `ReadProcessMemory` / `WriteProcessMemory` (no faults).
- **Ped, vehicle and seat reads, camera directors.** larp `larp-hle/src/vehicle.rs`, `mousehook.rs` and
  `mapmouse.rs`, ported from Darner. New facts from these are in game-facts.md.

## The runner
`runner\status.json` was last written 2026-11-30 18:33 UTC (`A46 runner 1.14`, job `w-a57-02-29b-lightlocal-on`),
so the runner is stopped, as the handoff said. It only starts `victory*.exe` / `xVIce*.exe` inside `trustno1-nvidia`,
sets F1 values in `%LOCALAPPDATA%\victory`, and knows the boat/house saves by `VICTORY_DATA_DIR`. A69 has to teach
it a larp job: `Larp\series-s.cmd` (or `bin\larp.exe run ...` with the same switches), `REVIVED_*` env, larp's
`data\7952987A\saves`, and `logs\play.log` + `logs\revived-*.log` as the logs to read.

## The probe (tools/probe, `revived-probe-0.0.1.dll`)
- **Read-only, no hooks.** Every read is a `ReadProcessMemory` on our own process.
- **Installed in `Larp\mods\`** (SHA-256 `8d3a56fd025bee28234219d5197716f2f093444cf7423b9b9011b75655bee85d`,
  verified on the PC).
- **It logs to `Larp\logs\revived-probe-<unix>.log`.** No raw log goes in git; the next Agent A run reads it
  through the desktop link and writes the numbers here.
- **What it answers:**
  - when it loads, relative to the title's mapping;
  - which thread is title-main, by its stack reserve;
  - the six hook sites above, as bytes: at map time, as title-main starts, and 60 s later;
  - the player-ped global from the pattern, against `LOCAL_PLAYER`;
  - for 15 minutes after mapping: player position, pause flags, engine time, and the dominant camera
    director's render state.
- **To remove it:** delete the DLL from `Larp\mods\`.

## Probe run 1 (2026-12-06 06:56 UTC, Series S, larp v1.1.6, revived-probe 0.0.1)
The game started normally with the probe in `mods\` (larp: "mod loaded mod_name=revived-probe-0.0.1").
- **Mod load → title mapped: 360 ms.** At `DllMain` the image wasn't mapped (confirms item 1). It was
  `larp-image-b99f876b74d4a77f.dll` at `0x7ffa56f80000` (same base as the run before), size `0xb06d000`.
  `dxgi.dll`, `d3d12.dll` and `ws2_32.dll` were already loaded when the mod loaded.
- **The player global is confirmed.** The position-function pattern has exactly 1 match, at RVA `0x4f93c60`.
  Its global is RVA `0xab56e38`, the same as larp's `LOCAL_PLAYER`.
- **The title-main thread, corrected.**
  - The header's stack reserve is 1 MiB, the same as any Windows default thread, so **reserve alone
    doesn't pick it out** (driver and D3D12 threads matched too).
  - What does: **a thread whose start address is larp.exe's Rust thread entry (`larp.exe+0x981640`
    here) with a 1 MiB reserve.** larp's other Rust threads have Rust's 2 MiB default.
  - Exactly one such thread started, 4.07 s after mod load, about 3.7 s after mapping: title-main.
  - **Rule for B92:** start address inside larp.exe, and reserve = `max(header reserve, 1 MiB)` ≠ 2 MiB.
    Compare the start address with the module range, not a fixed offset, because larp's offset changes
    every build.
- **Hook sites: all six original** at map time, before title-main and 60 s later. That's because
  **this run had mouse & keyboard off** (`controls.ini` `enabled = 0`, set from F10 → Controls), and
  larp's map-mouse hooks only go in with M&K on. The run before (M&K on) logged "map mouse hooks
  installed". So whether those sites are free depends on the player's settings; ReVIved must never
  rely on them.
- **The title runs:** engine time starts counting 20 s after mod load. The player ped was still 0 at
  85 s (title screen / shaders compiling). The in-world reads come from a later probe log.

## A69: the bot step on the PC (runner job a69-01-bot-boat, 2026-12-06 14:11 UTC)
- **Setup:** runner 0.3.0 (it swapped itself in from `runner\update\`). revived-server and revived-bot 0.0.1 come
  from `runner\bin\revived-0.0.1\` (SHA-256 checked), on 127.0.0.1:7777, beside larp on the boat save with
  probe 0.0.3.
- **Server:** started before larp. The bot joined 46.6 s later, as larp reached the world, and stayed in:
  1 player, 0 bad datagrams, 0 unrelayed events.
- **Bot:** circled the boat-save spawn (radius ~10 m around -2350, -5528, 7) for 60 s: 1,200 snapshots
  (20 Hz), round trip 2.1–2.5 ms, at most 1 packet unacked.
- **What's missing:** the game itself doesn't join yet, because the client DLL (B92) isn't in. That's M1's first
  real run.

## B92: the client DLL on the PC (runner job b92-01, 2026-12-06 14:33 UTC, ReVIved 0.0.2)
The first M1 loop: larp (Series S, boat save, probe 0.0.3) + revived-0.0.2.dll + revived-server 0.0.1 + one bot circling
the spawn, all on loopback.
- **Load:** the DLL loaded at once. It saw the title image 0.3 s later (same base hash as before) and joined the server as #2 at
  0.32 s with the bot already in. Snapshots came at 20/s for the whole run, rtt 2.0–2.1 ms. The server logged 2 joins,
  0 leaves, 0 bad datagrams.
- **In the world (45 s after load):** our state went out at 20 Hz (873 states). The bot showed as an interpolated
  ghost, with distance and screen position from the game camera: e.g. 9.3 m at screen (0.80, 0.54), 13.9 m at (0.31, 0.51),
  and "behind" while it circled behind the camera. Positions match the bot's 10 m circle round (-2350, -5528, 7).
  Nothing is drawn yet (A67).
- **Budget:** avg 3–5 µs a tick outside the world, 40–135 µs in it (about 30 reads through ReadProcessMemory). Max
  spikes of 0.3–3.5 ms are scheduling on our own thread. The 0.3 ms average held in every window. B94 measures it
  properly once the tick is on the game thread.
- **Fixed in 0.0.3:** the 0.0.2 build still read the status variable under the probe's name, so it wrote its JSON into the
  probe's status file. On its first frame in the world it also sent the unplaced ped's (0, 0, 1). b92-02 checks 0.0.3.
- **b92-02 (14:41 UTC, ReVIved 0.0.3):** both fixes confirmed. `client-status.json` landed in the results folder, and
  result.json `client_last` has phase joined, player 2, 867 states sent, 2,749 snapshots, rtt 2.08 ms, and `me` at the spawn. No
  origin state was sent. The ghost again tracked the bot's circle (9.3 m at screen (0.79, 0.54), 14.0 m at (0.30, 0.51)).
  The runner window was closed between the two jobs; it was restarted from Explorer.

## A67: ghost overlay v0 on the PC (runner job a67-01, 2026-12-06 14:52 UTC, ReVIved 0.0.4)
- **The window:** it came up 4.3 s after load over larp's window (owned, click-through) and didn't disturb the runner. Focus,
  Enter taps, mouse moves and screenshots all worked as before.
- **What showed:** the HUD line ("ReVIved 0.0.4 | joined as #2 | 1 other | 2 ms") in the picture's top-left. The bot's tag
  ("bot1", "14 m", yellow marker) floated over the water where the client log put it. When the bot was 3 m away behind the
  camera to the right, an edge marker "bot1 3 m" sat bottom-right.
- **Shots with no overlay at all** (in-world 30, 40, 60 s): most likely larp wasn't in front at that moment (the tester was
  using the PC). The overlay hides then on purpose, and the runner falls back to PrintWindow of larp's own window, which
  leaves other windows out. Not a draw bug, but not proven either. A later job can log the foreground window with each shot.
- **Not done yet:** tags have no body under them (puppets, A68). There are no pause-map blips, player list, chat box or connect box (rest of A67).

## B92: game-thread hook on `look_pull` (runner job b92-03, 2026-12-06 15:44 UTC, ReVIved 0.0.10)
`REVIVED_GAME_THREAD=1`: the callhook entry-hook port (`client/src/core/hook.rs`) hooked `look_pull` (RVA 0xe4e3d0, prologue
`41 57 41 56 56 57 55 53` checked) 0.28 s after load, before title code ran. The routine only counts calls and notes the thread.
- The game ran normally through the job (no crash, world reached as usual).
- **0 calls on loading screens; 32–34 calls a second in the world** (larp ~30 fps on Series S): about once per frame.
- **Not one thread:** after the first caller, 80–90% of calls came from other threads, so `look_pull` runs on the
  title's job/worker threads, not a single main thread. Code placed here runs inside the frame update. That's the
  timing puppet writes need (A68), but where it sits relative to the ped/physics update is unknown.
- **Next:** run the puppet writes (or just the copies) from this callback instead of our own thread, and measure
  put-backs again; or look for a site that runs after the ped update. The callback must stay tiny and thread-safe
  (several worker threads can enter it).

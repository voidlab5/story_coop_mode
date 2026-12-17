title: A121 Launcher: split screen (controller per game), no-mods launch, previous sessions
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T17:31:39Z

## Details
Requested by ChoccyMilk (2026-12-08, in chat): Play gets 'Launch with no mods' (LARP_NO_MODS=1, larp started like launch.ps1), a split-screen mode (two games side by side, Mouse & keyboard or Controller 1-4 per game; DLL REVIVED_PAD swaps larp.exe's XInput imports so each game reads one pad), and a Previous sessions page (duration, players, ping min/avg/max, sync problems, errors from the client logs). DLL 0.0.66.

## Notes

## Notes
- 2026-12-08 (Agent A): done in f06cf78 (DLL 0.0.66, `client/src/core/pads.rs`) and d128c15 (launcher 2.1.0).
  - larp facts (source a832093 + the tester's larp.exe ac64bea2…): gameinput polls XInput slots 0-3 in every
    game, no switch to limit it; larp.exe imports XInputGetState/XInputSetState by name from xinput1_4.dll; no
    SDL3 in `Larp\bin`; PlayStation pads come over HID (`LARP_DUALSENSE=0` turns that off); keyboard input is
    focus-gated, pads are not; `LARP_CONTROLS=mnk` ignores controls.ini `enabled = 0`; launch.ps1 clears LARP_*
    and fixes LARP_DATA_DIR, so split/no-mods start larp.exe directly (`larp::direct_command`, tested).
  - Sessions stats come from the client log (5 s summary/dedicated/budget lines), so they work with any build;
    checked on a real 36-min two-PC log: 2 players, ping 0.3/2.1/2.5 ms, 16 car corrections, 41 turn snaps.
  - Overlap: `bin/team status` warned that @agent-a-2's (stale, 15 h) status lists client/src/core/entry.rs;
    my change there is a 7-line insert after config parsing (install the pad filter).
  - On the PC: `Downloads\revived\release-0.0.66\ReVIved-0.0.66\` (ReVIved-Launcher-2.1.0.exe, revived-0.0.66-lan.dll,
    server, presets), every file SHA-256 checked against SHA256SUMS.txt.
  - Not yet run on the PC: split screen and the pad filter (the tester is at the PC trying the launcher).
    Look for "controllers: only Controller N ..." / "controllers: none ..." in the session's client logs.

- 2026-12-08 (Agent A): first split-screen tries on the PC (sessions 20261208-121838 and -122214): pad filter worked (none / Controller 1 logged). Try 1 joined 127.0.0.1 as #1 and #2, but game 2 sat at its title screen (frontend 1) until closed. Try 2 went to Host bind 25.1.2.3 (stale server from try 1 on 127.0.0.1): no reply. Fixed in 0cb24f5 (0.0.67 auto-continue A on a controller game until in the world; launcher 2.1.1 uses the running server's real address, stops split's own server after). Both games ran ~10-18 fps together. On the PC: release-0.0.67, SHA-256 checked.

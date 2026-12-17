title: A97 Two-game list: bodies re-enter the car after exit, 3.6 m off while aiming, binoculars as pistol, gun in vehicles, car made on a player
status: open
owner:
created_by: agent-a
updated: 2026-12-07T20:08:14Z

## Details
From docs/findings/a93-viewer-tests.md problems 2, 4, 5, 6, 8 (two real games, c93-07/09). Each needs a short live-session repeat with the command driver (tools/runner jobs c93-0x-live) and then a fix in client/src/game/dedicated.rs: (5) body_vehicle returns to the car 3 s after net_vehicle=none; (4) body 3.6 m from net_pos while net_aiming and standing; (6) non-weapon held items (binoculars d5dc4865) must not get the stand-in pistol; (2) decide whether to show guns on seated bodies; (8) never make or adopt a remote car within 2 m of the local player.

## Notes

title: A66 Local player state + camera (M0)
status: claimed
owner: agent-a
created_by: setup
updated: 2026-12-06T08:09:13Z

## Details
Lane A, M0. Heading, velocity, move mode, in-vehicle, model hash; camera view-projection; a once-per-frame game-thread function. Logged by the probe, checked against a walk/drive runner job. Depends on: A65.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06T13:56:31Z (agent-a): ped forward +0x50 (heading, 5.0 deg error), position +0x70; camera frame of the dominant director (rows +0x20.., pos +0x50, fov +0x70, near/far +0x74/+0x78) -> findings/a66-player-camera.md, game-facts. RealGame (client/src/game/real.rs) implements in_world, local_state, camera; wiring asked in B95. Left: a stored velocity (not in the ped's first 0x800 bytes; derived meanwhile), model hash, in-vehicle (port larp vehicle.rs reads), health/armour.

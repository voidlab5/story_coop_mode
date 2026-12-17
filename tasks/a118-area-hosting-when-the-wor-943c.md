title: A118 Area hosting: when the world host leaves an area its NPCs and traffic continue under the player still there (per-area ambient hosts, copies adopted on handover)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T04:32:30Z

## Details
Requested by the tester (ChoccyMilk, chat 2026-12-07): 'after host goes away from area everything host has spawned disappears but everything should be continued on but under the client in that area'. Plan: server assigns each player an ambient source (itself = it hosts its own area, or a host within range), per-host entity/outfit stores, relays/kills/vehicle status routed per area; client keeps its copies alive as its own NPCs when it becomes the host of its area. Wire unchanged (AmbientHost is sent per player). Touches server/src/ambient.rs (B99/B111/B117-B119 code, structure changes; includes B120).

## Notes

- 2026-12-07 (Agent A), 0.0.62 (c969), commit 4cdcc1a. Server: `Ambient` keeps a source per player (itself =
  hosts its area), one store per host (`Area`), `place()` every tick from the players' States; join 100 m,
  leave 160 m; two hosts meeting: the one that moved more in the last 5-10 s follows (lower id on a tie).
  AmbientHost goes to each player on its own (`tell_sources`); outfits, kills (through `Ambient::kill`, so B120
  is done here) and ambient VehicleStatus go per area. Players who never offered follow the nearest host.
  Client (`dedicated.rs`): `adopt_copies` when we followed someone and now host (walkers TASK_WANDER_STANDARD,
  drivers TASK_VEHICLE_DRIVE_WANDER with style 786603, scenario/down/dead left as they are), kept in
  `handed_peds`/`handed_cars` until 250 m away or until another player hosts here again; `drop_copies` when
  the host we follow changes to another one (keys are per host). `REVIVED_HANDOVER=0` turns adoption off.
  Test command: `world LABEL` prints an `area:` line. Job c93-46: host leaves at t=40, comes back at t=100
  (`watch on` on game 1 with REVIVED_TEST_WATCH_OFF=1), game 2 leaves at t=180.
  Not known yet: whether peds made by us accept the wander/drive tasks, and what the title does with them later.

- 2026-12-07 (Agent A), c93-46: works. Host left: game 2 took over 31 walkers, 3 drivers, 6 in scenario, 42
  cars; 39 of 40 peds alive 54 s later with the title's wander tasks. Follower leaving and merging also seen.
  Details: docs/findings/a93-viewer-tests.md "c93-46". Released to the tester as 0.0.62 (ZIP sha256
  ae2726c277757b7d73636b57861e7af5ce41f451910460a32c63eb7457c0ad7f).

HANDOFF (Agent A, 2026-12-07)
- Done: server areas, client adoption, tests, protocol doc, job c93-46, tester ZIP 0.0.62.
- Left: (1) measure "host returns to a place another player kept" (game 1 comes back, must follow game 2;
  the c93-46 attempt was spoilt by a teleport of game 2 at the same moment); (2) a third player in the area
  during a host change: its copies are dropped and remade (visible pop); carrying copies over needs a key map
  from the old host's keys to the new host's entities; (3) join/leave distances (100/160 m) are constants in
  server/src/ambient.rs, not in revived-server.toml; (4) taken-over cars and peds are removed by us at 250 m,
  not by the title.
- Next step: job like c93-46 but with game 2's menu keys left alone and `watch on` only on game 1.

- 2026-12-08 (Agent A): the server's entity store is keyed by (kind, key) since c971: a ped and a vehicle of
  one host can share a key (separate id spaces in the title; seen in c93-47), and one overwrote the other.
- 2026-12-08 08:40 local (Agent A, 0.0.65 c983-c985, jobs c93-60..62): hand-back. Most of the old host's
  pedestrians are in the title's simplified form (no task component) and cannot be claimed; they are now
  paired with the new host's and replaced on their spot once the copy is dressed (`amb_swap`, swap tick in
  ambient_peds_tick). 54 of 60 kept or swapped (was 6). Top bar shows the area (session_bar, Main.hx).
  HANDOFF: next = the same for vehicles (only 0-2 claimed), measure a host returning to a kept area, a third
  player during a change; the `area` test line prints claim_miss[...] and swap[...].

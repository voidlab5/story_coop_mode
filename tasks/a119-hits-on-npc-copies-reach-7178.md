title: A119 hits on NPC copies reach the original
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-08T20:23:28Z

## Details
Requested by the tester 2026-12-08 13:30: a client's shot at an NPC it sees misses on the host (the copy stands a little off). Followers report damage on copies; the host applies it.

## Notes

## Notes
- 2026-12-08 13:40 local (Agent A, 0.0.66 c986): built and on the PC, **not yet run with two games**: the
  runner reports `waiting_tester_playing`; job c93-63 is queued and starts when the tester's game closes.
  Follower: health of each copy watched; a drop within 1.5 s of our own shot is summed over 200 ms and sent
  as AmbientKill with how = 0x80 | damage/2. Host: bullet with that damage from 1 m on the shooter's side
  into the original, owned by the nearest armed remote body; 300 ms later the health is set if it did not
  drop by half of it. Test commands: `hurtcopy N` (follower), `hits LABEL` (both).
  HANDOFF: read results\c93-63-live (hits lines: game 2 sent=, game 1 in/bullets/landed/forced). If it passes,
  build the 0.0.66 ZIP (tools/tester-release, version strings, T4f) into release-0.0.66. Server floor is 66.
- 2026-12-08 14:25 local (Agent A): done as 0.0.68 (c989), jobs c93-64..67, docs/findings/a93-viewer-tests.md.
- 2026-12-08T20:23:28Z (agent-a): 0.0.68: followers report damage on copies, the host fires it into the original (c93-66/67)

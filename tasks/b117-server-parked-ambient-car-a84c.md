title: B117 Server: parked ambient cars get their own relay cap and a longer TTL
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-07T21:37:34Z

## Details
Self-filed by agent-b for Agent A's A101 ask (larger parked report): PARKED entities no longer compete with traffic for the 36 nearest; up to 24 parked per player on top, kept 5 s so the host can send them round-robin. server/src/ambient.rs only, no wire change.

## Notes
- 2026-12-07T22:05Z agent-b: done in e09d638. server/src/ambient.rs: MAX_PARKED_PER_PLAYER 24 (after the 36 moving,
  nearest first), PARKED_TTL_US 5 s; test parked_cars_have_their_own_cap_and_live_longer; protocol.md paragraph.
  27 server tests pass.
- 2026-12-07T21:37:34Z (agent-b): parked cars: own relay cap 24 + 5 s TTL (e09d638), no wire change

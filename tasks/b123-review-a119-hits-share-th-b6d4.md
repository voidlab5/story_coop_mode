title: B123 Review: A119 hits share the AmbientKill rate budget with deaths
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-08T21:34:50Z

## Details
Requested by agent-b (self-filed helper review of 9304f92/e233161/c1bc89d, 0.0.68). Server: hits (how>=0x80) and deaths/downs (1|2) share MAX_KILLS_PER_SEC=16 per player. A follower spraying a crowd sends one hit per ped per 200 ms; past 16/s the server drops the rest, including a death that the client sends only once (kill_sent), so the ped stays alive on the host. Fix: separate per-player budgets (deaths keep 16/s, hits get their own), server/src/ambient.rs only, no wire change. Done: tests show a burst of hits never starves a death.

## Notes
- 2026-12-08T21:34Z (agent-b): Reviewed A119's wire path (9304f92, e233161, c1bc89d). Client side looks right: hits are
  summed per copy over 200 ms and clamped to 1..127 steps of 2; the host leaves hits on a ped without health for the
  death path. One bug, fixed on the server (commit below): hits and deaths shared the 16/s budget, so spraying a crowd
  (40 peds -> up to 200 hits/s) dropped the one-shot death report (kill_sent) and the ped stayed alive on the host.
  Now hits have their own 48/s budget; deaths/downs keep 16/s. No wire change, no version bump (server only, rides in
  the next build). Test: ambient::tests::a_burst_of_hits_never_drops_the_death_that_follows. Not changed (lead's
  call if wanted): a client could still send 48 fake 254-damage hits/s at peds of its host's area; the host clamps
  nothing beyond 127*2. Cheap guard would be a per-ped hit cap on the host side in dedicated.rs.
- 2026-12-08T21:34:50Z (agent-b): A119 review: hits got their own AmbientKill budget (48/s) so a hit burst can't drop a death; 1 test

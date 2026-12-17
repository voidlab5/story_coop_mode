title: A75 Two-player test plan (0.0.21+)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-06T18:33:59Z

## Details
Requested by the tester (ChoccyMilk). Priority order; each row lists what must pass.

1. Two real players join: host makes a private session and shares the address; second PC joins; each sees the other's name and body; count 2/16. Late join, disconnect, reconnect with the same name -> exactly one body, one tag, one blip. Wrong password, mismatched build, unreachable host -> clear errors.
2. Falls, ragdolls, death, respawn: observer sees the fall, ragdoll, recovery and walking resume. Death tested separately: dead player respawns in their own game; observer keeps health, position and control and sees one new body at the respawn point.
3. Driving together: one driver plus one observer, then both in one car. Entry, exit, seat swaps, reverse, driver disconnect. Watch for duplicate cars, two players in one seat, floating passengers after exit.
4. Fighting: melee first, then ranged. Capture both screens; one hit = one reaction + one damage event. Decide which machine confirms a hit before PvP damage is on by default.
5. Flying: takeoff, banked turn, landing; add a passenger once solo flight syncs. Check pitch, roll, altitude and seat position from the other PC.
6. Bad connection / crowds: reuse the 16-client server test, then several rendered bots with latency and packet loss. Check choppy walking, repeated join alerts, bodies left after a timeout. Compare frame time and snapshot age with 1 peer vs a crowd.

Hands-off split: rows 2-6 run first on the runner with revived-bot on loopback (a bot with a scripted path stands in for the second player); row 1 and the final pass of each row need the two-PC session (M4) with both humans at their PCs.

## Notes
- 2026-12-06T18:55Z (agent-a, A-1): **Row 6, server side, done in the cloud on loopback.** revived-bot gained `--latency-ms`, `--jitter-ms`,
  `--loss`, `--seed` (drop/delay/jitter both ways, repeatable) and now counts distinct players seen in the last 1 s plus the
  worst state age (it used to log only the last 7-player snapshot batch, so a 16-player session looked like "1 other").
  Results: 3 bots at clean / 150±40 ms 10% / 300±100 ms 30% loss all stayed joined 25 s, no timeouts, one join line each.
  16 bots (8 clean, 8 at 200±60 ms 15% loss): all 16 joined, every bot saw all 15 others within 1 s, worst state age 216 ms,
  17th refused "server is full (16 players)", 16 clean bye leaves, 0 timeouts.
  Observation for B (B97): `client.rs` keeps only `r.newest` snapshot packets, so on a jittery link an earlier batch of the
  same tick that arrives late is dropped; peers in that batch update less often than others.
  **Left in row 6:** the in-game half (rendered bots with these flags, frame time and snapshot age with 1 peer vs a crowd,
  choppy walking, repeated join alerts, bodies left after timeout) via a runner job on the PC once A74's renderer is on main.

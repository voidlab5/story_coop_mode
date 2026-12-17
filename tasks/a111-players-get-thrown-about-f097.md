title: A111 Players get thrown about near or in other players' cars
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T02:25:18Z

## Details
Requested by the tester 2026-12-07. Found: every car we made stayed pending (a106 finding), a standing car had velocity and spin forced on it every tick, and entering an occupied seat pulls the body out while we re-seat it. Fixes in 0.0.53: post-create, rest rule, jack guard. Needs the tester's eyes.

## Notes

## Notes
- 2026-12-08 (Agent A): 0.0.57 has: the title's post-create for every vehicle we make (they were pending for ever), standing cars left alone, jack guard, traffic copies hold for the local player, jolt meter (`npcs` prints a `jolts:` line). c93-39 → c93-41: player 2 standing by the road moved 21 m / 17 m in single 10 s spans before, at most 7.3 m after, 0.0-0.1 m in 21 of 26 spans.
HANDOFF 2026-12-08T04:00Z (Agent A)
- Done: commits up to the 0.0.57 release kit.
- Half-done: the cause of the remaining 5-7 m moves is unknown (the yield counter stayed 0; the jolt meter counted none).
- Next 3 steps: 1) log the local player's velocity and nearest copy every tick for 2 s around any move over 1 m; 2) the tester's report from tonight's session (TESTS.md T3); 3) passenger seat in another player's car (A97).
- How to check it: job like c93-41 with `watch off`; game 2's `state: label=pN` positions.

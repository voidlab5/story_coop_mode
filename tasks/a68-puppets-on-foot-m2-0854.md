title: A68 Puppets on foot (M2)
status: claimed
owner: agent-a
created_by: setup
updated: 2026-12-06T14:15:30Z

## Details
Lane A, M2. Borrow an ambient ped (pin, clear AI, drive it), then find ped creation and a respected set-transform, then move speed/heading for animation. Depends on: A66.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06T14:18:50Z (agent-a): ped pool walked read-only on the PC (runner job a68-01, probe 0.0.4): capacity 600, 0x100-byte peds, 122-150 live near the boat spawn, player = slot 1, nearest ped 8 m. findings/a68-ped-pool.md. Next: a borrow test (first write to game memory: own test DLL, off by default, through the runner), or find ped creation.
- 2026-12-06 agent-a: ChoccyMilk: "do next steps". Borrow test 1 (0.0.5, a68-02): the game rewrites ped+0x40..0x7f every
  frame (~50% put-back at 60 Hz writes vs 30 fps, avg 9 m). No crash, no failed writes. a68-03 (0.0.6) traces where the
  real position lives (read-only). findings/a68-ped-pool.md.
- 2026-12-06 agent-a: borrow tests 1–4 (0.0.5–0.0.9, a68-02..06): writing a borrowed ped + its traced copies from our own
  thread loses to the game (95–99% put back). The tester sees the ped at the spot 1–3 frames in 100. Copy writes cost
  ~65–69 ms whatever the write method. Next: game-thread tick via callhook (B92), then the title's create-ped with the
  player model ("two Jasons", tester 15:27 UTC). findings/a68-ped-pool.md.
- 2026-12-06 agent-a: borrow test 5 (0.0.11, a68-07): writes applied from the look_pull frame hook → put-backs ~11% (from
  95–99%). The copies were switched off (one apply 37 ms); the ped's own rows alone did it. Next: the remaining 11%, AI, skip animals.

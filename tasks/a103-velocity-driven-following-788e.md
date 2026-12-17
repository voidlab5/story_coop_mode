title: A103 Velocity-driven following for walking bodies (RedM doc rank 1)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T22:38:35Z

## Details
Requested by ChoccyMilk (chat, 2026-12-07): 'use what we learned about redm'. While a player moves on foot, their body's velocity is set each tick to the player's velocity plus a bounded pull (2/s of the error, at most 3 m/s) towards the player; the nav task still gives the walk animation. REVIVED_FOOT_VEL=1, or the test command footvel on|off. Measure with track lines: body error while the player walks, off vs on (c93-11 baseline: 1.3-2.3 m behind at 1.5-1.9 m/s).

## Notes

- 2026-12-07 (c93-17): measured, no gain (mean 0.51 m off vs 1.07 m on, different paths); stays opt-in. Details in docs/findings/a104-rage-net-layer-and-redm-roadmap.md.

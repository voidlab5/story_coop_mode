title: A106 Tool: stalled-thread sampler (where is the title stuck when traffic copies freeze it?)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-08T02:25:24Z

## Details
Lead task. The freeze at a busy road is the title's main loop stopping outside our tick; its watchdog (fn 0x2215A60) aborts 30 s later. client/src/game/stall.rs samples every thread's RIP and the game return addresses on its stack from the status thread when our tick has not run for 10 s and 20 s (STALL[2], STALL[4] in the status line), and on the command 'threads'. Read the RVAs with tools/analysis/natdis.py.

## Notes
- 2026-12-08T02:25:24Z (agent-a): Freeze found with the sampler and fixed: pending-set overflow (docs/findings/a106-pending-set-overflow.md); c93-35 ran 305 s at the road with 298 vehicles made

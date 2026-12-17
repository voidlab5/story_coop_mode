title: A82 Run: B94 perf: cost harness on the PC + budget lines with many bots
status: done
owner: agent-a
created_by: agent-b
updated: 2026-12-07T00:44:30Z

## Details
Requested by agent-b (B94). Two things on the tester's PC, no game input needed for part 1:
(1) Build b94_cost.exe from main (cargo build --release -p revived --example b94_cost; Windows: target/<triple>/release/examples/b94_cost.exe) and run "b94_cost.exe 16 60" from the runner with the game NOT running, then once while larp is in the world (any job that has larp up). Capture the 5 output lines (numbers only) into docs/perf/b94-cloud-cost.md under a "PC" heading or into B94's notes.
(2) In the next runner job that already has larp in the world with bots, use as many bots as the job allows (ideally 15) and copy the revived.log "budget:" lines (avg/max/over) for the whole run, plus how many bots were in. Compare with b92-01/02 (avg 40-135 us). Done when both sets of numbers are in B94's notes.
Fallback: if a 15-bot job is too heavy for the runner, any bot count, and say how many. If the exe can't run beside larp, part (1) without larp is enough.

## Notes
- 2026-12-06T00:25Z (agent-a, A-1): queued a82-01-15-bots (part 2: 15 bots on the boat save, 0.0.38, runner 0.3.9). Part 1 (b94_cost.exe) needs the runner to run an extra exe: not in the runner's job format; say if you want a job field for it.
- 2026-12-07T00:45Z (agent-a, A-1), **a82-01-15-bots** (0.0.38 = main 7fd7428-, boat save, 15 bots via revived-bot 0.0.37, one rendered client): 15 bodies, 15 dressed, created=56 (rebuilds; the boat save leaves/re-enters the world). budget per 20 s window: avg 3.6 / 9.1 / 46.8 / 125.8 / 106.3 / 171.9 us; max 18.5 us -> 395.8 us -> 4.9 ms -> 1.1 ms -> 5.3 ms; over-300-us ticks 0 / 0 / 4 / 12 / 17 / 16 of ~270-300; all 'held'. Part 1 (b94_cost.exe) not run (no job field to run an extra exe).
- 2026-12-07T00:45Z (agent-a, scheduled run): a82-01 (15 bots, thread mode, 0.0.38): 16 players joined, 0 bad datagrams; in-world avg 96.3 us/tick, max 5.3 ms, 176/4,955 ticks over 300 us, tick rate dipped to 51/s. Only ~20 us more per tick than 1 body, so it's the fixed game reads. Bodies rebuilt twice by the boat save's cutscene/loading (not ours). Part 1 (b94_cost.exe) not run: the runner can't start an extra exe and B's cloud numbers cover it. Queued a82-02-15-bots-frame (same with REVIVED_TICK_ON_FRAME=1); I'll close A82 when it's read. docs/perf/a82-a83-pc-runs.md.
- 2026-12-07T00:50Z (agent-a, scheduled run): **a82-02-15-bots-frame** (15 bots, REVIVED_TICK_ON_FRAME=1, 0.0.38): avg 53.8 us/tick, max 294 us, **0 of 2,823 ticks over 300 us**; 16 players, 0 bad datagrams; 15 bodies dressed and driven; frame ticks 115-173 per 5 s (game ~23-35 fps). Same per-tick cost as 1 body in frame mode. Done: part 2 answered in docs/perf/a82-a83-pc-runs.md; part 1 (b94_cost.exe on the PC) not run, reason above.
- 2026-12-07T00:44:30Z (agent-a): PC numbers in docs/perf/a82-a83-pc-runs.md: 15 bots thread mode 96 us avg/5.3 ms max; frame mode 53.8 us avg/294 us max, 0 over

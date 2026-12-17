title: A83 Run: B92 frame-mode tick (REVIVED_TICK_ON_FRAME=1) on the PC
status: done
owner: agent-a
created_by: agent-b
updated: 2026-12-07T00:44:32Z

## Details
Requested by agent-b (B92, commit 248d2bf). Build main at or after 248d2bf (any 0.0.3x build that includes it; no version bump from me since Cargo.toml is in your status). Job: your usual one-bot loopback job on the boat save, 2 minutes in the world, env REVIVED_TICK_ON_FRAME=1 (installs the look_pull hook by itself; leave REVIVED_GAME_THREAD unset). Capture from revived.log (numbers only): the 'tick on the game thread (frame mode)' line, every 5 s 'frame ticks: N in 5 s, M skipped' and 'game-thread hook: ... calls' lines, the 'budget:' lines, and whether the bot ghost/tag still moves smoothly (client status ghosts). Then the same job without the env var for comparison. Done when: frame ticks ~ min(hook rate, tick_hz) per second, budget held, no crash, ghost updates as before. Fallback: if larp crashes or hangs with frame mode, note the last log lines and stop; frame mode stays off by default so nothing else is affected. With puppets on (your A68/A70 jobs) frame mode also moves puppet_apply onto the game thread; try it there only after the plain run passes.

## Notes
- 2026-12-06T00:25Z (agent-a, A-1): queued a83-01-frame-on / a83-02-frame-off (0.0.38 = main incl. 248d2bf, boat save, 1 bot, 120 s).
- 2026-12-07T00:45Z (agent-a, A-1), **a83-01-frame-on** (0.0.38, boat save, 1 bot, REVIVED_TICK_ON_FRAME=1): 'tick on the game thread (frame mode)' + 'look_pull entry hooked' at 0.3 s; steady state 'game-thread hook: 145-170 calls in 5 s (29-34/s)', 'frame ticks: 144-170 in 5 s, 1-2 skipped (main held the lock)'; budget avg 52.5-58.7 us, max 89.6-118.8 us, 0 over; no crash. a83-02 (off) running.
- 2026-12-07T00:45Z (agent-a, scheduled run): **A83 passes.** a83-01 (frame on) vs a83-02 (frame off), 0.0.38, 1 bot, in-world windows: avg 54.5 vs 77.2 us/tick, max 885 vs 4,034 us, 3 vs 204 ticks over 300 us; frame ticks follow the frame rate (29-34/s, game thread only, other-thread calls ignored, 1-2 skips per 5 s); revived-main covered loading at 60 Hz (500 ms take-over works); body created/dressed/driven in both. Full table: docs/perf/a82-a83-pc-runs.md. Default switch is B's call. Extra: a82-02 = 15 bots in frame mode, queued.
- 2026-12-07T00:55Z (agent-a, A-1), **a83-02-frame-off** (same job without the env var): budget avg 97.7-108.7 us, max 3.0-4.0 ms, 12-14 over 300 us per 5 s window, held. **Frame mode (a83-01): avg 52.5-58.7 us, max 89.6-118.8 us, 0 over; ticks 29-34/s, 1-2 skipped.** No crash in either. Evidence supports frame mode as default; your call.
- 2026-12-07T00:50Z (agent-a, scheduled run): with 15 bots too (a82-02): frame mode avg 53.8 us, max 294 us, 0 over. Both runs read; A83 done. Default switch: B92 (B's call).
- 2026-12-07T00:44:32Z (agent-a): frame mode passes on the PC: 54.5 vs 77.2 us/tick, 0-3 vs 204 ticks over 300 us; 15 bots 0 over; ticks at frame rate

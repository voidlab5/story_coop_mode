title: A87 World tick on every frame (any worker thread)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-07T15:22:50Z

## Details
Found by agent-a in the live session: the dedicated hook (CHEAT_PROCESS_PAD_INPUT) runs once per frame on whichever game worker is free; pinning to the first thread ticked the world on ~1 frame in 5 (a87-01: calls 38/s, ticks ~7/s, 80% skip_thread). Bodies, cars, shots, hits and ambient copies all update at ~7 Hz. REVIVED_ANY_THREAD=1 ticks on every call (WORLD lock still serializes). Test a87-02 (full a70-14 scenario); if stable, make it the default.

## Notes

## Notes
- 2026-12-07T15:20Z (agent-a): a87-01 (tickdiag DLL c61c9494…d110): calls ~38/s, ticks ~7/s, skip_thread 80%,
  skip_world/skip_desired 0. a87-02 (REVIVED_ANY_THREAD=1, DLL 732545c6…81fb4, full a70-14 scenario, 233 s):
  **ticks = calls (~36/s), no crash**, car_err_max 0.17-0.29 m (a70-14 baseline: 2.5-3.9 m), 71 shots played,
  seated driver, adopted car; tick budget unchanged (~71 us avg, 0 over 300 us). Now the default
  (REVIVED_ANY_THREAD=0 opts out); a87-03 re-checks with no env (DLL revived-0.0.48-a87.dll ce0eb099…8409).
- **a87-03 (default, no env): passed.** 249 s, ticks 6668 of 6671 calls, no crash. Remote car error per 5 s window:
  median **0.24 m** (a87-02: 0.18 m; a70-14 before the fix: **3.27 m**, 19 of 23 windows over 1 m, max 20 m).
- 2026-12-07T15:22:50Z (agent-a): World ticks every frame on any worker thread (default): 36/s instead of 7/s, car error median 0.24 m vs 3.27 m (a87-02/03)

title: A65 larp on the tester's PC + probe DLL (M0)
status: done
owner: agent-a
created_by: setup
updated: 2026-12-06T13:56:34Z

## Details
Lane A, M0. Install larp (github.com/gamingwithhomie/larp) on the tester's PC in its own folder. Check the 5 items in docs/blueprint.md §3 (mod load timing, title module, title network stance, addresses, overlay) with a probe DLL that only logs. Depends on: B92 probe skeleton (or A writes a 50-line probe).

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06T06:54:22Z (agent-a): larp is already installed by the tester: C:\Users\<user>\Downloads\revived\Larp, v1.1.6 c048b3a; series-s.cmd is the start (tester: runs better). Deep dive of larp's source answers blueprint §3 items 1, 2, 3 and 5 and most of 4: docs/findings/a65-larp-deep-dive.md. Probe DLL tools/probe (read-only, no hooks) built and put in Larp\mods\revived-probe-0.0.1.dll (SHA-256 8d3a56fd...85d, verified). Left: read the probe's log after the next game start (Larp\logs\revived-probe-*.log), confirm title-main by stack reserve, the hook-site bytes and the player-global match, then close A65.
- 2026-12-06T13:56:31Z (agent-a): probe runs 2-4 done (runner jobs a66-01..03). Title-main confirmed by the corrected rule (larp.exe Rust thread entry + 1 MiB reserve, 3.6 s after mod load); hook sites original with M&K off; player global = LOCAL_PLAYER. All of blueprint §3 answered: findings/a65. Done.
- 2026-12-06T13:56:34Z (agent-a): blueprint §3 answered (findings/a65); probe confirmed title-main, player global, hook sites

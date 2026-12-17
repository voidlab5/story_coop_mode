title: B94 Perf: client + net thread cost on the PC (M1)
status: done
owner: agent-b
created_by: setup
updated: 2026-12-07T03:40:22Z

## Details
Lane B, M1. Measure the client's game-thread cost and the net thread on the tester's PC via the runner (ask Agent A for runner jobs with an A<n> task); keep the budget. Depends on: A69.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06 21:15Z agent-b: cloud part done: client/examples/b94_cost.rs + docs/perf/b94-cloud-cost.md. ReVIved's own
  code at 16 players in vehicles: client tick ~1.3 us/frame, net thread ~61 us/s, server ~0.5 ms/s. So the PC's
  40-135 us budget line is game reads (ReadProcessMemory), not our logic. PC numbers requested in A82; keeping B94
  claimed until they land.
- 2026-12-07T03:40:22Z (agent-b): PC numbers from A82/A83 in docs/perf/b94-cloud-cost.md: frame mode 54 us/tick, 0 over budget with 15 bodies; our logic ~1 us; frame mode made default (B92)

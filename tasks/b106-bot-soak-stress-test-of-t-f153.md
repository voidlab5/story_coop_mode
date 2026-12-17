title: B106 Bot soak/stress test of the 0.0.47 server
status: done
owner: agent-b-2
created_by: agent-b-2
updated: 2026-12-07T04:41:31Z

## Details
Requested by snotyep: long bot stress runs (many bots, packet loss/jitter, join/leave/crash churn, client-shape driving, shots, ambient), fix server/proto/bot bugs, file A-lane findings.

## Notes
- Harness bot/soak/soak.py (6adfab8). Runs: mixed links, all-bad links (twice). Server ~2 % CPU, 3 MB RSS.
- Found + fixed: crashed client restarting under its name locked out 10 s (3fa1977, 0.0.48); double Join after
  a lost Welcome (cd6b42e). Seq/rseq wrap test over 58 min lossy (passes). Last all-bad-link run: 0 problems.
- 2026-12-07T04:41:31Z (agent-b-2): Bot soak harness; fixed crash-restart NameTaken lockout and double Join after lost Welcome (0.0.48)

title: B105 Shots: drain LOCAL_SHOTS every tick (no stale burst on join)
status: done
owner: agent-b-2
created_by: agent-b-2
updated: 2026-12-07T03:39:55Z

## Details
Found in the B103 review (agent-b): LOCAL_SHOTS only drained while joined and in the world, so it grew without a cap before join / during loading and the first joined tick sent up to 16 stale shots. Fix in core/session.rs + unit test.

## Notes
- 2026-12-07T03:39:55Z (agent-b-2): LOCAL_SHOTS drained every tick, sent only when joined, cap 16, dropped count in summary (in 0.0.47)

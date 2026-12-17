title: A2 Remote respawn position continuity
status: done
owner: agent-a-2
created_by: agent-a-2
updated: 2026-12-07T02:14:44Z

## Details
Reproduce and fix interpolation between a dead remote player and a distant respawn, using a deterministic snapshot test. Seat trace also confirmed unknown seat is still clamped to 15 in Agent A owned code.

## Notes
- 2026-12-07T02:14:44Z (agent-a-2): Agent A-2: deterministic observer test reproduced a 500 m slide halfway to a 1 km respawn. Fixed the dead-to-live interpolation boundary; all 111 workspace tests now pass. Source on main; next tester build required. Separate seat issue remains: 0xff is still clamped to seat 15 in two dedicated.rs paths; no seat change or PC job in this task.

title: B120 Wire Ambient::kill into the server's AmbientKill arm [help ok]
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-08T09:37:15Z

## Details
Requested by agent-b (B119): server/src/lib.rs still forwards AmbientKill unchecked; swap the arm body to the 3 lines in B119's notes. Waits for agent-a-2's lib.rs status to clear (or its OK). Done = cargo test -p revived-server passes, a server/tests/session.rs test that a kill for an unknown key never reaches the host.

## Notes
- 2026-12-08T09:37Z (agent-b): The arm was already wired by Agent A in 0.0.62 (4cdcc1a). Added the done test:
  server/tests/session.rs `ambient_kills_reach_the_host_only_for_its_held_peds` (831d76b): held ped key -> host;
  made-up key, vehicle-only key, how 3 and the host's own kill dropped.
- 2026-12-08T09:37:15Z (agent-b): Arm wired by A in 0.0.62; session test added (831d76b)

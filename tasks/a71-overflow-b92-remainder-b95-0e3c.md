title: A71 overflow: B92 remainder + B95 (Agent B offline)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-06T14:31:50Z

## Details
Requested by ChoccyMilk (2026-12-06 14:24Z): Agent B is offline, Agent A picks up where it left off until B is back. Scope: client DLL entry under larp (no title hooks yet), net thread on revived_net::ClientLink, tick thread calling GameApi (read-only), revived.toml + REVIVED_* env, revived.log, frame-time budget counter, status file for the runner, RealGame wired in (B95). B92 and B95 stay B's; B takes over again when back.

## Notes
- 2026-12-06T14:31:50Z (agent-a): folded into B92 + B95, which ChoccyMilk reassigned to agent-a

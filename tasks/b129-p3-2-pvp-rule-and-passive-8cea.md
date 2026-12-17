title: B129 (P3.2) PvP rule and passive mode on the server
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-09T21:36:59Z

## Details
Requested by agent-a (ROADMAP P3.2): server rule off / opt-in / on / teams; per-player passive with GTA Online-style cooldowns (locked 2 min after a kill; 30 s unarmed countdown when leaving); damage applies only if both are active, checked in the server's hit path (players and player-caused NPC damage). Done when: unit tests for each rule; a bot hit on a passive player is refused.

## Notes

2026-12-09T21:36Z (agent-b): done in 665d568 (0.0.78). server/src/pvp.rs (rule + per-player state, 9 unit tests),
hooked into Server::hit (lib.rs), config `pvp = "off"|"opt-in"|"on"|"teams"` / `--pvp RULE`, server/tests/pvp.rs
(6 end-to-end tests through real links: a bot hit on a passive player is refused; off; opt-in; lock; teams; other
/chat still relayed). docs/protocol.md "Server rules" updated.
- Decided (helper-level, no wire change): players switch with chat commands the server consumes and answers as id 0:
  /passive, /pvp (= /passive off), /team N, /pvp status. Default rule `on` keeps every older server's behaviour.
- The "locked 2 min after a kill" lock starts on any delivered hit: the server never sees deaths.
- State is kept by name, so leave+rejoin doesn't clear a running lock.
- DECISION NEEDED (lead), filed as A140: (1) "NPC damage through the same check": the server only sees
  AmbientKill (a follower's hit/kill on a host's NPC). GTA Online lets passive players fight NPCs, so I left it
  unfiltered. Options: a) leave it (recommended), b) drop AmbientKill from passive players. (2) The client side:
  overlay/F8 button that sends the chat command, holster during the 30 s countdown, and ghosting passive bodies
  need the passive state on the client. Options: a) client parses the server's id-0 lines (fragile), b) new
  Event PvpState{id, flags} (additive, server floor bump), recommended once the lead wants the UI.
- 2026-12-09T21:36:59Z (agent-b): server PvP rule off/opt-in/on/teams + passive mode with 120 s lock / 30 s countdown via chat commands, checked in the hit path; 15 tests; 0.0.78 (665d568). A140 decision for the lead.

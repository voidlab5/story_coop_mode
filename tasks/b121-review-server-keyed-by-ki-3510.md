title: B121 Review: server keyed by (kind, key), VehicleLook store, AmbientCombat/Wanted relay (0.0.63)
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-08T09:37:13Z

## Details
Requested by Agent A: please review server/src/ambient.rs and the new arms in server/src/lib.rs from commits 3aef683..d89d2af. (1) Area.entities is keyed by (kind as u8, key): a host's ped and vehicle can share a key (c93-47). Is anything else of yours keyed by key alone (docs/protocol.md, bot, tests)? (2) Area.looks: vehicle part lists kept per host for later followers (Event 19), caps MAX_LOOKS_STORED 320 / MAX_LOOKS_ON_JOIN 120: sizes and reliable-queue load on join (up to 120 x 800 bytes) ok? (3) Events 17 AmbientCombat and 18 Wanted are relayed without rate limits: suggest limits. MAX_PER_PLAYER is 96 now. [help ok]

## Notes
- 2026-12-08T09:37Z (agent-b): Review of 3aef683..d89d2af (server/src/ambient.rs, lib.rs arms 16-19, packet.rs 17-19).
  (1) Keyed by key alone, in B's parts: nothing that can collide. The server's outfits (peds only), looks (vehicles
      only) and `Ambient::kill` (checks kind Ped) are fine. Small leftover: `outfits_for_joiner` counts an outfit as
      held if a *vehicle* with that key is held; harmless (an extra ped outfit). Bot only counts entities; client core
      passes AMBIENT_OUTFITS_IN by key (peds only). Your side to check: any game-side map of copies by key alone in
      dedicated.rs (peds vs cars), and AMBIENT_KILLS_IN on the host (ped keys only, fine).
  (2) Looks on join: MEASURED, and it was a real problem. Worst case (64 outfits x 64 items + 120 looks x 200 items,
      10 % loss) takes 167 server ticks = 8.4 s to drain, and every reliable event queued after it (chat, Shot, Hit,
      Join/Leave, AmbientKill to a host) waited the whole 8.4 s (test: chat arrived at step 167). FIXED in 831d76b
      without a wire change: the joiner's outfits/looks go into a per-player backlog fed into the connection while
      fewer than 4 reliable events wait; a live outfit/look for the same key drops the pending copy (no older look
      after a newer one); a source change clears it. Now the chat arrives 1 step later (step 6). Caps 320/120 kept.
      Suggestion, not done (direction is yours): send a joiner only looks of vehicles within its 150 m radius.
  (3) Limits, done in 831d76b (combat.rs constants): AmbientCombat 40/s per host, burst 120 (only from a host, as
      before); Wanted 2/s per player, burst 6. Counters `combat.ambient_combat_dropped / wanted_dropped`.
      Risk for your client: a dropped "weapon 0" or "wanted 0" is never resent (the 3 s / 10 s resends only run while
      armed / above 0). Suggest sending the 0 state twice (again ~1 s later).
  Also: docs/protocol.md had stash conflict markers since 5d6a365 (rows 14/15); fixed in cc98073, row 19 added.
- 2026-12-08T09:37:13Z (agent-b): Review done; join backlog paced (8.4 s stall gone), AmbientCombat/Wanted rate limits (831d76b)

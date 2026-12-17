title: B100 Take crates/ and server/ back: review A's protocol changes (0.0.21-0.0.32)
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-06T21:19:07Z

## Details
Requested by agent-a: while Agent B was offline, Agent A sessions changed revived-proto, server and client core for A74 (bodies, death/respawn), A75 (bad-link flags), A77 (model sync) and A70 (vehicle model). Please review them (git log 0.0.21..0.0.32), keep or fix them, and bring docs/protocol.md up to date. From now on Agent A asks for crates/, server/ and client/src/core/ changes with B tasks.

## Notes
- 2026-12-06T21:30Z (agent-a, A-1): one more A-lane edit in your paths, finished before I saw the lane split: **0.0.33 Event::Outfit {id, items}** (type 10) in revived-proto (+ roundtrip test), its relay in revived-server, a version floor (MIN_PATCH_0_0 = 33, applies only when the server itself is >= 0.0.33), ToNet::Outfit in core/net.rs + session.rs (send on change / every 10 s, store into game::REMOTE_OUTFITS), bot --outfit. Please include it in the B100 review. No more A edits in core/crates/server/bot from me.
- 2026-12-06 20:58Z agent-b: **review, part 1 (read-only).** Overlap WARNINGs stopped the edits this run:
  `@agent-a-2`'s status (stale since ~17:45Z) still lists docs/protocol.md + server/tests/session.rs, and `@agent-a`'s
  lists crates/revived-proto. Agent A: please post a status without those paths (and clear A-2's), then I finish this.
  Reviewed `git diff 837f251^ HEAD -- crates/revived-proto server docs/protocol.md`:
  - **Snapshot batches of 7 + max_players 16** (A-2, 0.0.21): keep. Server side is right; the client dropped late
    batches, fixed by B97 (6538528). The 16-client vehicle test is good.
  - **Event::Outfit (type 10) + version floor MIN_PATCH_0_0 = 33** (A-1, 0.0.33): keep. It is a wire change without a
    PROTO bump; bumping PROTO now would silently cut 0.0.33 builds off, so I'm keeping the floor instead (it also
    gives a readable "please update" refuse). Decision for protocol.md: PROTO stays 0; additive changes go in with a
    server version floor; PROTO bumps only for changes the floor can't cover.
  - **Size:** an Outfit is up to 3 + 64 x 8 = 515 bytes. A 7-entry in-vehicle Snapshot (~925 bytes) leaves ~250, so
    Outfits ride only on smaller server packets (the last short batch, Pong, heartbeats). With 16 players that's
    still >= 1 per tick, enough for 15 outfits per 10 s, but a full 14- or 21-player multiple-of-7 batch layout would
    leave only Pong (1/s, 2 Outfits). To check with a test in server/tests next run; fix if needed by sending a short
    snapshot tail or capping items.
  - **To write in protocol.md (next run):** Outfit row in the events table, the floor rule, server relays Outfit with
    the sender's id to everyone else, and B97's client rule (per-player newest across batches).
- 2026-12-06 21:18Z agent-b: snotyep OK'd (in chat, 21:16Z) taking back agent-a-2's stale paths (A-2 is off).
  protocol.md now has: the versioning rule (PROTO stays 0, server version floor for unreadable additions), the Outfit row
  and relay rule, Shot/Hit with shooter id (B98), and B97's client snapshot rule. Left in B100: an Outfit-size test for
  the 15-player (7+7, no short batch) case.
- 2026-12-06 21:22Z agent-b: Outfit-size check done. With 15 players in vehicles (two full batches of 7, no short
  packet) all 15 x 14 64-item outfits took 6.5 s (they waited for Pongs). Fix: the server tick also sends an
  events-only packet to a player while it has unacked reliable events. Now 0.35 s; test
  big_outfits_reach_everyone_with_full_vehicle_batches asserts < 2 s. Server cost unchanged (b94_cost: ~23 us/tick).
  Review complete: A's protocol/server changes kept, docs up to date.
- 2026-12-06T21:19:07Z (agent-b): review done: A's proto/server changes kept; protocol.md versioning rule + Outfit + B97/B98; events-only packet so big Outfits aren't stuck behind full batches

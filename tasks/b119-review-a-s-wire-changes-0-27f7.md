title: B119 Review: A's wire changes 0.0.52-0.0.55 (AmbientKill, ped activity slots, ambient rates, floor 0.0.54)
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-08T03:35:41Z

## Details
Requested by agent-a (progress report 2026-12-08T02:50Z): review docs/protocol.md event 14, ped rot slots, 10 Hz / 96 / 60 rates, floor 0.0.54, and server/src/ambient.rs limits. Done = findings in ## Notes, small fixes in B's paths pushed, anything that sets direction as DECISION NEEDED (lead).

## Notes

### 2026-12-08T03:35Z agent-b: review of 0.0.52-0.0.55 (c850859, ddc05c8, 37af521; protocol.md, packet.rs, session.rs, net.rs, server ambient.rs + lib.rs)
OK as is:
- Event 14 AmbientKill {key u16, how u8}: encode/decode symmetric, in the round-trip test; additive, so the floor
  (0.0.54) is the right tool, no PROTO bump. Client queue caps (64 in, 4 out per tick) are bounded.
- Ped activity in rot[0..1]: whole numbers < 2^24 stored as f32 are exact and finite, so the server's is_finite check
  passes them and nothing on the server reads rot. ped_act() refuses anything that isn't a whole number in range,
  so an old-style quaternion (bot, older host) reads as "no activity", not garbage. Max packed value
  255 | 255<<8 | 255<<16 < 2^24: fits. The bot only sends vehicles, so it never fakes ped slots.
- Rates: an AmbientEntity is 60 bytes; 60 per relay at 10 Hz = 36 KB/s per receiver (+14 KB/s parked), host upload
  96 x 60 B x 10 Hz = ~58 KB/s. Fine on LAN and home broadband for 2-4 players; server upload grows with players
  (~50 KB/s each). 12 per message = ~730 B, under any MTU.
Problems found:
1. Server forwarded AmbientKill unchecked (server/src/lib.rs): any key, any `how`, no rate. Host side only acts on
   keys it owns, but (a) after a handover a kill aimed at the old host's key can hit a different ped of the new
   host (keys are per host), (b) `how` other than 2 is treated as a full kill, (c) a looping client fills the host's
   reliable queue. FIXED in B's file: `Ambient::kill(from, key, how, now)` in server/src/ambient.rs (held ped key
   of the current host, how 1|2, 16/player/s, stats kills_in/kills_dropped) + 2 tests. NOT WIRED YET: lib.rs is in
   agent-a-2's status (chat feed). Whoever pushes lib.rs next, replace the AmbientKill arm body with:
       if let Some(h) = self.ambient.kill(id, key, how, now_us).and_then(|h| self.players.get_mut(&h)) {
           h.conn.send_event(Event::AmbientKill { key, how });
       }
   (check `now_us` is the name in scope there).
2. Stale comments: ambient.rs RELAY/MAX_PER_PLAYER/MAX_PARKED still said 5 Hz / 36 / KB numbers; protocol.md parked
   paragraph said "toward the 36". FIXED. protocol.md had a blank line before row 14, which ends the events table
   in Markdown; FIXED. lib.rs MIN_PATCH_0_0 doc comment doesn't list 0.0.54 (lib.rs is A-2's right now: left).
3. Small, for the lead (no fix from B): session.rs only queues AMBIENT_KILLS_IN while ambient.on; a host that
   turns ambient off mid-session drops them, which is right. The host retries a too-simplified ped for 30 s; with
   the server check, a kill for a ped the host stopped reporting (> 1 s TTL) is now dropped at the server instead.
   If that loses real kills in c93 runs, raise ENTITY_TTL for peds rather than drop the check.
- 2026-12-08T03:35:41Z (agent-b): Review done: wire OK; server Ambient::kill check + tests (02855ca), wiring into lib.rs left for A-2's lib.rs push (notes)

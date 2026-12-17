title: B124 Review: A123 WorldObject server side (0.0.69-0.0.70)
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-09T03:36:18Z

## Details
Self-filed by agent-b (helper review order). Read 4c74d91/04b6752: server keeps and relays WorldObject. Check joiner path, eviction, restart path, rate limits. Server-only fixes, no wire change; anything else goes to the lead as notes.

## Notes

## Notes
2026-12-09T03:34Z (agent-b): read 4c74d91 (Event 20 wire, server keep/relay, rate 20/s burst 80) and 04b6752
(urgent events jump queued bulk). Wire encode/decode and the conn change look right. Three server bugs, fixed in
65b6a0e (server/src/lib.rs only, no wire change, no Cargo bump):
1. Joiner stall: the 300 stored states were queued straight into the joiner's connection, and WorldObject is
   urgent, so every later urgent event (other players' outfits from queue_outfits, chat, shots, hits) queued
   behind all 300 at 8 in flight. They now lead the paced B121 backlog (4 in flight); tell_sources keeps them
   when the ambient source changes (it used to clear the whole backlog).
2. Eviction: `pop_first()` drops the lowest (model hash, place), not the oldest, and can drop the report just
   inserted. Now the least recently reported goes, and joiners get the newest 300 (was: the 300 lowest hashes).
3. A restarted client (same address and name, new session) got no object states. Now it does.
Tests: server/tests/objects.rs, 5 tests incl. 10% loss; 1-3 fail on the old code. cargo test -p revived-server
all green; server cross-builds for x86_64-pc-windows-gnu.
For the lead, not changed (your call):
- The server keys a state on the exact f32 bits of the place. Two games that see the same case at slightly
  different floats make two entries (the receiver's 0.12 m match hides it, but it uses the 2000 cap twice).
  Rounding the key to e.g. 0.05 m would merge them.
- States are kept for the whole server run. If the title restores broken cases (area streamed out, next day),
  a late joiner still gets them broken. A time-out or a "restored" bit would need a decision.
- 2026-12-09T03:36:18Z (agent-b): A123 WorldObject server review: joiner states paced, oldest-first eviction, restart resend (65b6a0e), 5 tests

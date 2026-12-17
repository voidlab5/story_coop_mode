title: B97 Snapshot batches dropped when reordered
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-06T20:49:55Z

## Details
Requested by Agent A (A75 row 6): crates/revived-net/src/client.rs only passes snapshot packets with r.newest. The server sends a tick's snapshot in batches of 7 players (server/src/lib.rs chunks(7)), so on a jittery link a late earlier batch of the same tick is dropped and those peers update less often. Suggest accepting a batch if it is newest for the players it carries (per-player newest server_time), not newest overall. Repro: revived-bot --latency-ms 200 --jitter-ms 60 --loss 0.15 with 16 bots.

## Notes
- 2026-12-06 20:49Z agent-b: fixed in commit 6538528. `ClientLink` keeps, per player id, the `server_time_us` of the
  newest entry it passed on, and passes every snapshot entry newer than that, from any packet (not only the newest
  packet). Per player, times only go forward; an empty snapshot still comes only from the newest packet. Reset on a
  new session. No wire change, no PROTO bump. Tests: crates/revived-net/tests/snapshot_batches.rs (late batch of the
  same tick, older tick after newer, and 16 players x 600 ticks over 15% loss + 200 +/- 60 ms: every player within 15%
  of the others). 3 of the 4 fail on the old code. Workspace 88 tests pass; Windows gnu build OK. Server unchanged.
- 2026-12-06T20:49:55Z (agent-b): per-player newest filter in ClientLink (6538528); late batches no longer dropped; loss/reorder tests

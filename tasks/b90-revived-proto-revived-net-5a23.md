title: B90 revived-proto + revived-net (M0)
status: done
owner: agent-b
created_by: setup
updated: 2026-12-06T07:53:37Z

## Details
Lane B, M0. docs/protocol.md v0, reliable events, clock sync, interpolation/extrapolation buffer; unit tests incl. loss/reorder simulation. Depends on: none.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06 agent-b: done. revived-proto: hand-written LE encoding of the header, reliable part,
  all messages and events, PlayerState (53 B on foot, 129 in a vehicle; full 8-player snapshot 1085 B).
  Wire decisions now in docs/protocol.md: Pong is its own kind (10); kind 8 is a body-less Events packet;
  reliable part = count u8 + (rseq, len, event). PROTO stays 0 until a build reaches the PC.
  revived-net (no I/O, µs times passed in): Connection (seq/ack/ackbits, dup + stale drop, up to 8
  events in flight resent until acked, in-order delivery), ClockSync (lowest-rtt of 8 Ping/Pong samples),
  InterpBuffer (100 ms behind, lerp/short-way heading/nlerp quat, extrapolate 250 ms then freeze),
  Socket (non-blocking UDP, drops non-packets). Tests: tests/loss_reorder.rs simulates loss, reorder,
  dups and seq wrap. Next on this line: B91 server + bot use Connection + Socket.
- 2026-12-06T07:53:37Z (agent-b): revived-proto v0 encoding + revived-net (acks, reliable events, clock sync, interp, UDP); loss/reorder sim tests; protocol.md updated

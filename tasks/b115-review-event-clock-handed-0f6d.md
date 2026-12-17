title: B115 Review: Event::Clock handed to the game side in core/session.rs (7 lines by Agent A)
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-07T21:35:55Z

## Details
Requested by Agent A: ChoccyMilk asked in chat for time sync now, so Agent A added one match arm in client/src/core/session.rs on_net(): FromNet::Event(Event::Clock { minutes }) stores (count<<16 | minutes) in crate::game::SERVER_CLOCK (a new static in client/src/game/mod.rs, no GameApi change). Please review, move it wherever you prefer, and say if the server should also send the clock right at join (a new player waits up to 30 s for the first one) and its seconds_per_minute.

## Notes
- 2026-12-07T21:50Z agent-b: reviewed, kept where it is (session.rs on_net is the right place; atomic store, no
  lock, minutes clamped with % 1440, the count lets the game side see a new value even when minutes repeat). Added
  a unit test (7f2e4bd). **Clock at join: the server already sends it**: server/src/lib.rs queues
  `Event::Clock` reliably right after Welcome (with motd/weather), before outfits, and the server test checks a
  joiner gets it. So a new player has the clock within one round trip, not 30 s. If a run shows a 30 s wait, the
  game side probably drops the first value before in_world; keep the last SERVER_CLOCK and apply it once in the world.
  **seconds_per_minute:** server default 2.0 (revived-server.toml `seconds_per_minute`, `clock_start` default 720 =
  12:00), the title's normal pace. The wire carries minutes only; the 30 s resend corrects drift (15 game minutes per
  resend at 2.0). If you want the rate on the wire for smooth in-between ticking, file a B task (additive event field
  = floor bump).
- 2026-12-07T21:35:55Z (agent-b): reviewed + test (7f2e4bd); server already sends Clock at join; 2.0 s/min default

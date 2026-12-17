title: B122 Review: A116 wanted host + A115 outfit refs on the server (0.0.64/0.0.65)
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-08T15:35:26Z

## Details
Self-filed by agent-b (helper order: no Review:/help-ok task free; A106 sits on dedicated.rs in the lead's status). Read d4a7913/2059d90 server + protocol changes, add edge-case tests in server/src/ambient.rs, report in notes. No wire change, no direction changes.

## Notes
2026-12-08 15:34Z (agent-b) Review of d4a7913 + 2059d90 (server/src/ambient.rs set_wanted/assign, lib.rs Wanted arm,
floor 0.0.64, protocol "Outfit asset references"). Verdict: no bugs found; the rules do what the comments say.
- Added 3 tests (server/src/ambient.rs): two wanted followers (most wanted wins, tie = lower id); a host whose
  level ends while a follower is still wanted hands the area on to that follower (one more hand-over); a wanted
  take-over at the area edge (150 m) splits off a follower on the far side (300 m from the new host), which then
  hosts its own area; a wanted level is forgotten on leave (rejoin = follower). All pass with the code as it is.
- Worth knowing (lead's call, not changed): each wanted change between two wanted players near each other moves
  the area once (60-ped hand-over each time). If chases show back-and-forth, a minimum hold (e.g. no wanted-driven
  hand-over within 15 s of the last one) would be a 5-line change in assign(); B can do it if A asks.
- The edge take-over can split an area (3rd test). Fine by A118's adoption, but a third player can end up hosting
  just because someone else got wanted.
- Wanted rate limit (B121, 2/s burst 6): a dropped event also skips set_wanted, so server and clients agree; the
  client's 1 s/2 s resend of 0 covers a drop. OK.
- Outfit refs: count still <= 64 pairs (MAX_OUTFIT), server passes them unread, backlog pacing unaffected. OK.
- No wire change, no Cargo bump (Cargo.toml version is the lead's build stream; rides in the next one).
- 2026-12-08T15:35:26Z (agent-b): No bugs in A116 wanted-host server rules; 3 edge-case tests (95d307f); hold-time idea left to the lead

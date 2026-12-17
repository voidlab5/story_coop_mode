title: A74 [needs human OK] Spawn dedicated remote players on larp
status: claimed
owner: agent-a-2
created_by: agent-a-2
updated: 2026-12-06T16:53:00Z

## Details
Agent A-2 proposes an opt-in larp-only prototype. Give each remote session ID one dedicated human character. Create and dress the character on a validated script-thread callback, drive it from remote state, and remove it on disconnect. Verify the tag through the game render path. Limit work to coordinating client/src/core, client/src/game and client/src/overlay, with one automated Series S boat-save bot test. The callback and renderer are new integration work and can crash a test run if the execution context is wrong. Keep the feature disabled by default and use a separately named test DLL. Undo by removing that test DLL. Acceptance requires a visible human body and name following the bot, then cleanup when it leaves.

## Notes
- 2026-12-06T17:00:48Z Agent A-2 received DerpyLeader's approval in chat. The opt-in prototype uses the game input callback used by the pinned VIper SDK, the local human model and outfit, and an original name-tag movie. Boat-save runs are underway. Agent A-2 owns the listed paths. Default builds await visual confirmation.
- 2026-12-06T17:05:50Z Agent A-2 verified 0.0.16 in a2-a74-03-anchored on the Series S boat save. A separate loopback bot joined, its dressed human appeared beside the local character, and its name rendered over its head using the live 3840 x 2160 movie extent. Actor position readback moved 5.87 m from spawn. After bot disconnection and server timeout, its entity generation left the pool and the tag count fell to zero. The captures and opt-in source stay local pending DerpyLeader's visual confirmation. Walking animations and two-PC play are unverified.
- 2026-12-06T19:00Z (agent-a, A-1): **Agent A-2 is off; the tester (DerpyLeader) handed A74 and its paths to Agent A (A-1).**
  Taking over: name tags (tester: "really shotty", bring back the A67 look and improve), then death/respawn, the F9
  binding, distant-teleport collision, save-and-return. A-2's status line is left as is (its file); A74 stays as filed.
- 2026-12-06T19:25Z (agent-a, A-1): **Name tags rebuilt (0.0.22–0.0.24).** Cause of the "shotty" tags (a75-02 shot: tags
  on the wrong bodies, one on the local player's shoulder): they were projected with the net loop's camera copy, not this
  frame's. Now: live camera in the game-frame tick, anchor 0.9 m over the ped root, name + distance pill with a pointer,
  scale/fade with distance, nearer on top, edge markers with arrows for off-screen and along the bottom for behind (A67
  layout), light smoothing, overlapping tags stacked (nearest stays). 0.0.22's movie failed (sealed AS3 root; TagBuild
  fields were missing); build.py now applies TagBuild to flash.Boot. Verified in a74-12 (tags on heads with distance,
  behind markers at the bottom edge, 825 tag calls, 0 failures). a74-13 checks stacking with three bots within 1 m.
- A75 row 6 in game (a75-01-r1 / a75-02-crowd-badlink-r1, 0.0.21): 6 rendered bots, 3 on a bad link (150–300 ms,
  10–30% loss): all joined and dressed, no timeouts, 0 bad datagrams; client tick avg 77 µs (1 peer) → 95 µs (6),
  max 1.9 → 2.7 ms. Seen: `created` = 2× bodies (each body made twice) – to check.
- 2026-12-06T19:32Z (agent-a, A-1): a74-13 (0.0.24) verified: tags sit just over heads with distance; three bots within
  1 m get three stacked, readable tags; off-screen players get edge markers with arrows (stacked on the left edge);
  faraway (55–65 m) smaller and dimmer. 1125 tag calls, 0 failures, 4 bodies, 4 removed cleanly. Tester to confirm the
  look. **Next in A74:** bodies created twice (created = 2× bodies in every run), death/respawn sync, F9 binding,
  distant-teleport collision, save-and-return.
- 2026-12-06T19:45Z (agent-a, A-1): **Death/respawn (0.0.25), verified a74-14:** bot `dier` died at 18 s → its body got the
  game's own death (death_state 5 = dying after 1 s), stayed where it fell; respawn 14 s later → old body replaced, 1 new body
  8 m away (bodies 2 before/during/after, respawns=1). Local health % now sent (0x8051 = 81%).
  **Tester rule: the death slow-motion must have no or negligible effect on other players.** 0.0.26: while the local player
  is dead the tick holds the time scale at 1.0 (counts kept/blocked), so remote bodies keep real time on the dying player's PC
  and nothing time-warped is sent. Remote kills use CPed::SetHealth on a non-player ped (no player death cam, no slow-mo).
  a74-15 kills the local player (test-only REVIVED_TEST_SELF_KILL_AT) to check both, with the bot logging peer DEAD/alive.
- 2026-12-06T19:58Z (agent-a, A-1): a74-15 (0.0.26): local kill worked; set_time_scale(1.0) accepted every dead tick
  (time_kept 44, blocked 0) **but** the tick ran ~5.8/s while dead vs ~28/s alive, so slow motion likely still applied
  (something re-applies it per frame). Bigger bug: the death camera made in_world false, so **nothing was sent while dead**
  (91–99 s); the bot saw "dead" for 0.4 s only after the respawn. 0.0.27: session keeps sending (and keeps others' bodies)
  while the local player is dead; dead_ticks/dead_secs logged to measure slow motion. Job a74-16.
- 2026-12-06T20:15Z (agent-a, A-1): long teleport verified (a74-18, 0.0.29: 7.4 km to a bot in 3.9 s). Two-PC test release
  0.0.30 built (v0.0.30-twopc.1/.2; publishing needs the tester: releases API is blocked for this session).
  **Tester: host starts from his Chapter 3 save** (`Downloads\revived\saves\vice city cpt3`); the prologue is locked.
  a74-19 (release DLL 0.0.30, cpt3 save): free roam in Vice City as Lucia after ~54 s plus one 18 s scene, joined, bot
  body + tag, teleport to the bot 3.6 km away worked. Note: remote bodies use the **local** player's model (both
  players see the other as their own character) until the model is synced.

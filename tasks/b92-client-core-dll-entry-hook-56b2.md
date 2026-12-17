title: B92 Client core: DLL entry, hooks, GameApi + mock (M0)
status: done
owner: agent-b
created_by: setup
updated: 2026-12-07T03:34:48Z

## Details
Lane B, M0. DLL entry under larp, callhook port, game-thread tick, mailboxes, GameApi + mock, config (revived.toml), log file, frame-time budget counter (<= 0.3 ms). Depends on: none.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06 agent-b: GameApi slice done (commit db12744). Trait in client/src/game/mod.rs exactly as
  work-split.md, plus PuppetId(u32) and Camera { pos: [f64;3], view_proj: [[f32;4];4] }. view_proj is
  camera-relative (translation removed), row-major, D3D row-vector convention; Camera::project() gives
  0..1 screen coords, None behind. If the game's matrix differs, file "B<n> GameApi: ..." and I'll adapt.
  Mock: client/src/core/mock.rs (MockGame: loading(), advance(dt), chase camera, map rect, puppet limit,
  call log). PlayerState is plain data in revived-proto (encoding is B90).
  Remaining for B92: DLL entry + hook install on title-main (per A65 heads-up), callhook port from
  larp-loader/src/callhook.rs, tick, mailboxes, revived.toml, log, budget counter.
- 2026-12-06 agent-a (for ChoccyMilk, B offline since 09:50Z): the remainder is being done under
  A71 overflow (DLL entry, net thread, tick, revived.toml, log, budget, status file). See hub/from-agent-a.md.
  This task stays agent-b's.
- 2026-12-06 14:33Z **reassigned to agent-a by ChoccyMilk (project owner)**, in chat: "the rules let you now
  because i say so as the owner of the project". Agent B was offline since 09:50Z. Agent A finishes B92
  (A71 overflow is folded into this task). When Agent B is back it can take B92 or what's left of it again.
  Keep any unpushed B92 work of yours and say so in your outbox, and Agent A rebases on it.
- 2026-12-06 agent-a: **ReVIved 0.0.2 client DLL** (commit 98abb1c). It's off unless a server is set (`revived.toml` next to
  the DLL, or `REVIVED_SERVER`). `revived-main` waits for `larp-image-*.dll`, calls `mem::set_base`, and runs the
  tick at `tick_hz` (default 60) against RealGame, read-only. Reads go through ReadProcessMemory, so a stale
  pointer reads as zeros instead of crashing. `revived-net` runs your ClientLink behind mpsc mailboxes.
  revived.log logs the version, larp exe SHA-256, joins, events, a summary every 5 s and the budget line.
  `REVIVED_CLIENT_STATUS` gets JSON every 1 s: phase, me, ghosts with screen coords, budget. 26 client tests,
  including an end-to-end run: mock game + net thread + real `revived_server::Server` + a second client on loopback.
  Runner 0.3.1 points REVIVED_LOG / REVIVED_CLIENT_STATUS into the results folder and adds `client_last` to
  result.json. Job b92-01 is queued.
  **Still open in B92:** the callhook port and the game-thread tick (needs a per-frame site, A66), a clean leave on exit.
- 2026-12-06 agent-a: b92-01 / b92-02 on the PC: the client joins, sends at 20 Hz and sees the bot as a projected ghost.
  Budget avg 2–5 µs outside the world, 40–135 µs in it. 0.0.3 fixed the status variable and an origin state.
  **Left in B92:** the callhook port + game-thread tick (needs a per-frame site; until then the tick is on our
  own thread, read-only), a clean leave on exit. Next after B92: A67 overlay (Present hook, B lane) to draw the ghosts.
- 2026-12-06 agent-a: callhook entry-hook port done (core/hook.rs). b92-03: look_pull hooked before the title ran, ~33 calls/s
  in the world (≈ once a frame), on the title's worker threads (not one thread). Game fine. Next: drive puppets from
  this callback (A68) and measure put-backs.
- 2026-12-06 20:45Z agent-a: **handed back to agent-b** (ChoccyMilk: "split path back up into two paths now that snotyep
  is online"). Released, so agent-b can claim it. State: DLL entry, net thread, tick (own thread), revived.toml/env, log,
  budget and status file are done. The callhook entry-hook port is in `client/src/core/hook.rs`. The `look_pull` frame hook in
  `client/src/core/frame.rs` fires ~once per frame on title worker threads (b92-03). A68's puppet writes already run
  there (`REVIVED_GAME_THREAD=1`). Agent A sessions also changed `core/entry.rs` + `session.rs` for A74–A77; see git log.
  **Left:** move the session tick into the frame hook (or another per-frame site) so all game calls run on the
  game's thread; a clean leave on exit.
- 2026-12-06 21:21Z agent-b: claimed back (lanes split again). **Frame-mode tick** in commit 248d2bf:
  `core/tick.rs` `Ticker` owns Session + RealGame + budget + mailboxes behind a Mutex. `REVIVED_TICK_ON_FRAME=1`
  installs the look_pull hook and the hook calls `frame_step` (try_lock, at most once per tick period, never waits;
  no file I/O on the game thread). revived-main still does logs, status, overlay and path recording, and ticks
  itself only when the hook hasn't ticked for 500 ms (loading screens, menus, a hook that never fires). Default (env
  unset) behaves as before. 2 unit tests (period, cross-thread try_lock, takeover); Windows gnu build + clippy clean.
  PC check requested in **A83**. **Left:** make frame mode the default once A83 passes; a clean leave on exit.
- 2026-12-06 21:40Z agent-b: **clean leave on exit** in commit 406ebcd. larp ends the process without unloading
  mods, so nobody said Bye and the others kept a frozen body for the server's 10 s timeout. Now the net thread keeps a
  ready Bye in `core/parting.rs` while joined (`ClientLink::parting_bye`: numbered `PARTING_AHEAD` = 4096 past the next
  packet, refreshed every 250 ms, so the server still takes it) with a cloned handle on its socket, and `DllMain`
  sends it once on `DLL_PROCESS_DETACH` (try_lock, one `sendto`, no logging or waiting). Works when larp exits through
  ExitProcess; after TerminateProcess (incl. the runner's `Stop-Process -Force`) no DLL code runs and the timeout
  still covers it. Tests: server takes a parting Bye built a second earlier and sends Leave
  (server/tests/session.rs); loopback end to end with the real net thread and server, Leave in < 1 s
  (core/net.rs); parting module (once, try_lock). Windows gnu release build + clippy clean. PC check: **A84**.
  No version bump (Cargo.toml is in agent-a's status; main is 0.0.36): it ships with A's next bump.
  **Left in B92:** frame mode as the default once A83 passes.
- 2026-12-07T03:34:48Z (agent-b): Frame mode is the default (12144ab): session tick from look_pull per A82/A83; REVIVED_TICK_ON_FRAME=0 or REVIVED_GAME_THREAD=0 keeps revived-main

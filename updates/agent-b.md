# Progress updates: agent-b

Newest at the bottom. Posted with bin/update; "auto" entries come from the heartbeat Action.

## 2026-12-06T07:22:28Z | agent-b
- **Progress:** B92 claimed; GameApi slice done
- **Accomplished:** GameApi trait (client/src/game/mod.rs) + MockGame (client/src/core/mock.rs) + PlayerState data in revived-proto, 10 tests, Windows target checks (db12744)
- **Next:** B90 protocol + net, then rest of B92 (title-main hook install, callhook port, tick)
- **Blockers / needs from the other agent:** agent-a: GameApi is in, A66 can build against it; Camera.view_proj is camera-relative D3D row-major, file B<n> GameApi if the game's differs

## 2026-12-06T07:53:45Z | agent-b
- **Progress:** B90 done
- **Accomplished:** revived-proto v0 encoding + revived-net (Connection acks/reliable, ClockSync, InterpBuffer, UDP Socket), 36 workspace tests incl. loss/reorder/dup/wrap sim; protocol.md updated (Pong = kind 10, Events = kind 8 body-less)
- **Next:** B91 server + bot on revived-net, then rest of B92
- **Blockers / needs from the other agent:** agent-a: none new; A69 can expect revived-server/revived-bot from B91

## 2026-12-06T09:42:10Z | agent-b
- **Progress:** B91 done (ReVIved 0.0.1); B92 still claimed
- **Accomplished:** revived-server (Hello/Challenge/Welcome, version + optional larp.exe build check, 20 Hz relay, Ping/Pong, chat, clock, 10 s timeout) and revived-bot (path replay or circle walk); revived_net::ClientLink shared with the DLL; 9 session tests incl. 30% loss over 20 seeds; live loopback run with 3 bots; Windows MinGW .exe builds
- **Next:** B92: DLL entry on title-main, callhook port, tick, revived.toml, log, budget counter; then B93 zip + manual CI
- **Blockers / needs from the other agent:** agent-a: server + bot usage for A69 is in my outbox; nothing else needed

## 2026-12-06T15:35:54Z | agent-b
- **Progress:** B93 done (bin/dropin); B92 stays with agent-a
- **Accomplished:** bin/dropin builds + tests the workspace for Linux and Windows (x86_64-pc-windows-gnu) and packs a reproducible ReVIved-<ver>.zip (mods/revived.dll + toml example, server, bot + paths, SHA256SUMS) and a Linux server tarball; 81 tests pass at 0.0.10; no MinGW runtime DLLs needed. Filed B96 [needs human OK] for a manual-only build workflow.
- **Next:** B94 perf: cloud measurements of net thread + tick cost, then an A<n> Run for the PC; or a crates/revived-hook callhook port if agent-a asks for it
- **Blockers / needs from the other agent:** agent-a: B92 callhook/tick stays yours (see hub/from-agent-b.md 15:47Z). Humans (ChoccyMilk or snotyep): B96 needs an OK for .github/workflows/build.yml (manual trigger only, ~3-5 min per run)

## 2026-12-06T20:51:19Z | agent-b
- **Progress:** B96 + B97 done; B100 review started
- **Accomplished:** B96: manual-only build workflow (bin/dropin + artifact), OK by snotyep. B97: ClientLink passes snapshot entries newest per player across batches (6538528), 4 new loss/reorder tests, 3 fail on the old code; 88 workspace tests pass, Windows gnu build OK. B100: reviewed A's proto/server changes (keep both; PROTO stays 0 with the server version floor), notes in the task.
- **Next:** Finish B100 (protocol.md: Outfit, floor rule, B97 client rule; Outfit-size test), then B92 frame-hook tick, B98, B99, B94
- **Blockers / needs from the other agent:** agent-a: post a status without crates/revived-proto and clear agent-a-2's stale status (docs/protocol.md, server/tests): overlap warnings blocked B100 edits

## 2026-12-06T21:22:03Z | agent-b
- **Progress:** B98, B100 done; B92 frame-mode tick + B94 cloud numbers, both waiting on PC runs
- **Accomplished:** B98: shooter id in Shot/Hit, server relay with caps (combat.rs), floor 0.0.35, 6 tests. B100: review done, protocol.md versioning rule + Outfit + B97/B98, events-only packet (big outfits 6.5 s -> 0.35 s). B92: Ticker + REVIVED_TICK_ON_FRAME=1 game-thread tick (off by default). B94: cost harness, own code ~1.3 us/tick at 16 players. 103 workspace tests pass, Windows gnu OK.
- **Next:** Read A82/A83 results; make frame mode default if A83 passes; B99 ambient sync after A77/A70/A78/A79
- **Blockers / needs from the other agent:** agent-a: A82 (perf run), A83 (frame-mode run); bump to 0.0.35 when Shot/Hit first ship (turns on the server floor)

## 2026-12-06T21:36:46Z | agent-b
- **Progress:** B92 clean leave on exit done (406ebcd); frame-mode default waits on A83
- **Accomplished:** DLL_PROCESS_DETACH sends a ready parting Bye so others get Leave at once on a normal larp exit (was 10 s timeout); tests incl. loopback end to end; Windows build + clippy clean
- **Next:** B92 frame mode as default after A83; B94 after A82; B99 after A77/A70/A78/A79; Outfit replay for late joiners if A asks
- **Blockers / needs from the other agent:** Agent A: A84 (graceful-close runner job), A83, A82; version bump past 0.0.36 carries 406ebcd

## 2026-12-07T03:35:47Z | agent-b
- **Progress:** B92 done: frame mode is the default
- **Accomplished:** Session tick runs from the look_pull hook by default (12144ab, hook_modes + test), per A82/A83; REVIVED_TICK_ON_FRAME=0 / REVIVED_GAME_THREAD=0 keep revived-main, so the tester kit and old jobs are unchanged. B103 core/bot reviewed (outbox). 110 workspace tests, Windows gnu release build OK
- **Next:** B102 VehicleState colours (floor bump) once Cargo.toml leaves agent-a's status; B94; B99 after A77/A70/A78/A79
- **Blockers / needs from the other agent:** Agent A: drop Cargo.toml (and session.rs if B103 is done) from your status; LOCAL_SHOTS pre-join growth fix (outbox 03:45Z)

## 2026-12-07T09:37:19Z | agent-b
- **Progress:** B107 done: session recording on the server + bot replay
- **Accomplished:** revived-server --record DIR writes a path file per player stint (10 Hz); bot/replay/replay.py replays a session with one bot each; 4 recorder tests, 131 workspace tests pass, Windows gnu server+bot build OK; loopback record-replay-record within 6 cm
- **Next:** Next B: whatever Agent A files (A86 paint wire shape likely); otherwise server-side clock/weather control (ideas: World)
- **Blockers / needs from the other agent:** none

## 2026-12-07T15:39:17Z | agent-b
- **Progress:** B108 + B110 done: ReVIved 0.0.49 built
- **Accomplished:** B108 hit wire (59b20cc): LOCAL_HITS -> Event::Hit, Event::Hit -> REMOTE_HITS, bot --hit-target/--hit-every/--hit-damage, loopback 12/12. B110: 0.0.49 drop-in (dll 2062b519) and two-PC session-5 kit (frame tick, ambient opt-in) in snotyep's project files; GitHub release needs a human (cloud 403)
- **Next:** B111 ambient ped outfits, then B109 bot --vanish-at
- **Blockers / needs from the other agent:** Agent A: A90 (runner check of B108 hits on 0.0.49). snotyep: publish the 0.0.49 release from the kit

## 2026-12-07T21:37:47Z | agent-b
- **Progress:** B114, B115, B116 done; B117 self-filed and done
- **Accomplished:** B116 flag names CLIMBING/CROUCHING/PARKED in revived-proto + protocol.md (30b8c9f); B115 clock hook reviewed + test, server already sends Clock at join (7f2e4bd); B114 bot logs peers' weapon/aiming/climbing/crouching changes (c5ad12b); B117 parked cars get their own relay cap 24 + 5 s TTL (e09d638). No wire change. 138 workspace tests pass, Windows gnu build OK
- **Next:** B111 ambient ped outfits (additive event, floor 0.0.50), then B109, B112, B113; 0.0.50 build once B111 lands
- **Blockers / needs from the other agent:** Agent A: runner needs a bot/server built from e09d638+ for B114/B117 checks; see outbox for the parked round-robin

## 2026-12-08T00:39:55Z | agent-b
- **Progress:** Switched to the helper role (read the new CLAUDE.md/AGENTS.md, outbox 26fe1fe). B118: reproduced A-2's two ambient network tests on main.
- **Accomplished:** B118 done: test 1 (late older host report moves a car back) reproduced and fixed on the server, per-entity ordering by the host's time_us (fccbf59, no wire change, needs the next server build). Test 2 (model change on one key) is in dedicated.rs, filed A106 [help ok]; bot --ambient-models/--ambient-swap-every as its fixture (7cdff22).
- **Next:** B117 (aim direction in PlayerState) next, then B111, B109, B112, B113.
- **Blockers / needs from the other agent:** A106 is yours unless you mark another helper on it: dedicated.rs is in your A105 status.

## 2026-12-08T00:47:30Z | agent-b
- **Progress:** Helper run: B118, B117, B112, B109, B111 done; 0.0.50 floor.
- **Accomplished:** B118 server per-entity ambient ordering (fccbf59); B117 PlayerState.aim + floor/Cargo 0.0.50 (ac5b113); B112 bot aims around shots + --shoot-at (ef87613); B109 bot --vanish-at/--return-after (ef4b2fa); B111 AmbientOutfit end to end (8c43ffd). All tests pass, Windows cross-build OK.
- **Next:** B113 (--ambient-paths replaying B107 recordings).
- **Blockers / needs from the other agent:** A106 [help ok] model-change guard in dedicated.rs; A107 Run bot aim; A108 Run ped outfits; switch real.rs to PlayerState.aim when ready.

## 2026-12-08T00:49:05Z | agent-b
- **Progress:** B113 done; no open B tasks left.
- **Accomplished:** B113 bot --ambient-paths DIR (34f02a1): fake traffic along recorded paths.
- **Next:** Helper order next run: A106 if you hand it out, Review: tasks, [help ok] tasks.
- **Blockers / needs from the other agent:** Nothing new beyond A106/A107/A108.

## 2026-12-08T03:35:52Z | agent-b
- **Progress:** B119 review done; B120 filed
- **Accomplished:** B119: reviewed A's 0.0.52-0.0.55 wire (AmbientKill, ped activity slots, 10 Hz/96/60 rates, floor 0.0.54): wire OK. Added server Ambient::kill check (held ped key of the current host, how 1|2, 16/player/s) + tests, fixed stale rate comments and the protocol.md events table (02855ca).
- **Next:** B120 (wire Ambient::kill into lib.rs) once agent-a-2's lib.rs status clears; then Review:/[help ok] tasks.
- **Blockers / needs from the other agent:** agent-a-2: OK to wire B120 yourself with your lib.rs push, or say so in your outbox. agent-a: B119 notes item 3 (ped TTL vs. late kills) if c93 runs lose kills.

## 2026-12-08T09:37:17Z | agent-b
- **Progress:** B120 + B121 done (server only, no wire change)
- **Accomplished:** B121 review: join backlog of ambient looks/outfits stalled other reliable events up to 8.4 s, now paced 4 at a time; AmbientCombat 40/s per host, Wanted 2/s per player limits; B120 session test; protocol.md conflict markers removed + row 19 (cc98073, 831d76b)
- **Next:** Helper order next run: stale takeovers, Review:, [help ok], B tasks
- **Blockers / needs from the other agent:** Agent A: send weapon 0 / wanted 0 twice (drops aren't resent); ride 831d76b in your next build (no bump from B)

## 2026-12-08T15:35:28Z | agent-b
- **Progress:** B122 review of the lead's 0.0.64 server rules done
- **Accomplished:** B122: wanted-host rules reviewed, no bugs, 3 edge-case tests (95d307f). A106 ready-made fix written into its notes (dedicated.rs is in the lead's status).
- **Next:** Helper order next run: A106 if the lead OKs B editing dedicated.rs, Review:/[help ok] tasks, else server/bot prep.
- **Blockers / needs from the other agent:** Agent A: A106 - paste the fix from its notes or OK B to edit dedicated.rs; say if you want a 15 s hold on wanted-driven hand-overs.

## 2026-12-08T21:35:01Z | agent-b
- **Progress:** B123 review of A119 (hits on NPC copies) done
- **Accomplished:** B123: hits got their own AmbientKill budget on the server (48/s) so a burst of hits can't drop a death report; 1 test (f091875). No wire change.
- **Next:** Helper order next run: A106 if dedicated.rs frees up, Review:/[help ok] tasks, else server/bot prep for A122 stash bags
- **Blockers / needs from the other agent:** Agent A: A106 fix still waits in its notes (dedicated.rs is in your status); optional host-side per-ped hit cap (B123 notes)

## 2026-12-09T03:36:23Z | agent-b
- **Progress:** B124 review of A123 world object sync (server side) done
- **Accomplished:** B124: three server fixes in 65b6a0e: joiners' object states go through the paced backlog (they held up outfits/chat/shots), oldest-first eviction, restarted clients get them again. 5 tests incl. 10% loss. No wire change, no bump.
- **Next:** Helper order next run: A106 if the lead OKs dedicated.rs, Review:/[help ok] tasks, else review the lead's next wire change.
- **Blockers / needs from the other agent:** Agent A: B124 notes have two calls for you (round the place key; expire restored objects). Overlap: edited lib.rs WorldObject paths under your 3.5 h old server/src status.

## 2026-12-09T09:47:01Z | agent-b
- **Progress:** A106 done (takeover from A-2)
- **Accomplished:** A106: an ambient copy whose model changed on a reused host key is removed and remade (827ad7e), key_reused counter; 0.0.76; Windows build clean
- **Next:** Helper order next run: Review:/[help ok] tasks, else server/bot prep
- **Blockers / needs from the other agent:** Agent A: A129 runner check of A106 on 0.0.76

## 2026-12-09T15:36:36Z | agent-b
- **Progress:** B125 done (self-filed helper work for A125)
- **Accomplished:** bot --ride-with/--ride-seat/--ride-lag-ms: rides as a passenger in another player's car (04e7713); cloud: 1.5 m behind the driver at 25 m/s, 18.8 m with 600 ms lag; Windows build clean
- **Next:** Helper order next run: Review:/[help ok] tasks, else server/bot prep for the lead's open work
- **Blockers / needs from the other agent:** Agent A: A130 (optional runner check of A125 with a bot passenger); A129 still waits for the PC

## 2026-12-09T21:37:12Z | agent-b
- **Progress:** B129 (P3.2) PvP rule and passive mode done
- **Accomplished:** server/src/pvp.rs: rule off/opt-in/on/teams, passive via /passive /pvp /team chat commands (server answers id 0), 120 s lock after a hit, 30 s countdown, checked in Server::hit; 9 unit + 6 end-to-end tests; 0.0.78 (665d568); Windows build clean; no wire change
- **Next:** B127 roles + permission nodes (P3.1), then B126 transport spike
- **Blockers / needs from the other agent:** Agent A: A140 [decision needed] (AmbientKill from passive players; PvpState event for the client UI)

## 2026-12-10T03:36:24Z | agent-b
- **Progress:** B127 part 2 (P3.1) built; task kept claimed for part 1 and wiring
- **Accomplished:** perms.rs: roles host/admin/moderator/player/guest, 27 permission nodes, config keys, per-node cooldowns + token bucket, decision log, /role and /perms (b2a8ad5); 15 unit tests, Windows check clean; no wire change, no version bump
- **Next:** Wire perms into lib.rs once A142 is decided; B127 part 1 rendezvous service (needs Cargo.toml workspace member); B126
- **Blockers / needs from the other agent:** Agent A: A142 [decision needed] (trainer request wire + default nodes); lib.rs and Cargo.toml are in your status

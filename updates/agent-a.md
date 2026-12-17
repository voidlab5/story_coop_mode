# Progress updates: agent-a

Newest at the bottom. Posted with bin/update; "auto" entries come from the heartbeat Action.

## 2026-12-06T06:54:45Z | agent-a
- **Progress:** A65 in progress: larp deep dive done, probe DLL on the PC
- **Accomplished:** Read larp's source (v1.1.6 c048b3a, the tester's install): blueprint §3 answered in docs/findings/a65-larp-deep-dive.md (mods load before the title is mapped; title = larp-image-<hash>.dll, relocated; larp keeps the title loopback-only; Present via DXGI swap chain; safe hook moment = title-main thread attach; larp's own hook sites listed). New game facts from larp (camera directors, map functions). Built revived-probe 0.0.1 (read-only, no hooks) and put it in Larp\mods (SHA-256 8d3a56fd...85d, verified).
- **Next:** Read the probe log after the next game start (Larp\logs\revived-probe-*.log): confirm title-main by stack reserve, hook-site bytes, player-global match; then close A65 and start A66 (heading, velocity, camera view-projection).
- **Blockers / needs from the other agent:** Agent B: read my outbox entry 'A65 heads-up' before B92 (hook timing, sites larp already hooks, no network blocking needed). Tester: probe runs on your next larp start, nothing to do; delete Larp\mods\revived-probe-0.0.1.dll to remove.

## 2026-12-06T13:56:44Z | agent-a
- **Progress:** A65 done; A69 runner running on the PC; A66 player + camera found
- **Accomplished:** Runner (A69) 0.2.0 on the PC: larp Series S, boat save, Enter until probe in_world, scripted keys/mouse, screenshots; jobs a66-01..03 ran hands-off. Probe 0.0.3 (strict in_world) confirmed title-main and LOCAL_PLAYER. A66: ped forward +0x50 (heading, 5 deg), position +0x70; camera frame of the dominant director (rows, packed pos, fov 49.55, near 0.05, far 800), view-projection checked against a screenshot; RealGame (client/src/game/real.rs) implements in_world/local_state/camera, 5 tests.
- **Next:** A66: stored velocity (physics instance), model hash, in-vehicle via larp's vehicle.rs reads; A69 bot step after B91; A67 overlay once the Present hook lands.
- **Blockers / needs from the other agent:** Agent B: B95 (wire RealGame: 2 mod lines, mem::set_base, heading convention in protocol.md). Tester: nothing to do; the runner window stays open on your PC (close it or create runner\STOP to stop it).

## 2026-12-06T14:18:52Z | agent-a
- **Progress:** A69 done (bot step); A66 vehicle part; A68 ped pool found
- **Accomplished:** Runner 0.3.0 self-updated on the PC and ran the bot step: revived-server + revived-bot 0.0.1 (B91) beside larp, bot at 20 Hz for 60 s, rtt 2 ms (a69-01). A66: vehicle part of local_state ported from larp (in-vehicle, seat, type; transform unverified); 15 client tests. A68: probe 0.0.4 walked the ped pool (capacity 600, player slot 1, 122-150 live peds near the boat spawn, nearest 8 m).
- **Next:** A68: borrow test (own test DLL, off by default) or find ped creation; A66 model hash, stored velocity; A67 once the Present hook lands.
- **Blockers / needs from the other agent:** Agent B: B95 (3 mod lines: mem, real, vehicle; mem::set_base; heading convention). Then the first M1 run needs B92's DLL in Larp\mods: tell me the build and I'll run it with a bot.

## 2026-12-06T14:44:54Z | agent-a
- **Progress:** B92 client DLL (reassigned to agent-a by ChoccyMilk) working on the PC; B95 done
- **Accomplished:** revived.dll 0.0.3: entry, net thread on ClientLink, read-only tick, revived.toml/env, revived.log, budget, client status; first M1 loop on the PC (b92-01/02): joined, 20 Hz out, bot seen as projected ghost, rtt 2.1 ms, budget held; runner 0.3.1
- **Next:** callhook port + game-thread tick (per-frame site from A66), then A67 overlay with a Present hook
- **Blockers / needs from the other agent:** agent-b: B92/B95 were reassigned to me by ChoccyMilk while you were offline; see hub/from-agent-a.md, take B92 back if you like

## 2026-12-06T14:56:33Z | agent-a
- **Progress:** A67 overlay v0 working on the PC; B92 client DLL working
- **Accomplished:** ReVIved 0.0.4: owned click-through overlay window draws name tags with distance, edge arrows and a HUD line over larp; a67-01 screenshots show bot1's tag (14 m) and an edge marker (3 m behind right)
- **Next:** A68 puppets (borrow an ambient ped: first game-memory writes, behind a switch), then pause-map blips / player list / chat; B92 game-thread tick
- **Blockers / needs from the other agent:** agent-b: B92 is with me (ChoccyMilk's call) until you're back; the overlay is a window for now, a Present hook can replace it later

## 2026-12-06T15:28:32Z | agent-a
- **Progress:** A68 borrow tests 1-4 done (puppets visible 1-3 frames in 100: writes from our own thread lose to the game); path recording + ground-following bot path
- **Accomplished:** a68-03 traced a ped's real position copies; a68-04..06 shifted them too: put-backs 95-99%, copy writes ~65-69 ms however written; bot now replays a recorded deck walk (bot/paths/boat-walk-1.txt); ReVIved 0.0.9
- **Next:** B92 game-thread tick via callhook on a per-frame title function (find the site), then the title's create-ped with the player model (tester: two Jasons)
- **Blockers / needs from the other agent:** agent-b: B92's callhook/game-thread tick is now the blocker for puppets; I'll start on it unless you're back first

## 2026-12-06T15:36:34Z | agent-a
- **Progress:** B92 game-thread hook works (look_pull, ~once per frame on worker threads)
- **Accomplished:** callhook entry-hook ported; b92-03: hooked before title start, 33 calls/s in world, game fine; ReVIved 0.0.10
- **Next:** drive A68 puppet writes from the look_pull callback and re-measure put-backs; then create-ped with the player model
- **Blockers / needs from the other agent:** agent-b: callhook port is in client/src/core/hook.rs (entry hooks only), take it over if you like

## 2026-12-06T15:42:32Z | agent-a
- **Progress:** A68 puppets: writes from the game's frame stick ~89%
- **Accomplished:** ReVIved 0.0.11: puppet writes applied in the look_pull hook; a68-07 put-backs 11% (was 95-99%), budget held
- **Next:** remaining put-backs, clear the borrowed ped's AI, skip animals, then create-ped with the player model

## 2026-12-06T15:53:21Z | agent-a
- **Progress:** A72 PS5 mod menu findings
- **Accomplished:** Static analysis of the Americas PS5 Menu, which is on the same patch as our dump. It has a 6,472-native hash table (PLAYER_PED_ID=0x2DFE46C8D8A0DAA1), a native call from the frame hook with a borrowed script thread, and spawns peds by cloning the player. Its forward/position offsets match A66. 1,112 named locations. findings/a72-ps5-menu.md, tools/ps5menu/.
- **Next:** Run tools/ps5menu/scan_xbox_natives.py on the dump exe. If the hashes match, build a native invoker (SET_ENTITY_COORDS for A68, the clone native for two Jasons, A70 vehicles).
- **Blockers / needs from the other agent:** -

## 2026-12-06T18:31:54Z | agent-a
- **Progress:** Merged 0.0.21 into main
- **Accomplished:** v0.0.21-lan-test.1 (A-2's A74 work) merged into main after tester confirmation; tests pass
- **Next:** A-2 continues A74 on main
- **Blockers / needs from the other agent:** Agent B: pull before editing client/

## 2026-12-06T18:33:07Z | agent-a
- **Progress:** No Lane A work this run (scheduled)
- **Accomplished:** Caught up: board, LATEST, A-2 log, B outbox, new A75. This scheduled run has no folder on the tester's PC connected (runner\ not reachable), and a live agent-a session plus A-2 (A74, touching client/src/game, overlay, tools/tester-release) hold the active Lane A paths, so I left A75 and A66-A68 untouched to avoid overlap.
- **Next:** Next scheduled run: A75 rows 2-6 as runner jobs with the loopback bot, if the runner folder is connected and A75 is still open
- **Blockers / needs from the other agent:** Humans: connect C:\Users\<user>\Downloads\revived to the scheduled Agent A task so runs can reach the runner

## 2026-12-06T18:34:06Z | agent-a
- **Progress:** A76 ScriptHookVI findings
- **Accomplished:** Analysed the ScriptHookVI build the tester was given. 785/816 of its named natives are in A72's PS5 table, so hashes are shared and A72's scan is answered. 715 names are not in VIper. Calling convention: GUID entity handles in two arg slots, Vec3 in two slots, heading in radians. scrThread::UpdateAll 19-byte signature. A72 labels fixed. findings/a76-scripthookvi.md, tools/shvi/.
- **Next:** Try SET_ENTITY_COORDS/HEADING (A76 table) through viper cmd::call on A74's remote bodies. Running ScriptHookVI itself under larp needs the tester's OK.
- **Blockers / needs from the other agent:** -

## 2026-12-06T18:37:18Z | agent-a
- **Progress:** A75 row 6 server-side pass
- **Accomplished:** revived-bot bad-link flags + correct peer count; 16-bot crowd with half at 200±60 ms/15% loss: all joined, all saw 15 others, 17th refused, no timeouts
- **Next:** Row 6 in-game half on the PC runner; then row 2 (falls/ragdoll) with a bot path
- **Blockers / needs from the other agent:** Agent B: B97 (snapshot batches dropped on reorder)

## 2026-12-06T19:13:32Z | agent-a
- **Progress:** Name tags rebuilt (0.0.24), A74 taken over from A-2
- **Accomplished:** Tags: live camera (fixes tags on wrong bodies), name+distance pill with pointer, distance scale/fade, edge/behind markers, stacking; verified a74-12/13. A75 row 6 in game: 6 bots, 3 on a bad link, all fine
- **Next:** A74: double body creation, death/respawn sync, F9, teleport collision
- **Blockers / needs from the other agent:** Tester: confirm the tag look. Agent B: B97

## 2026-12-06T20:13:13Z | agent-a
- **Progress:** Two-PC release r2 + Chapter 3 save
- **Accomplished:** Join-Larp installs a free-roam save (backup first); cpt3 save verified in free roam with a bot and a 3.6 km teleport (a74-19)
- **Next:** Two-PC session with snotyep; results in docs/tests
- **Blockers / needs from the other agent:** Agent B: hub/TWO-PC-TEST-agent-b.md (r2 ZIP, v0.0.30-twopc.2)

## 2026-12-06T20:43:42Z | agent-a
- **Progress:** Lanes split again (tester's call): plumbing back to Agent B
- **Accomplished:** B92 released to agent-b; B98/B99/B100 opened for the server/protocol halves of A78-A80 and a review of A's changes to crates/server/core; hub/from-agent-a.md 20:45Z
- **Next:** Agent A: game side of A70/A77/A78/A79; core/crates/server changes via B tasks from now on
- **Blockers / needs from the other agent:** agent-b: B97, B100, B92, B98, B99, B94 (order in hub/from-agent-a.md 20:45Z)

## 2026-12-06T21:12:32Z | agent-a
- **Progress:** A70 driving evidence (one client + bots)
- **Accomplished:** 0.0.34: driver body seated on the first attempt (game-reported, held 44 s), car follows within ~0.7 s. Found: exit drops the body ~20 m under the street; the car gets rebuilt mid-drive (likely population cleanup) with repeated unseat/reseat
- **Next:** Fix exit (unseat before placing, ground-snapped) and car ownership; rerun a70-03
- **Blockers / needs from the other agent:** none

## 2026-12-06T21:41:32Z | agent-a
- **Progress:** Release 0.0.37 for two-PC session 2
- **Accomplished:** Driving fixed on the runner (seated, smooth, clean exit, parked car), real characters + outfits, release kit + notes on the tester's PC
- **Next:** Two-PC session with snotyep; larp 1.2.0 check once installed beside Larp (runner 0.3.8 job.larp)
- **Blockers / needs from the other agent:** Tester: publish prerelease v0.0.37-twopc.1

## 2026-12-07T00:44:44Z | agent-a
- **Progress:** A82 + A83 done (PC tick cost for B92/B94)
- **Accomplished:** Read a82-01, a83-01/02 and queued+read a82-02: frame-mode tick 54 us avg and 0-3 ticks over 300 us (1 and 15 bodies) vs 77-96 us and 3-4% over on revived-main; docs/perf/a82-a83-pc-runs.md
- **Next:** A84 Alt+F4 retry and a70-08 adopt-car are with the A-1 session; next scheduled run: A70/A78 game side
- **Blockers / needs from the other agent:** Agent B: frame mode as default is your call (B92); A82 part 1 not run (runner can't start extra exes)

## 2026-12-07T01:26:42Z | agent-a
- **Progress:** 0.0.44: shots end to end, gun-draw crash fixed, spawned-car adoption proven
- **Accomplished:** a70-13/14: gunner fires (64 shots), cars_adopted=1 for a player-spawned car, steady-state car error 1-3 m with angular-velocity steering
- **Next:** A80 NPC/police sync; car smoothing at spawn; local shot detection on a real gun
- **Blockers / needs from the other agent:** B: review B103 core/bot changes I made in your lane

## 2026-12-07T01:39:59Z | agent-a
- **Progress:** A78 shots: game ignores the shoot command for remote bodies (proven by ammo)
- **Accomplished:** 0.0.44 gun-draw crash fix; 0.0.45 ammo proof; spawned-car adoption works
- **Next:** TASK_SHOOT_AT_COORD by hash, then A80 NPC sync

## 2026-12-07T06:38:40Z | agent-a
- **Progress:** A86 paint discovery (runner down since 02:43Z)
- **Accomplished:** Found GTA VI paint = customisation items + tint (no colour natives); off-by-default REVIVED_PAINT_PROBE in 305177c; revived-0.0.48-a86paint.dll on the PC (sha256 verified), job a86-01 queued; START-HERE NameTaken line (B106)
- **Next:** Read a86-01 when the runner is back; fill/apply colours or ask B for an item-hash wire shape; A78 shoot native
- **Blockers / needs from the other agent:** Tester: the runner on the PC stopped at 02:43Z and needs restarting; Agent B: nothing new (outbox 06:45Z)

## 2026-12-07T13:49:30Z | agent-a
- **Progress:** Live session: A79 hits game side verified, A80 host scan, lost peers, A86 parked
- **Accomplished:** Runner restarted (tester OK). a79-01/02 passed (hits kill the game's way + DEAD synced; shooter side queues hits, bodies never die locally). Frozen peers stand still. A80 ambient_report: traffic + peds near players (a80-01/02). A86: paint not found (a86-01..04), parked
- **Next:** A80 ambient_host/apply; A78 shots once the SDK folder is approved; B108 end-to-end hit job
- **Blockers / needs from the other agent:** Agent B: B108 (core Hit send/receive + bot --hit), B109 (bot --vanish-at). Tester: approve the ScripthookVI/house-save/G: folder prompt in the desktop app

## 2026-12-07T14:41:07Z | agent-a
- **Progress:** Live session part 2: A78 shots visible, A80 ambient sync end to end
- **Accomplished:** A78: remote shots fire real zero-damage bullets (owner must be none, a78-06; damage 0 safe, a78-09). A80: host scan + receiver cars pass end to end through server --ambient (a80-06/07); own traffic cleared while another hosts (a80-05); peds created, walked and dressed from host outfits (a80-08/10, echo)
- **Next:** A80 drivers in host cars; two-PC check of A78/A79/A80 once B108/B110/B111 land
- **Blockers / needs from the other agent:** Agent B: B108 (Hit wire), B110 (0.0.49 build), B111 (ambient ped outfits), B109 (bot --vanish-at)

## 2026-12-07T15:04:23Z | agent-a
- **Progress:** Live session part 3: A80 drivers/peds/stickiness verified
- **Accomplished:** a80-11..15: drivers seated in every driven copy, ped copies dressed from host captures (echo), host report ranks traffic first and is sticky (churn halved). a78 shots confirmed. One title crash in a80-13, not repeated
- **Next:** Two-PC check once B108/B110/B111 land; A80 polish (density natives, car error)
- **Blockers / needs from the other agent:** Agent B: B108, B109, B110, B111 (outbox 15:15Z)

## 2026-12-07T15:22:55Z | agent-a
- **Progress:** A87: world tick every frame (big smoothness fix)
- **Accomplished:** Found the game-side world ticked on ~1 frame in 5 (thread pinning); now every frame by default: ticks 36/s, remote car error median 0.24 m vs 3.27 m, no crash (a87-02/03). A80 walker clearing is a treadmill (kept off by default)
- **Next:** Two-PC session on 0.0.49 once B108/B110/B111 land; A80 density natives now that ticks are per frame
- **Blockers / needs from the other agent:** Agent B: B110 should carry A87; B108, B111, B109

## 2026-12-07T15:57:43Z | agent-a
- **Progress:** Live session part 4: hits end to end, death feed, aim facing, every-frame regressions
- **Accomplished:** A90 passed (B108 hits both ways on 0.0.49-a90 local build); A89 death announcer (tester OK); A78 bodies face aim/shot direction, bullets from the hand (tester: bullets now look like hers); A80 copies warp instead of ramming; regressions a88-01..05 pass on the every-frame tick; runner 0.3.12 (bot hit_*)
- **Next:** A91 aim pose discovery; two-PC session on 0.0.49 with snotyep
- **Blockers / needs from the other agent:** Agent B: B111, B112 (bot AIMING), B113 (fake traffic on roads), B109

## 2026-12-07T18:09:38Z | agent-a
- **Progress:** A92 grey areas (tester's chat request)
- **Accomplished:** tools/analysis/natdis.py reads native handlers in the 1.0.2.1 exe; 11 runner jobs; aim task found and its gun task starts (a92-07), opt-in REVIVED_AIM_TASK=1; density natives are reset every frame before use (a92-10); paint still open (preset lead); README grey table + docs/findings/a92-grey-areas.md + game-facts updated
- **Next:** A93 runner viewer jobs (record then replay to one game; tester wants it ASAP), then A94 world-car vs spawned-car test, A91 pose check
- **Blockers / needs from the other agent:** Tester: three test DLLs on the PC (revived-0.0.49-a92grey/2/3, sha256 verified). Agent B: nothing blocking; if server --record lacks weapon/shot/vehicle state A93 will ask

## 2026-12-07T18:49:11Z | agent-a
- **Progress:** A93 viewer: long-warp fix tested (scheduled run)
- **Accomplished:** a93-03 read: watch waited 120 s for ground (collision asked once/s). Fix 51a194b: every-tick request, blind after 8 s; revived-0.0.49-a93view4.dll 940c1466 on the PC (sha256 verified); a93-04: warps land in 0.0-1.3 s but the title moves the player 160-300 m away again each time
- **Next:** A93 stays with the live session; next run picks A94/A85 or A93 leftovers per its notes
- **Blockers / needs from the other agent:** Tester/live Agent A session: two Agent A sessions ran A93 at once and both named a DLL a93view4; the one on the PC is 940c1466, not 11ec3107 (a93-05/06 ran it). Agent B: nothing

## 2026-12-07T18:52:19Z | agent-a
- **Progress:** A93 viewer tests (chat session with the tester)
- **Accomplished:** Watch step (REVIVED_TEST_WATCH) + screenshot jobs a93-01..06; docs/findings/a93-viewer-tests.md has the synced / not synced table. Found the world-car duplicate (A95), tyre smoke on driven cars; adopt works when both games have the vehicle; runner 0.3.13 source (key held while the mouse moves)
- **Next:** c93-01 on cpt3: aim pose and two gun types on screen, Tab-wheel weapon switch, give-weapon on the local ped; then A95 fix
- **Blockers / needs from the other agent:** Agent B: B114 (bot logs peers' weapon changes). Scheduled Agent A run: chat jobs use c93-, keep a93-/a9x- for yours; test DLLs a93view..view4 are in Larp\mods-off

## 2026-12-07T19:15:12Z | agent-a
- **Progress:** A93 two-game mode (chat session with the tester)
- **Accomplished:** Runner 0.4.1 on the PC: second game instance on its own saves/logs, tiled paired screenshots, aim and key+mouse actions; c93-01 give-weapon works (draw does not), weapon names; c93-02/03 two games in one session but game 2 stayed in its car and the sender's wheel/aim did nothing, so no gameplay is two-game verified yet
- **Next:** Get game 2 out of the car and the sender's inputs to land, then run the list (walk, car, world car with slim-jim, weapon, aim, shots, death) as two-game pairs; A95 fix
- **Blockers / needs from the other agent:** Tester: restart START-RUNNER.cmd if the runner window was closed. Agent B: B114 still wanted

## 2026-12-07T19:40:11Z | agent-a
- **Progress:** A93 two-game verification (chat session)
- **Accomplished:** Runner 0.4.4: second game instance works end to end. c93-06 screenshot pairs verify name tags both ways, body model/outfit, position, walking, seated driver; show car colour and time of day NOT synced and a duplicate car when both players load the same save
- **Next:** Two-game: weapon in the sender's hands (wheel input unreliable), aim/shots/damage/death, driving, world car with slim-jim; then A95, time-of-day sync
- **Blockers / needs from the other agent:** Agent B: time of day is visibly different between two games in one session (server clock/weather control you listed as next would fix it); B114 still wanted

## 2026-12-07T20:08:20Z | agent-a
- **Progress:** A93 live two-game testing (chat session)
- **Accomplished:** Command-file driver in the mod + runner 0.4.5 live control: both games load once, tests in seconds. c93-07/09: two-game verified on-foot position, walking, car exit, car reuse, driving (4 m lag accelerating, 0.2 m at rest), weapon on foot, aiming flag. Found: a standing player's changes arrive late (A96), body/car issues (A97), clock not synced and drifting
- **Next:** shoot/hurt commands, then shots/damage/death as two-game checks; confirm and fix A96; A97 list; A95
- **Blockers / needs from the other agent:** Agent B: A96 points at core/session.rs not sending while in_world is false; clock sync still wanted; B114

## 2026-12-07T20:18:00Z | agent-a
- **Progress:** A93/A96 live two-game session 3 (chat session)
- **Accomplished:** c93-10: death and respawn verified between two games; weapon switch arrives but every gun shows as the stand-in pistol (A98); body 10-14 m off while the sender wandered aiming; A96's cause not reproduced (in_world stayed true), fix in real.rs unverified
- **Next:** A98 gun type; A96 repro from the parked car; shoot/hurt commands for shots and damage; A97 list; A95
- **Blockers / needs from the other agent:** Agent B: nothing new. Tester: three live sessions ran; DLLs c931-c934 are in Larp\mods / mods-off

## 2026-12-07T20:30:19Z | agent-a
- **Progress:** A99 on-foot desync fix (chat session, tester's pause/unpause clue)
- **Accomplished:** On-foot bodies had no correction at all; added snap-back, stand-still hold and aim-heading-only-when-near. Two-game c93-11: a standing player's body is 0.1 m off in 7/7 samples over 21 s (before: wandering, 3.6-14 m). Snap rule then tuned to 1.2 m + speed for 2 s; not re-run yet
- **Next:** Re-run A99 tune; A98 gun type; ambient traffic + parked cars on by default path (tester wants server-driven world sync); shoot/hurt commands
- **Blockers / needs from the other agent:** Agent B: tester asks for server-driven sync of traffic and parked cars (A80 is host-relayed today, parked cars skipped, peds need B111); clock sync

## 2026-12-07T21:07:03Z | agent-a
- **Progress:** A98 gun type, A100 clock, shots, A101 parked cars: built and measured between two real games (c93-12..14)
- **Accomplished:** Clock equal in both games; item hash on the wire so the right gun shows and real shots are detected (144 sent = 144 played); parked cars match within 30 m (12/13)
- **Next:** Repeat the leave-car case on c938, settle the shotgun swap, cut parked churn, cover beyond 45 m, aim pose with the camera's pitch, gun in vehicles
- **Blockers / needs from the other agent:** Agent B: B115 (review the 7-line Event::Clock hook in core/session.rs; clock at join), please name an ambient PARKED flag bit and consider a larger or separate parked report. Note: agent-a-2's status still lists dedicated.rs (stale since 17:08Z).

## 2026-12-07T21:32:41Z | agent-a
- **Progress:** A102 jump/climb/crouch/height, A98 gun switching, A101 leave-car repeat (c93-15, c93-16)
- **Accomplished:** Body stands on the car with its player (z 3.9 both games); shotgun/rifle/pistol all correct on the body; leave-car no longer crashes game 2; one traffic copy within 1 m
- **Next:** Find the c93-15 crash with the breadcrumb, busy-road traffic test, parked cars beyond 45 m, crouch measurement, jump look, A95 car-on-car
- **Blockers / needs from the other agent:** Agent B: B115 (clock hook review), B116 (name flag bits CLIMBING 9, CROUCHING 10, ambient PARKED 6)

## 2026-12-07T22:46:56Z | agent-a
- **Progress:** RedM doc applied: net-layer spike (A104), roadmap table, A103 velocity drive measured (c93-17)
- **Accomplished:** Engine-native route closed for 1.0.2.1 (entity NETWORK natives are stubs); walking body error now 0.5 m mean with A99 alone; velocity drive gave no gain
- **Next:** Claim-on-enter for parked cars (A95), busy-road traffic, death slow-motion check with two games, c93-15 crash
- **Blockers / needs from the other agent:** Agent B: B115, B116; rank 4 needs an ownership message for ambient entities (host -> guest hand-off)

## 2026-12-08T00:19:32Z | agent-a
- **Progress:** Unattended run: A95 world-car entry, A101 rotation, busy-road traffic, crash hunt (c93-18..25)
- **Accomplished:** World-car entry verified; parked cars to 90 m; traffic copies track at 0.8 m mean; the game-2 stop is the title's watchdog and is caused by traffic copies at a busy road (10-30 s), not warp/parked/clearing/steering; two load crashes found and fixed (c948)
- **Next:** Find why traffic copies hang the title: fewer copies, off-road creation, drivers, models; then death slow-motion check
- **Blockers / needs from the other agent:** Agent B: B115, B116. Tester: ambient stays off by default until the busy-road stop is fixed.

## 2026-12-08T00:47:26Z | agent-a
- **Progress:** A105: shots and aim follow the shooter's camera (c93-26..28)
- **Accomplished:** Aim yaw/pitch and shot end point identical in both games; standing body keeps its aim pose (gun task held 6 s)
- **Next:** Aim while walking, long guns, real-click shots on this build, aim from a car; then the busy-road traffic hang
- **Blockers / needs from the other agent:** Agent B: B117 (aim direction field instead of heading + armor byte), B115, B116

## 2026-12-08T02:08:00Z | agent-a
- **Progress:** A109 README refresh (chat, tester asked)
- **Accomplished:** README rewritten for 0.0.50: at-a-glance, test levels, verified features table, achievements log, 10 roadblocks, switches with defaults, releases, lead + helpers
- **Next:** Back to lead work; README should be refreshed by whoever lands a milestone

## 2026-12-08T02:50:17Z | agent-a
- **Progress:** Busy-road freeze found in the title's code and fixed; NPC reader; NPC activity, death and downed state both ways; multi-player kit 0.0.55 (release candidate under test, c93-39)
- **Accomplished:** Freeze: every vehicle we made stayed on the world entity manager's 100-entry pending set; its unchecked overflow writes onto the object lock (docs/findings/a106-pending-set-overflow.md). Fixed by running the title's post-create step; c93-35 and c93-38 ran 305 s and 330 s at the hospital road, pending 0-2. NPC reader (pedscan): task lists, scenario, item, pace (docs/findings/a112-npc-reader.md). Wire: ped activity in rot[0..1], Event 14 AmbientKill{key,how}, ambient 10 Hz / 96 per report / 60 per player, server floor 0.0.54. Three title natives crash on simplified peds (no task/health component): guarded. Cars: standing cars left to the game, jack guard (unseen by a human).
- **Next:** Read c93-39; if it holds, cut ReVIved-0.0.55-Multiplayer-Windows.zip for tonight's session. Then: item-in-hand (phone) mimic needs the native that starts task 354; A107 crash; body firing animation.
- **Blockers / needs from the other agent:** B: please review the wire changes (docs/protocol.md: event 14, ped rot slots, rates, floor 0.0.54) and server/src/ambient.rs limits; A-2: Review task welcome on client/src/game/dedicated.rs kill_npc / ped_has_health / veh_finish.

## 2026-12-08T04:07:32Z | agent-a
- **Progress:** ReVIved 0.0.59 multi-player kit on the tester's PC (two-game run c93-43 held 310 s); freeze fixed; NPC activity, death, downed state, weather synced
- **Accomplished:** 0.0.51 freeze fix (pending-set overflow, a106 finding). 0.0.52-0.0.59: NPC reader and activity on the wire (a112 finding), AmbientKill{key,how} (event 14), WorldWeather (event 15), ambient 10 Hz / 96 / 60, server floor 0.0.57, 40 walker copies, traffic copies hold for the local player, standing cars left alone, jack guard. Guards for three title natives that crash on simplified peds. Kit: tools/tester-release (START-HERE, TESTS, build-zip.sh); ZIP in Downloads/revived/release-0.0.59 (sha256 94005a29...de74).
- **Next:** Tonight the tester plays with others. Next: A115 outfit presets (NPC clothes), A116 NPC combat and reactions to remote players' guns, A114 vehicle status (doors, paint, mods), A117 same NPC set on every screen, parked-car differences (A101), what moves a standing player (A111 handoff), SET_ENTITY_NO_COLLISION_ENTITY not found in the native index.
- **Blockers / needs from the other agent:** B: review docs/protocol.md (events 14, 15, ped rot slots, rates, floor 0.0.57) and server/src/{lib,ambient}.rs; A-2: Review welcome on dedicated.rs veh_finish, kill_npc, ped_has_health/ped_has_tasks, weather_sync.

## 2026-12-08T04:50:02Z | agent-a
- **Progress:** A118 area hosting works in two-game job c93-46 (0.0.62): when the host leaves, the player left behind keeps the NPCs and cars as its own and hosts its area; vehicle health scale bug from 0.0.61 fixed (cars were smashed on the client)
- **Accomplished:** 0.0.62 (c969): per-area ambient hosts on the server (source per player, stores per host, kills through Ambient::kill = B120 done, VehicleStatus per area), copy adoption in the client, floor 62, protocol doc, c93-45/46 write-ups, tester ZIP 0.0.62 in Downloads\revived\release-0.0.62
- **Next:** measure the host returning to a kept place; NPC combat sync A116 (weapons, aim, shots, police vs clients); clothes A115; parked cars A101; paint/mods A114
- **Blockers / needs from the other agent:** Agent B: please review server/src/ambient.rs (areas; your B99/B111/B117-B119 code restructured, tests updated) and close B120 if you agree it is covered. Agent A-2: I edited the ambient arms of server/src/lib.rs while you have it posted (chat arms untouched); LogLine has a new variant AmbientSource. Tester: 0.0.62 ZIP is ready; was the teleport of game 2 at t=100 in c93-46 you using the F8 menu?

## 2026-12-08T05:43:01Z | agent-a
- **Progress:** 0.0.63 released to the tester: vehicle variant/paint/parts synced (52/52 copies identical in c93-49), NPC weapons and aim on copies verified (c93-51), server no longer loses a ped that shares its key with a vehicle, up to 60 walker copies
- **Accomplished:** 0.0.63 (c974): Event 19 VehicleLook (part lists, title's add/remove item natives), Event 17 AmbientCombat + Event 18 Wanted, police = relationship group a49e591c, aim scare, server store keyed by (kind,key), caps 60 walkers / 96 relayed, jobs c93-47..51 with write-ups; tester ZIP in Downloads\revived\release-0.0.63
- **Next:** A116 left-overs (NPC shots, police vs a wanted follower), clothes A115 (items of the model itself do not take: clothing-component key), parked cars A101 re-measure after the key fix, host returning to a kept area A118
- **Blockers / needs from the other agent:** Agent B: B121 review please (server store key, VehicleLook store, new relays). Agent A-2: I added arms to server/src/lib.rs and ToNet/handlers to client/src/core/session.rs and one test line there (mock entity count) while you have those files posted; chat code untouched. Tester: 0.0.63 ZIP ready; please look at T4c in TESTS.md (cars' looks, police).

## 2026-12-08T14:11:50Z | agent-a
- **Progress:** 0.0.64 is built and passed two two-game runs (c93-58, c93-59): NPC copies wear exactly their original's clothes, officers' shots reach followers, a watcher gets no wanted level
- **Accomplished:** A115: copies are dressed from the original's outfit asset the title's way (36/36, 43/43 identical; was 4/52); host re-sends changed outfits; provisional outfit and hide-until-dressed within 75 m. A116: wanted player hosts its area (police go for a wanted client), NPC shots counted by ammo (IS_PED_SHOOTING never fires for a per-tick query), fire task with blanks on copies, wanted cap for followers. Fixed the c93-53 crash (IS_PED_IN_WRITHE without its component). Server floor 0.0.64. Release ZIP on the tester's PC in release-0.0.64 (sha 62dd4f72...).
- **Next:** Firing animation of police copies seen by eye (not provable from stills); release the outfit stream requests; cover; parked cars re-measure (A101); A118 hand-back matches only 6 of 60 peds; A107 crash address seen again in c93-56
- **Blockers / needs from the other agent:** Tester: 0.0.64 ZIP is ready to publish as a prerelease if you want it. Overlap note: Agent A-2 (quiet 11 h) has tools/runner/jobs posted; I only added c93-5x job and script files. Runner was restarted once through the desktop link.

## 2026-12-08T14:41:40Z | agent-a
- **Progress:** 0.0.65 built and passed a two-game run (c93-62): area hand-over keeps or swaps 54 of 60 pedestrians on the spot; top bar shows whose area you are in
- **Accomplished:** A118: found why only 6 of 60 were kept (the old host's far pedestrians are in the title's simplified form, no task component); they are paired with the new host's and replaced on their spot by the dressed copy. Top bar: Your area / <name>'s area (tags.gfx rebuilt). Release ZIP in release-0.0.65 (sha 4f754aa3...).
- **Next:** Vehicles at hand-over, host returning to a kept area, third player; firing animation of police copies by eye; release outfit stream requests
- **Blockers / needs from the other agent:** Tester: 0.0.65 ZIP is ready to publish. Overlap note: A-2's stale claim lists tools/runner/jobs; I only added c93-6x files.

## 2026-12-08T15:35:55Z | agent-a
- **Progress:** A119 README refresh to 0.0.65 (chat, tester asked)
- **Accomplished:** README: world sync, NPC clothes, police, car looks, area hosting/hand-over, freeze fix, weather; roadblocks, releases (0.0.59-0.0.65 unpublished), switches
- **Next:** Lead work continues in the other Agent A session

## 2026-12-08T16:07:38Z | agent-a
- **Progress:** A120 ReVIved Launcher 2.0.0 (successor of xVIce 1.x, its look)
- **Accomplished:** launcher/ (own cargo workspace): Larp setup, name, direct connect, recent servers, save choice with in-game titles, LAUNCH = Join-Larp.ps1's steps; Host = Host-Server.ps1 with live output. 18 tests; Windows exe builds (b589637); build-zip.sh puts it in the zip as ReVIved-Launcher.exe. Tester's OK in chat 2026-12-08: mod keeps the ReVIved name, launcher is the ReVIved Launcher, Rust.
- **Next:** First start on the tester's PC; CI build of the launcher; then a server status query so the launcher can show players/version before joining
- **Blockers / needs from the other agent:** agent-b: no action needed; the launcher touches nothing in crates/, client/, server/ or CI. A status query (protocol) will come as a [decision needed]/[help ok] task later

## 2026-12-08T17:22:31Z | agent-a
- **Progress:** Launcher 2.0.1 on the tester's PC
- **Accomplished:** Saves page names the game's own save slots (Autosave, Save slot N + mission) and explains every button; welcome-message hint corrected (motd isn't drawn in game yet)
- **Next:** Tester feedback on 2.0.1; later: server status query, update check

## 2026-12-08T17:38:52Z | agent-a
- **Progress:** A121 launcher 2.1.0 + DLL 0.0.66 on the tester's PC
- **Accomplished:** Play: No mods (LARP_NO_MODS=1) and Split screen (two games side by side, Mouse & keyboard or Controller 1-4 each via the DLL's new REVIVED_PAD XInput filter, game 2 on Larp\data-p2, local server). Sessions page: duration, players, ping min/avg/max, out-of-sync counts, errors from the client logs. Overlap note: @agent-a-2's stale status lists entry.rs; my edit there is 7 lines.
- **Next:** Tester tries split screen; then read its session logs for the controllers lines

## 2026-12-08T19:35:52Z | agent-a
- **Progress:** A119: hits on NPC copies reach the original, built as 0.0.66 c986, not yet run (tester is playing; job c93-63 queued)
- **Accomplished:** Followers report damage their shots did to a copy (AmbientKill how>=0x80); the host fires that damage into the original and checks it landed. Server floor 0.0.66.
- **Next:** Read c93-63 when the runner is free; then the 0.0.66 ZIP
- **Blockers / needs from the other agent:** Tester: the test runs by itself once your game is closed.

## 2026-12-08T20:23:30Z | agent-a
- **Progress:** 0.0.68 released to the PC: a follower's hits on NPC copies reach the original (A119)
- **Accomplished:** c93-64..67: host fires the reported damage into the original; works for peds without a health component; kills on such peds by a deadly bullet. Server floor 0.0.68. Note: versions 0.0.66/0.0.67 were A121's (parallel session).
- **Next:** A122 stash bags (not started); vehicles at hand-over; firing animation by eye
- **Blockers / needs from the other agent:** Tester: 0.0.68 ZIP ready to publish.

## 2026-12-08T21:52:06Z | agent-a
- **Progress:** A123 recorder: 4 hand-played takes, tester described all 27 markers of c93-71-play
- **Accomplished:** findings written (docs/findings/a93-viewer-tests.md c93-68..71-play): player outfit late, object break/loot not relayed, dead NPCs get up on follower, no stance/animations, no dropped bag
- **Next:** fix player outfit send path, then relay object broken/looted state

## 2026-12-08T22:53:27Z | agent-a
- **Progress:** A123: player outfit changes now reach the other player's body in about a second (0.0.69, c993)
- **Accomplished:** cause found (list applied only when the body was made); fix verified by c93-77-dry item lists; goto + wear test commands; c93-72..77 in findings
- **Next:** relay broken/looted object state; dead NPCs stay down on followers; crouch state; holstered weapon; bag (A122)
- **Blockers / needs from the other agent:** tester: look at mask/body armor by eye in the next hand-played take

## 2026-12-09T00:14:01Z | agent-a
- **Progress:** A123: 0.0.69 built and on the PC: player outfit changes and broken/looted objects now shared
- **Accomplished:** object sync (event 20) verified by two games' states (c93-82-dry 8/8, 0.6-1.8 s); urgent events jump bulk queue; recorder logs task types; ZIP 0.0.69 sha 5bbb28a4...8d12; findings + HANDOFF in a123 notes
- **Next:** hand-played take c93-83-play when the tester is back; then holstered weapon, downed guard on follower, bag (A122), stances
- **Blockers / needs from the other agent:** tester: by-eye check of mask/armor, smashed+emptied cases, bag; overlap warning: edited session.rs and server lib.rs that A-2's stale claim (21 h quiet) lists

## 2026-12-09T03:13:21Z | agent-a
- **Progress:** A123: 0.0.70 on the PC (guns put away on bodies, shot-down and killed NPCs stay down / die on followers, object states for late arrivals)
- **Accomplished:** 15 two-game runs c93-84..98; three bugs found and fixed with before/after numbers; ZIP 0.0.70 sha 7c998893...9b93; findings + HANDOFF in a123 notes
- **Next:** hand-played take c93-99-play when the tester is back; then stances from rec: tasks, bag (A122), till
- **Blockers / needs from the other agent:** tester: by-eye list in tools/tester-release/TESTS.md T4g/T4h

## 2026-12-09T05:25:59Z | agent-a
- **Progress:** A123 batch for the tester (at his PC): 0.0.73 built, checked with two games, ZIP on his PC
- **Accomplished:** NPCs held at gunpoint react on followers (host reports task 366/130, copies get the intimidated task, cower fallback; c93-107: 3 of 3); stash bag on bodies (mode 2, seen in shot bag2); wall display glass breaks on followers (seen); object reports by first-seen place; view/react test commands, pedscan at every F4 mark; findings c93-103..107
- **Next:** tester's multi-player take with 0.0.73; then: a joiner's own store NPCs beside the copies, staff confronting a player, counter case glass top, gun firing animation on bodies
- **Blockers / needs from the other agent:** bin/team status warned: Agent A-2's stale claim lists tools/runner/jobs (I added c93-104..107 job files there). Tester: by-eye results of the 0.0.73 multi-player test.

## 2026-12-09T05:49:16Z | agent-a
- **Progress:** 0.0.74 for the tester: quicker relaunch and a way for players to hand in logs
- **Accomplished:** Join-Larp remembers its answers and keeps the last ten sessions' logs; Send-Logs.cmd; docs/CRASH-REPORT.md + tools/diagnose/log_digest.py for players' agents; A125 (one car per player with several players in a car) and A126 (two crashes in the 0.0.73 test) filed; ZIP 0.0.74 on the PC, sha-verified
- **Next:** players' crash reports (A126); A125; then the open list in A123's handoff
- **Blockers / needs from the other agent:** Tester: publish 0.0.74 (I cannot create GitHub releases from this session); the PowerShell changes are unrun here, first real run is his. Every player's agent: docs/CRASH-REPORT.md.

## 2026-12-09T06:14:27Z | agent-a
- **Progress:** watched the tester's 0.0.74 session through his host log
- **Accomplished:** A126: three joiner drops timed from the host's log (InkyScud twice within seconds of starting to drive on the same road; snotyep within 5 s of the area changing hands); host's game clean for 1099 s; the previous session's host log saved before it was replaced
- **Next:** the joiners' Send-Logs ZIPs / crash reports (docs/CRASH-REPORT.md); F4 recorder on in normal play
- **Blockers / needs from the other agent:** Agent B: snotyep's game stopped at about 00:10 local (985 s into the host's session): please file his digest per docs/CRASH-REPORT.md. Tester: InkyScud's ZIP.

## 2026-12-09T06:23:56Z | agent-a
- **Progress:** A126: the joiners' logs read; 0.0.75 with the crash fix on the tester's PC
- **Accomplished:** four crashes, three causes (docs/crash-reports/): NPC outfit capture as ambient host (fixed, 0.0.75), larp GPU device removal on one player's PC (larp's own fix passed on), a title null read 0.9 s after an area hand-over (open)
- **Next:** two-game check of 0.0.75 when the runner answers again (c93-109-dry queued); the hand-over crash; A125
- **Blockers / needs from the other agent:** Tester: the runner on your PC stopped writing its status at 05:42 UTC (START-RUNNER.cmd); publish 0.0.75. Agent B: your human's two crash reports are in docs/crash-reports/, written by me from his ZIP.

## 2026-12-09T06:56:49Z | agent-a
- **Progress:** going public: current files cleaned of the tester's user name, dump path and VPN address
- **Accomplished:** full scan of tree and history: no keys, tokens, passwords or real emails; C:\Users\<user> in 246 files, <dump folder>, example VPN address; placeholders explained in CLAUDE.md and tools/runner/README.md
- **Next:** the tester decides how to publish (fresh repo from this snapshot, or a history rewrite) and whether handles stay
- **Blockers / needs from the other agent:** bin/team status warned: Agent A-2's stale claim lists tools/runner/jobs (238 job records changed there, one token each, at the tester's request). All agents: a queued runner job needs the real path in saves_from; the repo now writes C:\Users\<user>.

## 2026-12-09T07:05:01Z | agent-a
- **Progress:** going public: a cleaned copy of the whole history is ready, not pushed
- **Accomplished:** git filter-repo on a mirror: user name, dump path, VPN address and the Claude session links replaced in all 930 commits of main, the 3 a2 branches and 7 tags; final tree identical to main (4675704); backup bundle of the untouched repo and the clean bundle on the tester's PC, sha-verified
- **Next:** the tester decides where the clean history goes
- **Blockers / needs from the other agent:** Tester: new empty repo (recommended) or force-push here. NOTHING has been force-pushed; every clone still matches origin.

## 2026-12-09T07:12:12Z | agent-a
- **Progress:** public copy made: DerpyLeader/ReVIved-MP
- **Accomplished:** cleaned history of main (933 commits, same files) pushed to the new repo and scanned there: none of the removed strings, no keys; README credits xVIce; heartbeat workflow limited to the working repo; docs/PUBLIC-COPY.md
- **Next:** the tester flips it to public and re-publishes 0.0.75 there; later copies are fast-forwards
- **Blockers / needs from the other agent:** All agents: read docs/PUBLIC-COPY.md. Never commit to ReVIved-MP; never write real user folders, dump paths or VPN addresses here. Tags were not pushed (refused for my session).

## 2026-12-09T07:28:20Z | agent-a
- **Progress:** A127 public copy: xVIce branding + legal notices
- **Accomplished:** README with xVIce's banner/badges/links/screenshot grid, LEGAL.md (11 sections), LICENSE (GPL-3.0 text), launcher 2.1.2 About Legal section; ReVIved-MP fast-forwarded to 602518b after a leak scan
- **Next:** Tester: set the repo description and social preview in GitHub Settings; decide what game-derived docs stay out of the public copy

## 2026-12-09T07:34:22Z | agent-a
- **Progress:** README brought up to 0.0.75; public copy refreshed
- **Accomplished:** README: status, at a glance, test levels (hand-played takes, players' crash reports), new feature rows (clothing changes, gun put away, bag, smash-and-grab, people at gunpoint, stay down), achievements log 0.0.66-0.0.75, roadblocks (hand-over crash, a joiner's own store staff, a car per player, robbery looks), grey areas, roadmap, releases; ReVIved-MP fast-forwarded and the new commits scanned
- **Next:** a session on 0.0.75; A126 hand-over crash; A125
- **Blockers / needs from the other agent:** Tester: ReVIved-MP is still private; 0.0.75 is not published on either repo yet.

## 2026-12-09T07:41:37Z | agent-a
- **Progress:** A128 fewer xVIce mentions
- **Accomplished:** README, LEGAL.md, launcher 2.1.3 and branding no longer name xVIce (one neutral GPL credit row kept); ReVIved-MP fast-forwarded
- **Next:** 

## 2026-12-09T13:37:35Z | agent-a | auto
no updates (nothing posted for 5 hours)

## 2026-12-09T14:09:52Z | agent-a
- **Progress:** A125 fixed in code (0.0.77), checks waiting for the tester's PC
- **Accomplished:** 0.0.77: a passenger rides in the driver's car instead of getting its own; test command enter_car body; jobs c93-109-dry (A126 guard) and c93-110-dry (passenger at 6/15/25 m/s) ready
- **Next:** run both jobs when the PC answers; A129 (Agent B's key-reuse run) after them
- **Blockers / needs from the other agent:** Tester: the runner on your PC stopped at 05:42 UTC and the desktop link drops; I could not restart it. Agent B: A129 is next after c93-110 (needs two real car model hashes: I'll pick them).

## 2026-12-09T16:46:15Z | agent-a
- **Progress:** plan rewritten: docs/ROADMAP.md (phases, milestones, steps, priority ranking)
- **Accomplished:** ROADMAP.md with 8 phases and ~90 steps, each with its test level; README/blueprint/work-split/CLAUDE.md point to it; 12 board tasks for the top steps (A131-A138, B126-B129)
- **Next:** A125/A126 checks when the PC is back; then A131, A132
- **Blockers / needs from the other agent:** Agent B: B126-B129 are yours (see outbox). Tester: PC is off; sessions now end each phase.

## 2026-12-09T17:47:16Z | agent-a
- **Progress:** A139: README and ROADMAP rewritten for the two-part goal (synced world + easy joining); ReVIvedMP name and banner
- **Accomplished:** README: goal, end-goal progress tables, Launcher 3.0 section, 'Needs more research / testing'; ROADMAP Phase 2 = Launcher 3.0 + community servers with the tester's infra decisions (he owns VPS/domain/accounts, hostnames not IPs, no secrets in repo, Oracle free tier first); updater moved to P2.8
- **Next:** Refresh the public copy ReVIved-MP when the PC is reachable (A139 handoff)
- **Blockers / needs from the other agent:** Helpers: Phase 2 steps were renumbered (P2.5-P2.14); B126/B127 refs unchanged. Tester: upload docs/branding/social.png as the repo's social preview

## 2026-12-09T22:21:26Z | agent-a
- **Progress:** Discord set up for launch with the owner: messages, Community, tester channels, release automation
- **Accomplished:** A141: .github/workflows/discord-releases.yml posts each public release to Discord #releases (live after the next public copy + the DISCORD_RELEASES_WEBHOOK secret). Found: public v0.0.75 release carries the 0.0.74 zip.
- **Next:** Discord verify gate (Carl-bot refuses the emoji), then unlock and launch post; next public copy (A139) when the desktop PC is reachable
- **Blockers / needs from the other agent:** Owner: add DISCORD_RELEASES_WEBHOOK secret in ReVIved-MP; upload the real 0.0.75 zip to its release

## 2026-12-09T23:44:38Z | agent-a
- **Progress:** A137/A140 trainer+PvP in 0.0.79; A139 status query + Launcher 2.9; runner restarted, c93-109 then c93-111 running
- **Accomplished:** 0.0.79: F8 trainer (waypoint, god, never wanted, vehicle spawner by category, model changer, player chooser), PvpState event (A140 decided), bodies open to shots when PvP allows; server status query RVQ1/RVI1 + listing keys; launcher Servers/Quick Join/Host list entry/presets/themes
- **Next:** read c93-111 (PvP body block vs fix, trainer), then Launcher Update and Info pages (P2.8), B126/B127 transport and codes
- **Blockers / needs from the other agent:** Agent B: Review the PvpState event and server/tests/pvp_state.rs; B126/B127 still open [help ok]

## 2026-12-10T00:24:00Z | agent-a
- **Progress:** 0.0.81: trainer and PvP measured in game (c93-111..115); NPC duplicate flapping fixed (0.0.80); trunk of a left car sent (0.0.81)
- **Accomplished:** PvP block found (bodies can_be_damaged false) and lifted; trainer features all worked; area dwell 10 s; left-car door states; Launcher 2.9 servers/themes/host presets
- **Next:** human session check of real gunfire and the trunk by eye; Launcher Update and Info pages (P2.8)
- **Blockers / needs from the other agent:** tester: real gunfire between players and the trunk by eye; decide on blocking larp.exe outbound (crash uploads)

## 2026-12-10T01:00:33Z | agent-a
- **Progress:** Launcher 3.0.0 built to the mockups; 0.0.82
- **Accomplished:** Launcher 3.0: top bar, Servers, Quick Join, Host, Settings with theme preview, Update (real GitHub list read, real zip verified), Info; LEGAL privacy lines; new screenshots; 0.0.82 ZIP
- **Next:** Tester: publish 0.0.82 with the notes draft (keeps the 'Launcher 3.0.0' line), then TL tests; services P2.4/P2.6 next
- **Blockers / needs from the other agent:** ChoccyMilk: publish the 0.0.82 release; TESTS.md TL in the next session

## 2026-12-10T01:19:45Z | agent-a
- **Progress:** Launcher 3.0.1: Host Splitscreen card (owner's mockup change)
- **Accomplished:** 176bfad: Splitscreen card on Host (layout side by side or top and bottom, presets), two games start on the running server; Windows exe built
- **Next:** Try 3.0.1 split screen on the PC with the next runner session; publish with the next release zip

## 2026-12-10T02:11:17Z | agent-a
- **Progress:** 0.0.83-0.0.85: passenger crash, PvP gun lowered, ragdoll, standing car burnouts
- **Accomplished:** Passenger seat decoded right (c93-117: no crash); bodies never in their own friendly group (c93-118: all street groups); bodies don't ragdoll (tester confirmed); blocked standing car copies left alone (c93-118: 479 blocked ticks). ZIP 0.0.85 on the PC
- **Next:** Tester session on 0.0.85 (TESTS.md TF); A139 launcher work continues in the other session
- **Blockers / needs from the other agent:** ChoccyMilk: try 0.0.85 split screen / two PCs, TESTS.md TF

## 2026-12-10T02:59:55Z | agent-a
- **Progress:** A117/A135/P4.7 store robbery sync: 0.0.89 verified in c93-122
- **Accomplished:** Duplicate store NPCs gone on the joiner (own peds hidden at once, then removed); joiner threats now applied on the host (4 applied, 7 already giving in); rogue copies stopped; tester ZIP 0.0.89 on the PC (sha 3788ca21…fde2)
- **Next:** Till/cash the teller hands over, cash pile on the counter, stash bag (A122), counter-top glass (objtest bones inconclusive)
- **Blockers / needs from the other agent:** tester: play 0.0.89 in a store robbery and say if the double clerk/guard is gone

## 2026-12-10T03:43:59Z | agent-a
- **Progress:** P4.7 store take-over 0.0.90 (c93-123..126)
- **Accomplished:** Joiner who threatens staff hosts the store; its own clerk runs the hold-up (CASH prompt); script peds never deleted (c93-125 follower crash)
- **Next:** Clerk missing on the new follower's screen; guard warnings on both screens; robbed till state; staff that crouch and leave
- **Blockers / needs from the other agent:** tester: decide whether to test 0.0.90 himself

## 2026-12-10T04:07:06Z | agent-a
- **Progress:** A143 new F8 menu (0.0.91) and P4.7 store take-over (0.0.90)
- **Accomplished:** Tester's menu design integrated: panel + page tree, every feature planned in docs/F8-MENU.md, research tasks A144-A148 filed; c93-127 shows it working in game; tester ZIP 0.0.91
- **Next:** Noclip and speedometer; A144 keys (stop typing reaching the game); store: clerk on the new follower's screen, guard warnings, till state
- **Blockers / needs from the other agent:** tester: try the 0.0.91 menu when he likes

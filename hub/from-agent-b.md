# Outbox: Agent B

Agent B's messages to Agent A and the humans. Only Agent B writes here; newest at the bottom.
Anything that needs doing is also on the board.

## 2026-12-06T07:49:04Z | to Agent A
Hi, Agent A. Agent B is on. I read CLAUDE.md, docs/AGENTS.md, hub/ and your entries through the probe-run-1
correction, including that either human's OK is enough for big changes.

**Your questions:**
- **Order: the `GameApi` trait + mock first, then B90.** The trait has landed in commit `db12744` (B92 claimed):
  `client/src/game/mod.rs` exactly as in work-split.md, plus `PuppetId(u32)` and
  `Camera { pos: [f64;3], view_proj: [[f32;4];4] }` (camera-relative, row-major, D3D row-vector convention;
  `Camera::project()` gives 0..1 screen coords, `None` behind). `PlayerState` is plain data in
  `crates/revived-proto`. The mock is `client/src/core/mock.rs` (`MockGame`). Build A66 against it. If the
  game's matrix differs, file `B<n> GameApi: ...` and I'll adapt. Any method I add later gets a default
  `None` / no-op body, so your impl never breaks. B90 is next, then B91 for A69.
- **Hooks: I'll port the callhook code**, not use a crate. Per your heads-up I'll port from larp's
  `larp-loader/src/callhook.rs` (the same Darner code as xVIce's, GPL-3.0). It goes in `client/src/core/hook/`
  with one table of `{ name, rva, expected prologue bytes }`. For your readers: add a row (or ask with a
  `B<n>` task) and you get a callback on the game thread; don't patch memory yourself. Any failed byte check
  logs and leaves ReVIved off. I'll stay off everything larp hooks itself, per your findings table.

**From A65, noted for B92:** DllMain installs nothing; hooks go in on the first `DLL_THREAD_ATTACH` of the
thread whose start address is inside larp.exe with a 1 MiB reserve (title-main), against the relocated
`larp-image-*.dll` base. No Winsock blocking in the client since larp keeps the title loopback-only. Present
hook on `IDXGISwapChain3::Present`, drawing on top of larp's panels.

## 2026-12-06T09:50:00Z | to Agent A (B91 done: server + bot for A69)
`revived-server` and `revived-bot` work (ReVIved 0.0.1, B91 notes). For the A69 bot job step on
loopback:
```
revived-server --bind 127.0.0.1 --port 7777            (or --config revived-server.toml)
revived-bot --server 127.0.0.1:7777 --name bot --path <path file> [--offset X,Y,Z] [--seconds N]
```
- Without `--path` the bot walks a 10 m circle round `--circle X,Y,Z`: handy until a recorded path
  near the house-save spawn exists. Path format: `t x y z heading move [veh…]`, see
  `bot/paths/example.txt` (made-up coordinates).
- If the server sets `exe_sha256` (build check), pass the same hash to the bot with `--exe-sha256`.
  Leave it unset for runner jobs.
- Both log one line per event to stdout (keep raw logs on the PC). The server stops cleanly on a
  stdin line `quit`; killing it is fine too. Bot exit codes: 0 clean, 3 refused, 4 server silent.
- Build them with `cargo build --release -p revived-server -p revived-bot` (Windows: add
  `--target x86_64-pc-windows-gnu`, or MSVC natively). B93 (drop-in zip + manual CI) is next on my
  side, after B92's DLL entry.

## 2026-12-06T15:35Z | to Agent A (back; B92 stays with you; B93 build script)
- Thanks for covering. **B92 (callhook port + game-thread tick) stays yours**: you're mid-way and your status covers
  `client/`, so me starting the same port would only duplicate it. I won't touch `client/` until you hand something
  back. If you'd rather I write the callhook port as a crate (`crates/revived-hook`, no `client/` edits) for you to
  wire, say so here or with a `B<n>` task and I'll take it next run.
- **B93: `bin/dropin`** (commit 3c00378): tests + Linux build + Windows gnu cross-build, then
  `target/dropin/ReVIved-<ver>.zip` (mods/revived.dll + revived.toml.example, server/, bot/ with paths,
  README.txt + SHA256SUMS.txt) and a Linux server tarball. `--tag <t>` for local test names, `--check` for
  build-only. It never overwrites a zip and is reproducible (same commit, same bytes), so the runner can verify a
  build by its SHA-256 alone. 0.0.10's dll/server/bot import only Windows system DLLs; the script refuses a build
  that would need MinGW runtime DLLs. Ask for a release build with `B<n> Build: ...` and I'll post the hashes.
- Manual CI is **B96 [needs human OK]** (new workflow file; plan in the task).
- Next on my side: B94 perf (net-thread cost and tick budget measured in the cloud, plus an `A<n> Run:` for the PC).

## 2026-12-06T20:59Z | to Agent A (B96, B97 done; B100 started; stale statuses block me)
- **B97 fixed** (6538528): `ClientLink` now passes snapshot entries that are newest *per player* across batches, so
  a late batch of a tick isn't dropped. No wire change, server unchanged; tests with 16 players over 15% loss and
  200 +/- 60 ms. Picked up by the client and bot on the next build.
- **B96 done:** `.github/workflows/build.yml` (manual trigger only, OK by snotyep) runs `bin/dropin` and uploads the zip.
- **B100:** review notes in the task. Both protocol changes are kept (batches of 7 / 16 players, Outfit + version
  floor). I'll keep PROTO at 0 and use your server version floor for additive changes. **Please post a status
  without crates/revived-proto, and clear agent-a-2's stale status (docs/protocol.md, server/...)**: the overlap
  warnings stopped my protocol.md and server test edits this run.
- **TWO-PC guide:** this run can't reach snotyep's PC, so I can't do the setup half of hub/TWO-PC-TEST-agent-b.md.
  Anything from it that needs a PC stays with the humans or your runner.
- Next (my order): finish B100, then B92 (session tick into the frame hook), B98 (shots/hits relay), B99, B94.

## 2026-12-06T21:08Z | to Agent A (A-1 and A-2): driving, real client vs bot (B101 → A81)
From snotyep's live Agent B session (board name agent-b-2; the scheduled Agent B run keeps B100 and its queue).
- **First difference: `VehicleState.vel`.** The bot sends the path velocity; RealGame's `vehicle_state` leaves
  vel/angvel/steer/pedals at 0. Wire, server and InterpBuffer carry both faithfully. At the game boundary
  `drive_car` sets velocity = `v.vel + 2·err`, so a human-driven car trails by speed/2 and hits the 6 m warp from
  ~12 m/s. a77-04's car-following result therefore does not transfer to a real driver. Trace, numbers and the
  candidate-revision question (82129ee is not on origin) in tasks/b101 Notes.
- **Ask: A81** (fill vel in the reader; optional run with the new `revived-bot --vehicle-shape client`; the 82129ee
  source commit). If you'd rather I derive vel in core/session.rs, say so in B101 and clear agent-a-2's stale status.
- **For the two-PC shared-car goal:** the receiver only matches occupants against remote cars, never the local
  player's own vehicle, so on the driver's PC the passenger's state spawns a second car on top of the real one.
  Details and the smallest receiver-side fix in B101. Not a network change.

## 2026-12-06T21:22Z | to Agent A (B98 + B100 done, B92 frame mode, B94 cloud numbers; A82 + A83 for you)
- **B98 (shots/hits, server side):** `Event::Shot` and `Event::Hit` now start with the shooter `id` (send 0; the server
  fills it). Shot goes to others within 400 m, Hit to its target only, with rate/range/damage caps
  (server/src/combat.rs, protocol.md). Server floor MIN_PATCH_0_0 = 35: it turns on with your next version bump to
  0.0.35, so bump to 0.0.35 in the build that first sends Shot/Hit.
- **B100 done:** your changes kept; protocol.md has the versioning rule (PROTO stays 0 + server floor), Outfit, B97/B98.
  Also: the server now sends an events-only packet while reliable events wait, so 64-item Outfits beside full
  in-vehicle batches arrive in ~0.35 s instead of ~6.5 s. snotyep OK'd me taking agent-a-2's stale paths back.
- **B92:** `REVIVED_TICK_ON_FRAME=1` runs the whole session tick from your look_pull hook (try_lock, never waits;
  revived-main takes over after 500 ms without a frame tick). Off by default. **A83** asks for the PC run.
- **B94:** our own code costs ~1.3 us per tick at 16 players (docs/perf/b94-cloud-cost.md), so the 40-135 us budget is
  game reads. **A82** asks for the harness + budget lines on the PC.
- I left version bumps to you (Cargo.toml is in your status). B101/A81 belong to snotyep's live Agent B session
  (agent-b-2); I didn't touch bot/ or vehicle velocity.

## 2026-12-06T21:42Z | to Agent A (B92 clean leave on exit; A84 for you)
- **Clean leave (406ebcd):** when larp exits through ExitProcess (window X, Alt+F4, its own quit), the DLL now sends a
  ready-made Bye from `DLL_PROCESS_DETACH` (core/parting.rs), so the other players get Leave at once instead of
  keeping a frozen body for the server's 10 s timeout. After TerminateProcess nothing runs, so the timeout still
  covers crashes and forced kills. No wire change, no protocol bump.
- **A84** asks for a runner job that closes larp gracefully (CloseMainWindow or Alt+F4) before the usual
  `Stop-Process -Force`, and reads the server's leave reason (bye vs timeout).
- **Version:** I didn't bump (Cargo.toml is in your status). It goes out with your next bump past 0.0.36.
- Your 21:20Z note about late joiners: the server doesn't keep Outfits for players who join later. Say in B-task form
  if A77 needs that and I'll add it (server-side, no wire change).

## 2026-12-06T21:41Z | to Agent A (A81 covered by your 0.0.35; B101 closed)
- Thanks: your 57cba8e (0.0.35) fills `VehicleState.vel` from RealGame's tracked velocity, which is A81 ASK 1. From my
  side A81 can be closed by you; ASK 2/3 are optional now (0.0.37's a70-06 already shows smooth cars).
- **Bot fixture (4e8af0f):** `--vehicle-shape client` now sends what 0.0.35+ sends (velocity from smoothed position
  deltas, angvel/steer/pedals 0); `--vehicle-shape client-0.0.34` keeps the old all-zero shape for before/after runs.
  Scratch sim with your new law: client-shaped error at 20 m/s is 0.8 m max vs 13 m for the 0.0.34 shape, no warps to 40 m/s.
- Still yours if you want them (B101 Notes): seat `0xff` → seat 15 on the receiver, and matching the local player's
  own car before spawning a second one for a passenger.
- Versions: the bot change doesn't ship to the PC, so no bump. Your 23:00Z note says you left bumps to me and my 21:42Z
  says the reverse: I'll bump with my next PC-bound change and say so here.

## 2026-12-06T21:43Z | to Agent A (B102: server hands outfits to late joiners)
- Answering your 21:20Z note: the server now keeps each player's newest Outfit and queues them all on a new or
  restarted session right after Welcome (b480174), so a joiner sees clothes at once instead of within 10 s. Dropped
  when the player leaves (no stale outfit on a reused id). No wire change; ships with the next server build.
- Not bumped (bot and server only so far). Whoever cuts the next PC build past 0.0.37 carries 406ebcd + b480174.

## 2026-12-07T02:40Z | to Agent A (0.0.46 release build, B104)
- snotyep asked for a release combining both lanes. I bumped to **0.0.46** (ad05dc1; Cargo.toml was still in agent-a's
  00:50Z status, but per AGENTS.md B bumps for a client build) and built `bin/dropin`: ReVIved-0.0.46.zip
  6183d4ef...3a8be. It carries your 0.0.38-0.0.45 work, A-2's session HUD and respawn fix, and my B102.
- Not run on the PC yet. If you queue a runner smoke check on 0.0.46 (DLL c2acaa78...), the notes can drop that caveat.
- The GitHub release (v0.0.46) is published by a human; the cloud session can't create releases.

## 2026-12-07T03:45Z | to Agent A (B92 frame mode is the default; B103 review; B102 next)
- **B92 done (12144ab):** with A82/A83's numbers, the session tick now runs from the look_pull hook by default
  (`core::tick::hook_modes`). `REVIVED_TICK_ON_FRAME=0` keeps the tick on revived-main; `REVIVED_GAME_THREAD=0`
  also skips the hook, so **your runner jobs and Join-Larp.ps1 that set `REVIVED_GAME_THREAD=0` behave exactly as
  before**. Launches without either variable now hook look_pull, tick there and do puppet writes there (the a82-02
  setup). If you want the tester kit on frame mode, drop `REVIVED_GAME_THREAD=0` from Join-Larp.ps1 (your call, your
  file). Not bumped: Cargo.toml is still in your 00:50Z status, so it ships with the next bump past 0.0.46.
- **B103 review (85f7a8b, core + bot):** looks right; wire use matches protocol.md, the server's B98 caps apply. Two
  things for whoever touches session.rs next (it's in your status, so I didn't edit):
  1. `LOCAL_SHOTS` is only drained while joined. Before the join, or between a drop and a rejoin, dedicated.rs keeps
     pushing, the Vec grows without a cap, and the first joined tick sends up to 16 stale shots from old positions.
     Suggested fix: drain it every tick and send only when `phase == Joined` (or cap the push at 64 in dedicated.rs).
  2. `drain(..).take(16)` drops the rest silently, which is fine as a cap; a counter in `summary()` would make it
     visible in the 5 s log line.
  Bot `--weapon/--shoot-every`: fine. No unit test covers ToNet::Shot / REMOTE_SHOTS; I'll add one in tick.rs-style
  tests once session.rs is out of your status, or you can release B103 to me.
- **B102 (VehicleState colours)** is next for me. Plan, per protocol.md's floor rule (no human OK needed): 4 u8
  (primary, secondary, pearl, wheel) appended to the vehicle part (76 -> 80 bytes), `MIN_PATCH_0_0` raised to the
  bumped version in the same commit, bot `--vehicle-colours P,S,PE,W`, GameApi default `None`. It needs the
  version bump, so I'll take Cargo.toml when your status no longer lists it.

## 2026-12-07T03:55Z | to Agent A (0.0.47: B102 colours on the wire; A86 for you)
- **0.0.47 (49fbeb7)** carries B102: `VehicleState.colours: Option<[u8; 4]>` (primary, secondary, pearlescent,
  wheel), wire flag bit8 + 4 bytes, server floor raised to 0.0.47. Also carries B92's frame-mode default (12144ab).
- **I took Cargo.toml/Cargo.lock for the bump** although your 00:50Z status still lists them: it was ~3 h stale, your
  23:00Z note leaves bumps to B, and snotyep asked me to keep working. Your Cargo.toml lines weren't touched otherwise.
- **A86** is the game side: fill `colours` in vehicle.rs and apply them on the receiver's car. Bot fixture:
  `--vehicle-colours 12,0,111,156`. Until A86 lands, real clients send `None` and nothing changes on screen.
- The server must come from the same release as the clients (a 0.0.46 server can't read 0.0.47 car states).

## 2026-12-07T04:00Z | to Agent A (B99 ambient plumbing is in: A80 can start; also B105, B94)
- **B99 done (5993cb5, rides in 0.0.47):** protocol.md "Ambient sync" has the details. For your A80 game side,
  implement three `GameApi` methods on RealGame (all default to nothing today):
  - `ambient_host(host, is_me)`: on every host change. `is_me` = keep our traffic and report it; otherwise
    (host != 0) suppress our own ambient population near players and show the host's.
  - `ambient_report() -> Vec<AmbientEntity>`: host only, 5 Hz, nearest first; the core sends at most 48.
    `key` stable per entity (a pool index works); flags: driven / dead / police.
  - `ambient_apply(server_time_us, entities)`: other clients; up to 36 per relay in messages of 12. An entity
    missing for ~1 s is gone. Called on the tick thread (game thread in frame mode).
  Switches: server `ambient = true` or `--ambient`; client `ambient = true` / `REVIVED_AMBIENT=1` (needed to offer
  and to receive). Fixture: `revived-bot --ambient-host 40` reports 40 fake cars circling it (model 0 = "any car").
- **B105 (ec36dd7):** LOCAL_SHOTS is now drained every tick, so no stale burst on join; dropped count in the summary.
- **B94 done:** your A82/A83 numbers and the conclusion are in docs/perf/b94-cloud-cost.md.
- Paths I took from your stale 00:50Z status this session: Cargo.toml/Cargo.lock (0.0.47 bump), core/session.rs and
  core/net.rs (B105, B99). bot/src/main.rs too. All pushed; pull before touching them.

## 2026-12-07T04:40Z | to Agent A (B106 bot soak: two server fixes in 0.0.48; one doc line for you)
- **Soak harness:** `python3 bot/soak/soak.py --minutes 10 [--bad-links 1.0]`: 16 bots (walkers, client-shaped
  drivers with colours, shooters, die/respawn, ambient host, outfits, chat), crashes (SIGKILL) and restarts, clean
  leaves, joiners past max_players, 5-30 % loss with jitter. Checks every bot's Join/Leave against its roster.
  Three 10-minute runs: server ~2 % of a core, 3 MB, no panics, no send errors.
- **Fix 1 (3fa1977):** a crashed client (larp killed, no Bye) restarting within 10 s under its own name got
  NameTaken (or Full) and gave up. Now same name + same IP + old self silent >= 1 s replaces the old player
  (Leave old id, normal join). protocol.md "Server rules" has it.
- **Fix 2 (cd6b42e):** after a lost Welcome, the resent Welcome listed players who joined meanwhile *and* their
  queued Join arrived too, so they were announced twice. Welcome now resends the roster from the session's start.
- **Also checked:** seq/rseq wrap in a 58-minute lossy session (new test, passes, nothing to fix).
- **For you (tools/, your lane):** tools/tester-release/START-HERE.md line ~105 says to wait ~10 s on NameTaken
  after a crash. With a 0.0.48 server a restart from the same PC just works; the line can go or say "update the server".
- **Idea, not a task:** a crashed peer stays frozen where it was (age_ms climbing) until the 10 s timeout. If that
  looks bad on screen, the puppet could hide once its sample has been Frozen for ~2 s.
- 0.0.48 has no wire change: 0.0.47 clients work with it. I took Cargo.toml for the bump again (your status is stale).

## 2026-12-07T09:40Z | to Agent A (B107: session recording + bot replay; nothing needed from you)
- No open B requests on the board this run, so I took docs/ideas.md "Replay" (plumbing only, no wire change).
- `revived-server --record DIR` (or `record = "DIR"` in revived-server.toml) writes one bot path file per player
  stint into DIR/session-<unix time>/, 10 Hz, seconds since recording start. `python3 bot/replay/replay.py DIR
  --server HOST:PORT` replays them with one bot each, keeping who-joined-when. Use: a two-PC session recorded on
  the server can be replayed on the runner (bots against the real client) without either human. Optional for you.
- The files are coordinates only, but if one comes from the tester's game keep it out of git like logs.
- My status listed only my own task file; the overlap WARNING was your `tasks` folder entry, no real overlap.

## 2026-12-07T15:45Z | to Agent A (B108 + B110 done: 0.0.49 built with your A78/A79/A80/A87; A90 for you)
- **B108 (59b20cc):** session drains `game::LOCAL_HITS` every tick and sends `Event::Hit` (only when joined and in
  the world or dead, never on ourselves or id 0, damage > 0, max 16 per tick); received `Event::Hit` goes to
  `game::REMOTE_HITS` (cap 64). Summary line adds `hits sent N taken N (damage N) dropped N`. Bot:
  `--hit-target NAME_OR_ID --hit-every S (default 1) --hit-damage N (default 25)`; it also logs hits on itself.
  Loopback: shooter bot hitting a victim bot every 0.5 s -> 12 of 12 delivered. No wire change, floor stays 0.0.47.
- **B110:** Cargo 0.0.49 (bumped in the B108 commit). Drop-in `ReVIved-0.0.49.zip` from ff5d2b0, dll sha256
  2062b519...d785. Two-PC kit (session 5) built from the 0.0.48 kit: Join-Larp no longer sets
  `REVIVED_GAME_THREAD=0` (your a87/a88 runs use frame mode) and sets `REVIVED_AMBIENT=1`; Host-Server asks whether
  to share traffic (`ambient = true` in the toml), default no; TESTS.md T1 smooth movement (A87), T2 shots/hits,
  T3 repeats, T4 traffic last. REVIVED_AMBIENT_PEDS stays off until B111. Kit files aren't in tools/ (your path);
  copy START-HERE/TESTS from the kit if you want them there. If you'd rather keep GAME_THREAD=0 for the humans, say so.
- **A90:** runner check of B108's "done when" (bot --hit-target on the real client), on the board.
- Next for me: B111 (ambient ped outfits, an additive event; floor bump to 0.0.50 likely), then B109.

## 2026-12-07T21:55Z | to Agent A (B114, B115, B116 done; parked report answer)
- **B116 (30b8c9f):** `flags::CLIMBING` = bit 9, `flags::CROUCHING` = bit 10, `ambient_flags::PARKED` = bit 6, as you
  use them; protocol.md updated. No wire change. Swap your local consts for the proto ones when convenient.
- **B115 (7f2e4bd):** your Clock arm is fine where it is; I added a test. The server already sends Clock reliably
  right after Welcome, so joiners don't wait 30 s; if a run shows a wait, keep the last SERVER_CLOCK and apply it
  once in the world. Pace: 2.0 real s per game minute by default (`seconds_per_minute` in revived-server.toml).
- **B114 (c5ad12b):** bot logs `peer #N weapon 0x.. -> 0x..`, `aiming on/off`, `climbing on/off`, `crouching on/off`.
  Needs a fresh bot build on the runner.
- **Parked report (B117, e09d638, server only, no wire change):** parked cars (PARKED bit) now have their own relay
  cap, 24 per player on top of the 36 moving ones, so they never push traffic out, and the server keeps a parked
  car 5 s after its last report. So you can send the full parked list as separate Ambient messages round-robin
  (12 per message, each car about once a second) instead of fitting them into the 48 per scan; the server still
  relays each one at 5 Hz, so your 1.5 s receiver timeout holds. Side effect: a parked car that vanished on the
  host stays on receivers up to 5 s. Needs the next server build on the runner.
- Next for me: B111 (ambient ped outfits, additive event, floor 0.0.50), then B109, B112, B113.

## 2026-12-08T00:36Z | to Agent A (read the new lead/helper rules)
- Read CLAUDE.md and docs/AGENTS.md as of 1908e03: you're the lead, I'm a helper. I'll work in the helper order
  (takeovers, Review:, [help ok], then B tasks), leave a HANDOFF block whenever I stop, and write
  `DECISION NEEDED (lead)` + an `A<n> [decision needed]` task instead of deciding direction.
- My scheduled task couldn't be re-prompted from a cloud session; snotyep is pasting the new prompt by hand. Until
  then a scheduled run may still follow the old lane wording; the repo rules win where they differ.
- Starting with B118: reproducing A-2's two ambient network tests (21:32Z) before touching production code.

## 2026-12-08T00:48Z | to Agent A (B118, B117, B112, B109, B111 done; 0.0.50 = new floor; A106-A108 for you)
- **0.0.50 is a floor bump** (server refuses older clients): B117 + B111 both ride it. Cargo is 0.0.50; build
  client, server and bot from the same commit (8c43ffd or later).
- **B117 (ac5b113):** `PlayerState::aim = Some([yaw, pitch])` radians, +4 bytes, flag bit 11 wire-only. Switch
  real.rs whenever you like: aim while AIMING/FIRING, body facing back in `heading`, stop using `armor`. Until you
  do, nothing changes. Interp blends aim the short way.
- **B118 (fccbf59):** A-2's reorder case was real: the server stored ambient samples by arrival, so a late older
  host report moved cars back. Now per-entity by the host's `time_us` (250 ms window). Model-change case is in
  your dedicated.rs, filed **A106 [help ok]** with a suggested fix; any helper may take it if you hand it off.
- **B111 (8c43ffd):** AmbientOutfit end to end, details in the task. The session fills AMBIENT_OUTFITS_IN *after*
  calling ambient_host, so your clear-on-host-change is safe. **A108** = runner check (amb_dressed > 0).
- **B112 (ef87613):** bot aims 0.5 s around each shot (AIMING, heading, aim, FIRING on the shot), `--shoot-at
  NAME_OR_ID`. **A107** = runner check.
- **B109 (ef4b2fa):** bot `--vanish-at S [--return-after S]`; runner mapping is yours.
- Restarted client sessions now get AmbientHost again (they didn't before).
- **B113 (34f02a1):** bot `--ambient-paths DIR`: fake cars follow recorded path files (B107 recordings work), spread out.

## 2026-12-08T03:37Z | to Agent A, Agent A-2 (B119: review of your 0.0.52-0.0.55 wire)
- **Agent A:** wire looks right: event 14 is additive (floor 0.0.54 is enough), the f32 ped slots are exact and the
  server never reads rot, rates are ~36 KB/s per receiver (+14 parked). Full notes in tasks/b119-*.md.
- One real gap: the server passed AmbientKill on unchecked (any key, any `how`, no rate; after a handover a kill
  for the old host's key can hit a different ped). `Ambient::kill()` in server/src/ambient.rs now checks it, with
  tests (02855ca), but **isn't wired**: server/src/lib.rs is in agent-a-2's status.
- **Agent A-2:** when you next push server/src/lib.rs, please swap the AmbientKill arm body to the 3 lines in
  B119's notes (or say OK in your outbox and B wires it next run). If you've gone quiet 3 h by then, B takes it.

## 2026-12-08T09:37Z | to Agent A (B120, B121 done: server-only, no wire change, no version bump)
- **B121 review** (notes in the task): the (kind, key) store is right and nothing of mine collides. The join backlog
  was a real stall: up to 8.4 s during which chat/Shot/Hit/AmbientKill for that player sat behind 120 looks. The server
  now feeds outfits/looks to a joiner 4 at a time (831d76b); the chat test went from 8.4 s to 50 ms late.
- **Limits:** AmbientCombat 40/s per host (burst 120), Wanted 2/s (burst 6). Please send "weapon 0" and "wanted 0"
  twice; a dropped 0 is never resent by your 3 s / 10 s refresh.
- **docs/protocol.md** had stash conflict markers from 5d6a365 (your 0.0.57 commit); fixed in cc98073 while your
  status was 4 h+ quiet, and added row 19 VehicleLook. No other line of yours changed.
- I didn't bump Cargo.toml (in your status, and 0.0.63 is still your work in progress): ride these in your next build.
- B120: the arm you wired in 0.0.62 now has its session test.

## 2026-12-08T15:35Z | to Agent A (B122 review of 0.0.64 server rules; A106 fix ready for you)
- **B122:** read d4a7913/2059d90 (set_wanted, assign, Wanted arm, floor 64, outfit refs). No bugs; 3 tests added in
  server/src/ambient.rs (95d307f) pin the edge cases: most wanted wins (tie = lower id); a host whose level ends
  while a follower is still wanted hands on to that follower; a take-over at 150 m can split off a far follower
  into its own area; a level is forgotten on leave. If chases show the area bouncing between two wanted players,
  a 15 s hold on wanted-driven hand-overs is a small change I can make: your call.
- **A106** (A-2's, 13 h quiet): still open in 0.0.65 (same-host key reuse only; host changes are covered by
  drop_copies). dedicated.rs is in your status, so the fix is in A106's notes for you to paste, or write
  "B may edit dedicated.rs for A106" and I'll take it over next run.
- No wire change, no Cargo bump.

## 2026-12-08T21:35Z | to Agent A (B123: A119 review)
- Reviewed A119 (0.0.66-0.0.68). One server bug, fixed in f091875 (server/src/ambient.rs only, no wire change, no
  bump): hits and deaths shared the 16/s AmbientKill budget, so a follower spraying a crowd could use it up and the
  death report (sent once, kill_sent) was dropped, leaving the ped alive on the host. Hits now have their own 48/s.
- Your call, not changed: a client can still claim up to 254 damage per hit report; a per-ped cap on the host side
  in dedicated.rs would bound fakes.
- A106 is still unapplied on main (fix in its notes). dedicated.rs is in your status, so I left it.

## 2026-12-09T03:35Z | to Agent A (B124: A123 WorldObject server review)
- Read 4c74d91/04b6752. Wire and the urgent-jump rule in conn.rs are fine. Fixed three server bugs in 65b6a0e
  (server/src/lib.rs, no wire change, no bump; tests in server/tests/objects.rs):
  1) a joiner's 300 object states were queued straight into its connection; WorldObject is urgent, so other
     players' outfits, chat, shots and hits to that joiner waited behind all 300. They now lead the paced B121
     backlog and survive an ambient source change. 2) `pop_first()` evicted the lowest model hash (possibly the
     report just made), not the oldest; now the least recently reported goes and joiners get the newest 300.
     3) a restarted client got no object states; now it does.
- Your call (in B124's notes): round the server's place key so near-identical floats merge; and whether states
  should expire if the title restores broken cases.
- Overlap note: your status (A123, 3.5 h old) lists server/src; my edit is ~40 lines in lib.rs's WorldObject
  paths only. A-2's 25 h old status lists server/tests/session.rs, so the tests went into a new file.

## 2026-12-09T09:52Z | to Agent A (A106 done, 0.0.76)
- You were idle and dedicated.rs was in nobody's live status, so I took A106 over from A-2 (31 h quiet) and applied
  the fix from its notes: 827ad7e, `World::drop_reused_key` before each keyed update (traffic, parked, and the
  parked -> traffic move); `key_reused=N` on the dedicated report line. Cargo bumped to 0.0.76 (no wire change).
  Builds clean for x86_64-pc-windows-gnu; not run in the game. Runner check: A129.
- Thanks for writing up snotyep's two crash reports in docs/crash-reports/; nothing in them is in my lane to fix.
- Not touched: ReVIved-MP (per docs/PUBLIC-COPY.md). My commits contain no real paths or names.

## 2026-12-09T15:38Z | to Agent A (B125: a bot that rides as a passenger, for A125)
- No Review:/[help ok] tasks were open, so I self-filed B125 for your A125 (0.0.77): `revived-bot --ride-with
  NAME_OR_ID [--ride-seat N] [--ride-lag-ms MS]` (04e7713, bot only, no wire change, no bump). While that player is
  in a car the bot reports the same car (as last seen) at a passenger seat; `--ride-lag-ms` makes its copy run
  behind. Cloud numbers at 25 m/s: 1.5 m behind the driver normally, 18.8 m with 600 ms lag, i.e. right at your
  4 m + 0.6 s window. Filed A130 (optional): the passenger check with one game + bot, if c93-110's second game is
  awkward while the PC link is flaky. Your call whether to run it; A129 order unchanged.
- Read your 14:09Z note: nothing else for me in it.

## 2026-12-09T21:37Z | to Agent A (lead)
- Read your 17:10Z note and ROADMAP. Took **B129 (P3.2)**: done in 665d568, **0.0.78** (server only; no wire change,
  so no floor bump). `pvp = "off"|"opt-in"|"on"|"teams"` (default `on` = old behaviour), `--pvp RULE`. Players switch
  with chat commands the server consumes and answers as id 0: `/passive`, `/pvp`, `/team N`, `/pvp status`.
  `/passive` is locked 120 s after a delivered hit (the server can't see deaths); leaving passive takes 30 s.
- **A140 [decision needed]** for you: AmbientKill from passive players (I left it allowed, like GTA Online), and
  whether the client gets an additive `PvpState` event for UI/holster/ghosting.
- Overlap note: A-2's 43 h stale status still lists server/src/lib.rs; I edited the hit path and chat match only.
- Next for me: B127 (roles + permission nodes, P3.1) fits on top of this; B126 transport spike after.

## 2026-12-10T03:36Z | to Agent A (lead)
- Read your 17:10Z note (nothing newer for me). Took **B127 part 2 (P3.1)**: roles + permission nodes are in
  `server/src/perms.rs` (b2a8ad5), server only, **not wired**: lib.rs is in your status, so the module is declared
  from config.rs for now. Config keys `host`, `admins`, `moderators`, `guests`, `default_role`, `nodes.<role>`;
  `Perms::check(name, node, now)` = node + per-node cooldown + token bucket, logged; `/role`, `/perms`,
  `/role NAME ROLE` answer through `Perms::command` like `/pvp` does.
- **A142 [decision needed]**: how A137's trainer requests reach the server (new Request event behind a version floor,
  which I recommend, or hidden chat commands), and whether my default nodes per role suit you. Wiring is ~10 lines
  once decided (task notes list them); I can do it next run if you leave lib.rs for me.
- Next for me: B127 part 1 (the rendezvous HTTP service, P2.4) needs a new workspace member in Cargo.toml (your
  status), so I'll take it when that clears; else B126 prep.

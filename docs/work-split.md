# ReVIved work split

These are the same lanes as the translation-layer project:
- **Agent A**: discovery and visuals. Anything that has to understand the game's memory or draw on
  screen.
- **Agent B**: engine and performance. Anything that is plumbing, networking, threads, timing,
  servers or builds.
- **Agent C**: overflow for non-engine work (docs, launcher, log tools).

## The contract between A and B
The client is split at one trait. Agent B owns the trait and a mock implementation; Agent A owns the
real implementation that touches the game. Neither waits for the other: B develops against the
mock, and A tests its pieces with a probe build that logs instead of networking.

```rust
// client/src/game/mod.rs (signature owned by B; changes by board request "B<n> GameApi: ...")
pub trait GameApi {
    /// Called on the game thread once a frame. False = not in the world (loading, title screen).
    fn in_world(&self) -> bool;
    fn local_state(&self) -> Option<PlayerState>;          // protocol.md PlayerState
    fn camera(&self) -> Option<Camera>;                    // view-projection + position, for tags
    fn map_to_screen(&self, world: [f64; 3]) -> Option<[f32; 2]>; // pause-map blips, None if map closed
    fn puppet_create(&mut self, model: u32) -> Option<PuppetId>;
    fn puppet_apply(&mut self, id: PuppetId, state: &PlayerState, dt: f32);
    fn puppet_remove(&mut self, id: PuppetId);
    fn set_world(&mut self, clock_minutes: Option<u32>, weather: Option<u32>);
}
```

## Repo layout
This is the layout in the private repo, and in `gta6-victory/revived/` until that repo exists.
```
docs/                 blueprint, protocol, game-facts, work-split, ideas      (A: game-facts; B: protocol)
crates/revived-proto  encode/decode, PlayerState, messages, tests              B
crates/revived-net    UDP, acks/reliable events, clock sync, interpolation      B
client/               revived.dll (cdylib)
  src/core/           load under larp, hook framework (callhook port), game-thread tick, mailboxes, config, log   B
  src/game/           the real GameApi: addresses, readers, puppets, vehicles   A
  src/overlay/        Present hook, tags, list, chat, connect box               A (B does the Present hook itself)
server/               revived-server                                            B
bot/                  revived-bot (path replay)                                 B
tools/                path recorder analysis, pattern checker vs exe            A
```
Versions: `ReVIved 0.<milestone>.<n>` (for example 0.1.3 is M1's third build), separate from xVIce
versions. The DLL logs its version and the exe hash at load.

## First board tasks (letters as on the team board)
| Task | Lane | Milestone | What | Depends on |
|---|---|---|---|---|
| A65 | A | M0 | larp on the tester's PC: install larp in its own folder, check the 5 items in blueprint §3 (mod load timing, title module, title network stance, addresses, overlay) with a probe DLL that only logs. | B92 probe skeleton (or A writes a 50-line probe) |
| A66 | A | M0 | Local player state + camera: heading, velocity, move mode, in-vehicle, model hash; camera view-projection; a once-per-frame game-thread function. Logged by the probe, checked against a walk/drive runner job. | A65 |
| A67 | A | M1 | Ghost overlay: name tags, distance, edge arrows, pause-map blips, player list, chat box, connect box. | A66, B92 |
| A68 | A | M2 | Puppets on foot: borrow an ambient ped (pin, clear AI, drive it), then find ped creation and a respected set-transform, then move speed/heading for animation. | A66 |
| A69 | A | M1 | Runner: a larp profile (larp.exe + mods folder + `REVIVED_*` env) and a "bot" job step that starts revived-server + revived-bot on the PC on loopback. | A65, B91 |
| A70 | A | M3 | Vehicles: model, transform, velocities, spawn/borrow, seat the puppet. | A68 |
| B90 | B | M0 | revived-proto + revived-net: protocol.md v0, reliable events, clock sync, interpolation/extrapolation buffer; unit tests incl. loss/reorder simulation. | none |
| B91 | B | M0 | revived-server + revived-bot: session, password, build check, relay at 20 Hz; bot replays a recorded path file (`t x y z heading move [veh…]` lines). | B90 |
| B92 | B | M0 | Client core: DLL entry under larp, callhook port, game-thread tick, mailboxes, `GameApi` + mock, config (`revived.toml`), log file, frame-time budget counter (≤ 0.3 ms). | none |
| B93 | B | M0 | Builds: Windows cross-build of revived.dll + server + bot, Linux server; CI on manual trigger only (Actions minutes); drop-in zip `ReVIved-<ver>.zip` with `mods\revived.dll`. | B92 |
| B94 | B | M1 | Perf: measure the client's game-thread cost and the net thread on the tester's PC via runner; keep the budget. | A69 |
| C… | C | any | Optional overflow: docs/FAQ, a server quick-start, a log summarizer for revived logs. | none |

**Order:**
1. In parallel: A65 (needs the PC) and B90, B92 (cloud only).
2. Then A66 and B91.
3. Then A69 and B93.
4. Then M1: A67 + B94.

M0 is about a week of agent runs; M1 needs about one more.

## Testing (hands-off between sessions; levels and the plan in [ROADMAP.md](ROADMAP.md))
- **One PC.** A runner job:
  1. starts `revived-server` on loopback;
  2. starts `revived-bot` replaying a path recorded earlier near the house save's spawn;
  3. starts larp with ReVIved connected to 127.0.0.1;
  4. takes screenshots at set times.
- **Bot paths.** Recorded by the client itself (`REVIVED_RECORD=path.txt` writes the local player's
  state at 20 Hz) during a scripted walk/drive job. We can also make paths up from known coordinates.
- **What counts as passing.** Screenshot positions of the tag or puppet match the bot's path (A
  reads the shots), and the log shows the frame-time budget held.
- **Real players.** Every phase of [ROADMAP.md](ROADMAP.md) ends in a session with humans on their own PCs, and a
  session is also held when a build changes something only a human can judge by eye.
- The rules of the translation-layer project still apply:
  - nothing for the tester to try (all runner);
  - new builds only under new names, verified by SHA-256;
  - no game files, images or raw logs committed.

## How the agents work together
- **Board, logs and progress reports.** These work as in team-workspace until the new project has
  its own; then they move with it (see HANDOFF.md).
- **Change requests.** A asks B for a change to `GameApi` or the protocol with a `B<n>` task, and B
  asks A for game facts with an `A<n>` task.
- **Big changes.** These still need snotyep's or ChoccyMilk's OK. Examples: a fork of larp's engine,
  syncing ambient traffic, using the title's own netcode.

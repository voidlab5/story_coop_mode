# A93: viewer tests, what the other player's screen shows (Agent A, 2026-12-07)

The tester asked for tests that confirm what the other side sees, with screenshots, without a second game
running. How it works, what the first six runs showed, and what broke along the way.

## The viewer step
One game is the **viewer**. Bots (or, later, a replayed recording) are the other players. Two pieces:
- `REVIVED_TEST_WATCH="name@from-to,name@from-to"` (client, `client/src/game/grey.rs`, off by default): keeps the
  local player 4.5 m from that player's body, facing it, for that span of probe time. The normal gameplay camera
  then has the body in frame, with its name tag.
- Runner actions: a screenshot every 8 s, small mouse moves every 5 s (keeps the idle camera off).
Screenshots stay on the PC; this file holds what they showed.

Why not the server recording (B107) yet: it stores position, heading and vehicle only (the `path` format), no
weapon, aim or shots, so replaying it can't show the things in question. Bots with the right flags can.

## What is synced and what isn't (from the screenshots)
| Thing | Run | On the viewer's screen | Verdict |
|---|---|---|---|
| Name tags with distance, session bar | a93-01, 04, 06 | tag over each body and over a driven car, "3/16", ping | synced |
| Body on foot, own outfit | a93-01, 06 | Jason's model and clothes on the driver; a copy of our character on bots sent without a model | synced (model only when the sender gives one) |
| Spawned car: appears, driver in it, moves, driver gets out | a93-01 | cream convertible where the path put it, moved 15 m, driver standing beside it after | synced (`cars_made`, `seated`, `exits_clean=1`) |
| Tyre smoke on a driven car | a93-01 | heavy smoke from the rear wheels while the bot's car moved at walking pace | **wrong**: the wheels spin against how we move the car |
| Held weapon | a93-01 | gunner's body holds the pistol, arm out | synced |
| Sender's own weapon type | a93-06 | client report `local_weapon` went 0x0 -> 0x39e0c0cd -> 0xd5dc4865 as the held item changed (binoculars icon on the HUD at the end) | read and sent; the far end isn't logged yet (bot prints no weapon) |
| World vehicle the viewer also has (same model, same spot) | a93-04b | `cars_adopted=1`, `cars_made=0`, car error 0.1 m: the existing vehicle is used | synced |
| **World car the viewer doesn't have** | a93-06 | bot "sits" in a 45737bdd at the lot spot; the viewer's game has a different car parked there (3fef4c16). The client **spawned a second car on top of it** (z 3.4 instead of 2.3), `cars_made=2`, `cars_adopted=0`; a parked car nearby lost its rear bumper | **broken**: this is the tester's "world car vs spawned car" problem |
| Aim pose (A91) | none | never reached: every run lost its aim phase to a cutscene or a failed teleport | still unseen |

**The world-car finding in plain words.** Parked and traffic cars are made by each player's own game, so the two
games don't have the same car in the same place. When a player gets into a world car, the other client looks for
that model at that spot; if its own game put something else there, it makes a new car inside the old one. Fix
(task A95): when the spot is taken by a different vehicle, remove that local vehicle (or move the new car clear)
before spawning. With A80 ambient sync on, the host's cars replace local ones and the mismatch mostly goes away.

## Fixture problems met (so the next jobs don't repeat them)
- **Boat save:** Jason leans on the railing and is locked until a movement key (tester: W). Placed near other
  props he leans again and a cinematic takes the camera (a93-04b lost its second half). The tester asked to stop
  using it for this.
- **Long teleports don't work from a job.** 4 km away the ground never loads (a93-03 waited 100 s); a blind warp
  landed once (a93-01) and otherwise ends with the title moving the player back, falling or wedged (a93-02, a93-04).
  Viewer jobs must happen where the save starts.
- **Chapter 3 save:** F gets Lucia out of her car (a93-06, key at 8 s) and the bots can be in the same lot, no
  teleport. Cutscene-like pauses still came at 132 s and 163 s of the log and reset probe time, so the gunner and
  second-gun phases never ran. Probe phases need a clock that doesn't reset.
- **Fixture path `adopt-car.txt` is stale:** it assumes 45737bdd parked at (-967.3, -1835.9); this run's car there
  was 3fef4c16. Parked cars change between loads, so a world-car test must read the near list first, in the same run.
- **Two Agent A sessions at once** (this chat and the scheduled run) both queued `a93-04` and both wrote
  `revived-0.0.49-a93view4.dll`. The scheduled run's copy (940c1466…3b20) is what ran in a93-05 and a93-06.
  Chat sessions now use the `c93-` prefix.

## Not done yet
- Aim pose with eyes on it; a second gun type side by side (`rifle` bot). Note: a bot weapon hash this game
  doesn't define is shown as the stand-in pistol 7f0243fe, so the two bots must carry real hashes from the
  131-weapon list (the report's `weapons=` note names them).
- The local player switching guns by script: runner 0.3.13 (source in `tools/runner/`, not on the PC yet) can hold
  Tab while the mouse moves (tester: Tab + drag up = pistol, down-right = binoculars).
- Giving the local player guns: the client already puts weapons into a body's inventory through VIper
  (`engine::give_items`, then `draw_item`); the same two calls on the local ped are the "give weapon" command.
  The PS5 menu's own route isn't needed for this.

## Two real games on one PC (runner 0.4.x, chat session, 2026-12-07)
The tester's bar for "verified": another *player's game* must be shown to draw it. Bots sending scripted data don't
meet it, so the runner can now start a second game.

**How (`second` in a job, tools/runner/README.md):** game 2 starts when game 1 is in the world, on its own copy of
the saves, own logs and player name, same local server. Both windows are tiled side by side; every screenshot is
taken of both (`…​.jpg` and `…-p2.jpg`). Actions take `"to": "second"`. New actions: a key held while the mouse
moves (weapon wheel), and `aim` (right button held, left clicks). The action clock starts `settle` s (45) after
game 2 is in the world.

**What the first two runs showed (c93-02, c93-03; DLL revived-0.0.49-c931, 285bee76…ae37):**
| Point | Result |
|---|---|
| Two larp instances at once | Works: second game in the world 108-114 s after start; game 1 drops to 13-20 fps, game 2 5-17 fps |
| Both in one session | Yes: each client reported 2 bodies (the other player and the idle bot); the viewer issued 27 move tasks for the sender's body while she walked |
| Paired screenshots | Work, but only 683x410 per window (the screen reports 1366 px wide to the runner even DPI-aware) |
| Game 2 leaving the car | **No.** F sent to game 2 was logged as sent, but it stayed in the parked-car cinematic the whole run (and looked frozen at 5 fps), so its screenshots never show the sender |
| Sender's weapon wheel and aim | **No effect.** `local_weapon` stayed 0 on game 1 through Tab + drag up, aim + 2 clicks and Tab + drag down-right (in c93-01, single game, full-size window, the same Tab drags did change the held item) |
| Time of day | Game 1 was at night and game 2 at dusk in the same session: the clock is not synced (seen with two games) |
| c93-02 only | The script ran while game 2 still showed the load-in flyover, and one screenshot of game 2 stalled the runner for 24 s; 0.4.1 waits 45 s first |

So the two-game runs have **not verified any gameplay sync yet**. They proved the setup and found two things
to fix before they can: game 2 has to get out of its car (try the key with a longer hold after a mouse move, or
start game 2 from a save that is on foot), and the sender's wheel/aim inputs have to land in the tiled window
(drag distance scales with window size; try the full-size window for the sender and tile only the viewer).

**Other results from this session**
- c93-01 (viewer, single game): `engine::give_items` put 13a8dc79, 1cdd313e and 7f0243fe into the local player's
  inventory at once (`give=true`, found after 0.0 s), but `draw_item` returned false each time, so giving works and
  drawing by command does not yet. Tab + drag did change `local_weapon` (0x1df1f5308, then unarmed a2719263).
- Weapon names in this build (from the item table): 7f0243fe Pistol, a13bcf8e Assault Rifle, e33bf980 Shotgun,
  9b1c613c and a120af7b Binoculars. Bot jobs should use these.
- Tester's tips: boat save, W frees Jason from the railing; Chapter 3, F leaves the car; stealing a parked car
  needs the slim-jim drag (mouse down for about 10 s).

### First two-game verified results: c93-06 (runner 0.4.4, 2026-12-07 19:33Z)
What made it work: no tiling (the PC's desktop is 1366x768 and larp's window is bigger than it; `PrintWindow`
captures both games at full size), F for game 2 held 0.9 s after a mouse move, key sends retried, each game's
F timed from its own arrival in the world. Game 2 kept its gameplay camera; the watch step kept it near the sender.

Screenshot pairs (game 1 = "choccy", real inputs; game 2 = "viewer", a second real game):
| Thing | Game 1 shows | Game 2 shows | Two-game verdict |
|---|---|---|---|
| Name tag and distance | "viewer 4 m" over the other player | "choccy 4 m" / "5 m" over the other player | **verified, both ways** |
| Body on foot, model and outfit | (she is Lucia, yellow top, blue shorts) | Lucia in the same clothes, at the same car door | **verified** |
| Position | standing at a convertible's driver door | standing at a convertible's driver door, 4 m | **verified** (same place relative to the car) |
| Walking | walked 1.5 s | body mid-stride, 144 move tasks over the run | **verified** |
| Other player seated in a car | viewer visible in the driver's seat of a convertible | (viewer is in her own car) | **verified** (driver seated) |
| Car made for a player in a vehicle | `cars_made=1`, `cars_adopted=1` | `cars_made=2`, `cars_adopted=1` | made and seated; see the two problems below |
| **Car colour** | viewer's car drawn **silver** | her real car is **red**; choccy's car drawn **cream** | **not synced** (A86) |
| **Time of day** | night | dusk | **not synced** |
| **Both players spawn in the same car spot** | | a second convertible beside or inside the local one | duplicate car when two players load the same save (same root as A95) |
| Weapon, aim, shots | `local_weapon=0`, `shots_sent=0`: the Tab-wheel never equipped anything in this run | nothing to show | **not tested** (sender input failed) |
| Driving | F at the car didn't put choccy in her seat (she stood by the other player's car) | | **not tested** |

Cost: both games ran at about 16 fps on the tester's PC during the run.

Still to do in two-game mode: get a weapon into the sender's hands reliably (the wheel drag worked in c93-01 and
c93-05 but not c93-06; try a longer hold and a second attempt, or the game's own weapon key if there is one),
then aim, shots, damage and death; driving (enter own car before the other player's body stands at it);
world car with the slim-jim drag; A95 and paint once fixed.

## Live two-game sessions with the command driver (c93-07, c93-09; 2026-12-07 19:47-20:07Z)
**Method (replaces fake keyboard and mouse):** both games load once and stay up to 25 minutes. Each reads a
command file (`REVIVED_CMD_FILE`, `client/src/game/cmd.rs`): `leave_car`, `enter_car`, `drive`, `walk`, `weapon`,
`unarm`, `aim`/`aim2`, `clock`, `wait`, `report`. `report` writes one line per game with its own state (`me`) and,
per other player, what the network says (`net_*`) and what the body in this game is doing (`body_*`), stamped with
the wall clock so the two logs line up. The agent appends commands while the job runs; `live.txt` takes `shot NAME`
and `end` (runner 0.4.5). A whole batch takes seconds instead of a 7-minute reload.

### Verified between two real games (numbers from both logs)
| Thing | Evidence |
|---|---|
| Position on foot | sender at -954.5,-1846.0; other game's body at -954.3,-1846.3 (0.3 m) |
| Walking | sender walked 8 m by command; body 2.1 m behind one second earlier, then caught up |
| Getting out of a car | sender `vehicle=none` 4 s after `leave_car`; other game `net_vehicle=none`, `body_vehicle=none`, positions equal at rest |
| In a car, car reused | `net_vehicle=bc7992d1`, body seated, car adopted (no duplicate) in c93-07 |
| Driving | sender drove 14 m in 5 s; the other game's car was up to ~4 m behind while accelerating, 0.2 m off after stopping |
| Weapon on foot | sender drew the pistol (`weapon` 7f0243fe, held value df1f5308); other game: `net_weapon=0xdf1f5308`, `body_weapon=0xdf1f5308`, `body_shown=0x7f0243fe` |
| Aiming flag | `net_aiming=true` in the other game while the sender's aim camera was on |

### Problems found (each from the two logs, with the times)
1. **A standing player's changes arrive late or not until they move or aim.** Pistol drawn at 72291.47; the other
   game still had `net_weapon=0x0` at 72296.64 (5 s later, sender standing still); it arrived with the aim at
   72301.18. Same pattern in c93-07 in a car (weapon arrived when driving began). Likely cause: the client stops
   sending state while its "in the world" test is false, and the game's idle camera makes it false
   (`client-status.json` showed `in_world: false` for a standing player in earlier jobs). To confirm: log
   `in_world` beside each report.
2. **No gun on a body that is in a vehicle.** By design today (`p.vehicle.is_none()` guards `arm()` in
   dedicated.rs): `net_weapon` set, `body_shown=0` for the whole in-car phase, both directions.
3. **No aim pose.** `net_aiming=true` but the body's gun task stays off (A91; `REVIVED_AIM_TASK` was not on here).
4. **Body off by 3.6 m while the player aims standing still** (net -954.5,-1845.6; body -954.6,-1849.2 at 72301.18).
5. **Body went back into the car after its player got out**: at 72244.79 body on foot; at 72248.03 `net_vehicle=none`
   but `body_vehicle=bc7992d1` and the body back at the car.
6. **Binoculars show as a pistol.** The other player held binoculars (d5dc4865); the body got the stand-in pistol.
7. **Clock not synced and drifting.** `clock 12 0` in one game left the other at 20:57; untouched, the two clocks
   moved apart by 11-16 minutes within ten minutes of play.
8. **The viewer was thrown 330 m away with a one-hour clock jump** right after the sender's car appeared where the
   viewer stood (72374 -> 72378). Looks like a death and respawn caused by a car made on top of a player; the test's
   own watch warp put her there, so this needs a clean repeat before it counts.
9. `unarm` by command (SET_CURRENT_PED_WEAPON to unarmed) did not holster within 6 s; `leave_car` with
   CLEAR_PED_TASKS_IMMEDIATELY did not eject (TASK_LEAVE_VEHICLE flag 16 does).

### Not covered yet
Shots, damage, death and respawn between two games; world car with the slim-jim; a third vehicle type. The command
driver needs `shoot` and `hurt` commands for those.

### Third live session: c93-10 (DLL revived-0.0.49-c934, 20:13-20:17Z)
| Thing | Sender (game 1) | Other game | Verdict |
|---|---|---|---|
| Pistol drawn while standing | held df1f5308 at 72887.35 | `net_weapon=0xdf1f5308`, `body_shown=0x7f0243fe` at 72892.59 | verified (within 5 s; no finer sample) |
| **Switch to another gun** (`weapon a13bcf8e`, Assault Rifle) | held value 99099ecd | `net_weapon=0x99099ecd` arrives, but the body keeps the **pistol** (`body_weapon=0xdf1f5308`, `body_shown=0x7f0243fe`) | **gun type not shown**: the sender sends the held-object value, which the receiver can't map to a weapon, so every gun becomes the stand-in pistol (A98) |
| Death | `kill` at 72988.06 | `net_dead=true` at 72992.89, body's weapon dropped | **verified** |
| Respawn | at -1277.9,-1802.3 (clock +1 h) | body at -1277.9,-1802.3 | **verified** |
| Body position while the sender wandered and aimed | -983.5,-1870.8 | body 10-14 m away for 20 s (-982.0,-1861.2) | **wrong** (same family as problem 4) |

**A96 (standing player sends late) was not reproduced here.** With the old rule switched on (`strict on`) the
sender's `in_world` stayed true for 45 s of standing, and the pistol arrived normally. So the 5 s delay in c93-09
is real, but its cause is not proven: the idle or parked-car camera did not start in this run, and `enter_car`
from 7 m did not seat the player, so the parked-car case could not be forced. The code path exists
(`core/session.rs` returns before sending when `in_world` is false) and the fix in `real.rs` is in the tree, but
it stays **unverified** until a run shows `in_world=false` under `strict on` and a late update next to it.

Command notes: `enter_car` (SET_PED_INTO_VEHICLE) seated the player from 8.7 m in c93-09 and not from 7.2 m here;
`kill` works; `strict on|off` switches the old and new in_world rule at run time.

### A99: on-foot body correction, checked in c93-11 (DLL revived-0.0.49-c935, 20:27-20:29Z)
The tester's clue: pausing and unpausing "resyncs", and a standing player is seen walking around. Cause in the code:
an on-foot body was only ever given a nav task when more than 0.45 m from its goal. Nothing put a stuck body back,
and a body close to its goal had no task, so the game's ped AI moved it. Pausing rebuilds the bodies, hence the resync.

Fix (`dedicated.rs`, on by default, `REVIVED_FOOT_SYNC=0` turns it off): snap the body to its player when it stays
too far for too long, hold a standing player's body with `TASK_STAND_STILL` and the player's heading, and force the
aim heading only when the body is within 1 m.

| Case | Before (c93-09/10) | With the fix (c93-11, `err` in the other game's reports) |
|---|---|---|
| Player standing still, 21 s | body wandered; 3.6 m off while aiming, 10-14 m off for 20 s | **0.1 m in all 7 samples** |
| Player walking at 1.5-1.9 m/s | about 2 m behind | 1.3-2.3 m behind (normal following) |
| Player drifting at ~0.5 m/s after a walk | | 1.2-2.3 m off and not closing in 7 s: the first thresholds (1.5 m standing / 3.5 m moving) missed this |

Tuned after this run (in the tree, **not yet re-run**): allowed distance = 1.2 m + the player's speed; over that
for 2 s, or over 8 m at once, snaps the body. 6 snaps in 70 s were counted with the first thresholds; the tune
should mean fewer visible jumps when a player stops and no body left 2 m short.

## 2026-12-07 evening: gun type, clock, shots, parked cars (c93-12, c93-13, c93-14; two real games)

DLLs: c936 `31546dc1…950c`, c937 `022137d5…e09a`, c938 `72ce044b…0c04`. Runner 0.4.6 (live `fire NAME N [second]`).

**Time of day (A100) — verified.** The server already sent `Event::Clock { minutes }` every 30 s and the client
dropped it. Now the game side sets the title's clock when it is a minute or more from the server's (run on
between events at the measured rate). Every paired report in c93-12 and c93-14 shows the same `clock=` in both
games, within 0-2 minutes of `srv_clock` (c93-14: 14:35/14:35, 15:25/15:25, 15:31/15:31, 15:37/15:37, 15:44/15:44).
The title's own clock barely advances in this save, so it is set about every 4 s (`clock_sets`). Core hook: B115.

**Gun type (A98) — verified by numbers and one screenshot pair.** What the HUD/equip slot reports is not the
item hash: the slot getter (0xC173E0) returns `[[slot_obj+0x28]+0x20]`, the weapon info's own hash (Pistol
df1f5308, Assault Rifle 99099ecd, Shotgun 69cba836, Binoculars d5dc4865), and slot 1 is 0. The item hash a body
can be given sits at `slot_obj+0x20` (slot_obj = fn 0xC17420(slots, 0)): df1f5308 -> 7f0243fe, 99099ecd ->
a13bcf8e, 69cba836 -> e33bf980, d5dc4865 -> 362c337e. The sender now puts the item hash on the wire. In the other
game the body's own slot then read df1f5308 with the pistol and 99099ecd with the rifle (before: always the
stand-in pistol), and the screenshot pair shows a long gun in the body's hands. Not settled: the shotgun report
still read the rifle's value on the body 6 s after the switch (it may need longer, or the swap between two long
guns fails); binoculars arrive as item 362c337e and are shown as whatever that item is.

**Shots — verified with real input.** The tester was playing game 1 during c93-14 (rifle and shotgun fire, 2
stars, then killed). `shots_sent=144` in game 1 and `shots_played=144` in game 2; `net_dead=true` arrived. Shot
detection only started working with the item hash: it looks the ammo up by item, and the old HUD value found
none, so **no shot was ever sent from a real game before this build**. One screenshot shows the body with the
gun raised (aim task on, `REVIVED_AIM_TASK=1`) and one shows a tracer from the zero-damage bullet.

**Parked cars (A101) — verified in the inner area, one crash on the way.**
- Baseline, no sync (c93-12, both players within 6 m of each other): parked cars differ between the two games.
  Of the host's 9 still cars within 30 m, 2 have the same model at the same spot in the other game; within 45 m, 5 of 18.
- c937 (first version): the other game crashed about 1 s after the host player stepped out of their car; a
  parked copy was made inside the car they had just left. c938 never places a copy within 5 m of a car a
  player drives, left or has used, nor within 4 m of a player or body, and makes one car per 250 ms at most.
  The exact repeat (host player leaves a car) has not been run on c938 yet.
- c938 (c93-14): within 30 m, 12 of the host's 13 still cars stand in the other game with the same model at
  the same spot, and the other game has no still car there that the host lacks. Within 45 m 15 of 19 (the
  report holds the 48 nearest entities, traffic first, so the outer ring is not covered yet).
  Counters in the other game after ~4 min: made 27, used its own matching car 71 times, cleared 22 of its own,
  forgot 56 (entries drop out of the 48 and come back; that churn should be cut).
- Limits: 48 entities per report shared with traffic and drivers; flag bit 6 is local until the protocol names
  it; the host is whoever the server picked; story-critical parked cars could be cleared.

## 2026-12-07 late: jump/climb/height, gun re-check, leave-car repeat, traffic (c93-15, c93-16)

DLLs: c939 `a7259602…20dd`, c940 `082cab69…10ba` (c940 = c939 + crash breadcrumb `crumb=` in the status line).

**Standing on a car (A102) — verified by numbers.** c93-16: the host player was put on the roof of a car
(z 3.9, ground 2.6). In the other game their body went from z 2.6 to z 3.9 at the same spot (0.1 m off) after
one height fix and stayed there for the remaining 30 s (it stands on that game's copy of the car; no pin
needed). c93-15, tester playing: player on a car at z 4.0, body at z 3.7. Before this build the body stayed
on the ground. The screenshot of game 2 was a close-up idle camera and shows nothing useful.
**Jump and climb flags.** c93-15: the jump flag arrived (`net jump=1`) and the body was given the jump task
once; the tester's climbs gave the body the climb task 3 times. c93-16: a scripted jump on the host did not
set the flag (the task did not start), so one of two. What the jump looks like on the body is not checked.
**Crouch:** flag and duck task are in, nothing measured (no way to crouch from a script yet; IS_PED_DUCKING is
an inferred name).

**Gun switching (A98) — verified.** c93-16, 7 s after each switch the body's own slot read the right gun:
shotgun 69cba836, rifle 99099ecd, pistol df1f5308, with no retries needed (c938 had left the rifle in hand
after a switch to the shotgun; bodies are now also told through SET_CURRENT_PED_WEAPON, as the local player is).

**Leave-car case on the parked sync — passed once.** c93-16: host player left their car, game 2 kept running
(c937 crashed there).

**Open: one crash of game 2 in c93-15.** Null write inside the title (larp image +0x2215c35), game thread
stopped about when the host player had died and respawned 300 m away and a `cars 150` list was due in game 2.
`cars 150` ran three times in c93-16 without trouble, so it is not that. c940 names the step in the status line
if it happens again.

**Traffic.** The host player sees no change by design: the host's own traffic is the truth, the other games get
copies. Around the test spot the host had 0-1 moving cars in the nearest 24; the one that moved (4 m/s) had a
copy within 1 m at the same speed in the other game, and the other game had no moving cars of its own. Not
measured yet: a busy road, and how copies look while turning or braking.

**Seen in a host screenshot:** a white parked car tipped on its side next to the other player's car copy: the
copy of a player's car is still put on top of a host car there (A95).

## 2026-12-07 evening 2: world-car entry, parked rotation, traffic error, the game-2 stop (c93-18, DLL c942 `8d00b7bb…46cb`)

- **Host enters a world (parked) car — verified.** Host got into 504cb073, 5 m away. In the other game that
  player's car is the parked copy already standing there (`adopted=true`), one car at the spot, and after a 20 m
  drive the body's car was 0.3 m from the host's. No second car, nothing tipped.
- **Parked cars, sent in rotation.** One minute into the session: within 30 m 8 of 8 host cars have the same
  model at the same spot in the other game, 45 m 13/14, 60 m 21/24, 90 m 44/58 (still filling, one new car per
  250 ms). Other game's extras: 0 / 2 / 2 / 6.
- **Traffic copies at a busy road (first numbers).** Host at the hospital spawn saw 10-23 moving cars. The other
  game's one sample: 4 copies, 0.9-2.9 m from where the host said they were at 13-19 m/s (about 0.15 s behind).
- **New bug, fixed in c943:** a car a player left got a second, traffic copy on top once the host's scan saw
  it move. Traffic copies are no longer made within 5 m of a player's car or left car.
- **The game-2 stop is the title's own watchdog.** larp's image offsets are the game's RVAs: 0x2215C35 is
  `mov dword ptr [0], 0` inside a thread loop (fn 0x2215A60) that sleeps 1000 ms and aborts when the main thread
  stops answering. Our tick had returned (`crumb=out`), so the main thread hung in the title's code. Both times
  (c93-15, c93-18) it was within seconds of the host dying and respawning 320 m away at a busy road, when the
  other game warped its player there (test watch step) and got 9 traffic copies at once. c93-19 separates the two.

## 2026-12-07 night: the busy-road stop, narrowed (c93-19 .. c93-25, DLLs c943 .. c949)

Setup each time: host dies, respawns 320 m away at a hospital road (10-25 moving cars), the other game's player
is moved there with ambient off, then parts are switched on (`ambient`, `amb parked|traffic|clear|steer|spin`).

| Session | What was on in game 2 | Result |
|---|---|---|
| c93-19 | stayed put, then warp there, ambient off | fine (42 s, 45 s) |
| c93-19 | everything | main thread stopped in < 5 s (8 traffic copies, 19 made / 11 removed in 4 s) |
| c93-20 | parked copies only | fine 50 s |
| c93-20 | + clearing own cars (90 traffic, 104 parked removed) | fine 50 s |
| c93-20 | + traffic copies, 1 per 300 ms, 3 s timeout | stopped after ~10 s (10-11 copies) |
| c93-21 | traffic copies made but never steered | stopped after ~12 s (12 copies) |
| c93-24 | copies never deleted younger than 5 s, records carry pool generation | stopped after ~32 s (7-10 copies) |
| c93-25 | + copies marked as mission entities | stopped after ~30 s (10-14 copies) |

- **It is the traffic copies**, not the warp, not parked copies, not clearing, not the steering. The stop is the
  title's watchdog (0x2215C35) after its main thread hangs outside our tick.
- **Still open.** Not deleting young copies made it last 3 times longer; marking them as mission entities
  changed nothing. Not tried: the copies' models (all ordinary cars so far), fewer copies (2-4 ran for 25
  minutes at the quiet spot), making them away from the road and moving them in, a driver in each.
- **Tracking while it runs is good:** c93-25, 7 samples of 10-14 copies: mean distance from the host's cars
  0.82 m (median 0.76 m) at up to 20 m/s. c93-20: 0.5-0.7 m.
- **Two load crashes on the way (c93-22, c93-23; null reads at 0x4F2A17C, 0x50B42E7):** both players load the
  same save at the same spot, the other player's car was made inside the local car, and c946/c947 left it
  standing for 5 s instead of deleting it at once. c948: a player's car is never made within 3 m of the local
  player or 3.5 m of their car, and cars waiting for deletion are lifted 300 m up. Loads are fine again
  (c93-24, c93-25).
- Ambient sync stays off by default (REVIVED_AMBIENT), so ordinary sessions are not exposed to this.

## 2026-12-07 night 2: shots and aim follow the camera (A105; c93-26, c93-27, c93-28; DLLs c950-c952)

**Cause found.** The sender built every shot from the body's heading, flat (`[-sin h, cos h, 0]`), not from the
camera, and nothing on the wire said where a player aims beyond their body heading. The aim pose task was
opt-in and aimed flat along the heading.

**Now.** While aiming, `heading` carries the camera yaw and the unused `armor` byte the camera pitch (B117 asks
for a proper field). A shot's direction is from the shooter's chest to the point 60 m along the camera's view.
The body's aim task is on by default (`REVIVED_AIM_TASK=0` turns it off) and aims at that point.

**Measured between two real games.**
- Aim: host camera yaw 55, pitch 3 -> other game yaw 55, pitch 4, body heading 55 (c93-26); yaw -66/-11 ->
  -66/-11 (c93-27); -34/-8 -> -34/-9 (c93-28). The other direction, with the tester aiming in game 2:
  -151/-19 -> -151/-19.
- Shot: direction -0.82, 0.58, 0.05 and end point -997.8, -1805.4, 6.5 identical in both games (c93-26).
- Aim pose: c950 restarted the task every 0.4 s and the pistol stayed low; c951 restarted only when the aim
  point moved, but the body stood with its arms down and its slot read unarmed: for a standing player the
  go-to-while-aiming task ends at once (goal = where it stands; this build has no aim-at-coord task) and the
  A99 stand-still task replaced it. c952: no stand-still task while the player aims, and a standing body gets a
  goal 4 m ahead with move ratio 0. Result: the body's gun task was active at both checks 6 s apart, pistol in
  hand, 0.0 m from its player; a host screenshot shows the other player's body in an aiming stance, gun
  pointing forward and down (their camera was pitched down).
**Not checked yet:** how exact the pose's direction looks, aiming while walking, long guns, shots fired by a
real click with this build, aiming from a car.

## 2026-12-08 01:08Z: first packed, scripted session (c93-30; DLL c954 `00ffdecb…1261`, server/bot bin c953, runner 0.4.7)

How it ran: both command files and `live.txt` written once, 30 s after the job started. `ready` held each
script until the other player's body existed, `align 20` set a common time zero, `until T` kept the two in
step, and the runner's `on LABEL` lines took screenshots at the right steps. Windows side by side, 1720x1392
each. (c93-29 had failed: the a90 server on the PC rejected every datagram carrying `Event::AmbientOutfit`
and timed both players out. Server and bot rebuilt.)

| Check | Result |
|---|---|
| Parked cars, at the start | within 30 m 10/10, 45 m 18/18, 60 m 24/25, 90 m 52/60 host cars present with the same model at the same spot |
| Ped copies, quiet spot (REVIVED_AMBIENT_PEDS=1 both) | 16-17 copies, mean 0.07-0.14 m from the host's peds, worst 1.2 m |
| Ped copies, busy road | 5-16 copies, mean 0.4-1.9 m, worst 7.7 m |
| Scripted shots | 3 + 3 sent, 6 played, same end point in both games; bodies did not really fire (`bodies_fired_real=0`) |
| Walking error | 0.4-1.0 m at 1.4-1.5 m/s |
| Standing on a car | host z 3.9, body z 4.3, 0.0 m off horizontally, pinned (0.4 m too high) |
| World-car entry and drive | body in the parked copy (adopted), 0.1 m off; 0.9 m after the drive |
| Host dies, other player walking | other game's player kept 1.35-1.69 m/s for the 12 s after the kill: not slowed |
| Busy road, traffic copies capped | frozen about 32 s after arriving with 4-6 copies and none made after the first seconds |

Did not work in this session: `aim on` (simulate aiming) and the real right-click both left the aim camera
off in game 1 (they worked in c93-26..28), so the aim pose, real shots and aim-while-walking were not
exercised; the scripted `jump` did not start a jump.

## c93-31..41 (2026-12-07 evening): the freeze, NPCs, weather
Two real games each time, the hospital road after the host's respawn. Details in
`a106-pending-set-overflow.md` and `a112-npc-reader.md`.

| job | build | ran | what it showed |
|---|---|---|---|
| c93-31..34 | 0.0.49/50 | froze 30-60 s in | stall sampler chains: workers stuck on the world entity manager's object lock, nobody holding it |
| c93-35 | 0.0.51 | 305 s | freeze gone: 298 vehicles made, pending set 0-2 (drop mode, then the title's post-create) |
| c93-36 | 0.0.52 | host down at the first NPC scan | the title's GET_ITEM_INTERACTION_STATE on a ped without a task component |
| c93-37 | 0.0.53 | 210 s | first NPC scans (pairs, items, scenarios, pace); a kill on game 2 reached the host; host down in the title's SetHealth on a far ped without a health component |
| c93-38 | 0.0.54 | 330 s | knock-outs both ways; copies' own task lists; health 0 does nothing to a downed ped |
| c93-39 | 0.0.55 | 310 s | downed state (4) as the flag, forced death for downed NPCs (4 of 4 applied); copies out of cars when the original walks (ped warps 1353 → 82); with the test's repositioning off player 2 still moved 21 m and 17 m in single 10 s spans |
| c93-40 | 0.0.56 | 300 s | traffic copies hold for the local player: player 2 moved 0.0 m in 21 of 26 spans, largest 6.9 m (the yield counter read 0, so the cause is not proven); player 2 died once after a kill round |
| c93-41 | 0.0.57 | 310 s | weather: the host's state (types and blend) on game 2 within one 10 s sample, three changes; player 2 0.0-0.1 m in 21 of 26 spans, largest 7.3 m; scenario mimic on by default, 20 started; pending sets 0, 159 vehicles finished |
| c93-42 | 0.0.58 | 310 s | up to 40 walker copies (was 16): the host had 81-85 peds on foot within 100 m, game 2 held 40-42 copies at 0.6-0.9 m mean; player 2 slid 8-11 m in four 10 s spans with no jolt counted |
| c93-43 | 0.0.59 | 310 s | 40-51 copies; player 2 moved 1.8, 1.3 and 3.1 m in three spans, 0.0-0.1 m in the other 23. The per-tick count: 94 ticks moving, a ped copy within 1.3 m in 11, a car copy within 3.5 m in 18, neither in 65. The no-collision call never ran (`no_collide_ticks=0`: the native was not found in the running game's index), so the calmer run is not explained by it |

Open after these runs: what moves a standing player (not proven), parked cars differing between screens (the
tester, 22:05; last measured 52 of 60 within 90 m in c93-30, not re-measured since), clothing (below).

Clothing through these runs: copies wear 65-90 % of the original's items at any moment, 0-8 of 10 complete
(item-by-item streaming; see task A115 for the preset route).

## c93-45 (0.0.61, 2026-12-07): vehicle part states; the health scale bug

- Doors: the host opened doors 0 and 2 of the nearest empty vehicle (key 008c); game 2's copy read `01` then
  `05` (doors open), and `00` after the host's repair. Door sync works for ambient vehicles.
- `door break` (SET_VEHICLE_DOOR_BROKEN) did nothing on the host: the read stayed `00` broken. Not solved.
- **Bug (the tester saw it: "vehicles are all smashed up in client side, host side they appear fine").** Every
  vehicle read body 00 and engine 00 on both games. Read in the title: GET_VEHICLE_BODY_HEALTH (fn 0x1A9C9C0)
  and GET_VEHICLE_ENGINE_HEALTH (fn 0x1733D60) return 1.0 minus a damage attribute (0x7570E9F7 / 0xC647B0E0);
  the setters (fn 0x4A9EE20 / 0x4A9D900) store 1.0 minus the value. Health runs 0..1, not 0..1000 as 0.0.61
  assumed: it rounded 1.0/4 to 0 and applied "health 0" to every copy. Fixed in 0.0.62 (value x 250 on the
  wire); the server floor went to 0.0.62 so a 0.0.61 client can't do it to others.
- Windows: the host reads `30` on every vehicle (windows 4 and 5 "not intact": they don't exist); one copy read
  `3f` (all gone) while the host's read `30`.
- Parked within 90 m (same model and place): P1 25/26/31 cars, P2 29/26/35.
- Game 2's main thread stopped at 476 s (after the script) with the pending sets at 0/100; the title's
  watchdog ended it at 0x2215C35. Not the pending-set overflow. Cause unknown; 0.0.61 had set engine health 0 on
  every copy by then. Watch for it in 0.0.62 runs.

## c93-46 (0.0.62, 2026-12-07): area hosting (A118) and the health scale fix

- Health: every vehicle and copy reads body `fa` engine `fa` (250 = full) on both games. Fixed.
- **Host leaves (t=40, respawn 320 m away).** Server: `world #3 hosts its own area`. Game 2 took over 31 walkers,
  3 drivers, 6 peds in a scenario, 3 traffic cars and 39 parked cars. Peds on foot within 100 m of game 2:
  37 before, 52 / 61 / 52 / 50 at 6 / 14 / 34 / 54 s after (the title adds its own); 39 of the 40 taken peds
  still alive 54 s later. Their task lists changed from the copy's (33, 264, 357) to the title's wander set
  (12, 238, 240, 255), walking 1.1-1.8 m/s; scenario tasks (113, 114, 116, 163, 164) stayed.
- **Meeting again.** At t=100 game 2 was moved to game 1 by the menu's long teleport (not part of the script;
  a key press in that window), so game 2 was the one that moved: `world #3 follows #1`, its taken NPCs were
  removed (142) and game 1's arrived as copies (41 peds, 3-9 cars, 20-27 parked). The planned direction (game 1
  returns and follows game 2) was therefore not measured. Game 1's own watch step then warped it away and back
  within 2 s; the server followed both changes.
- **Follower leaves (t=180, game 2 dies, respawns 290 m away at another hospital).** Game 2 took over 36
  walkers, 3 drivers, 5 cars, 34 parked where it died, and dropped the ones farther than 250 m after the
  respawn (11 peds, 5 cars left in range).
- Both games ran to the end of the script; pending sets 0-2/100.
- Not measured: a third player in the area while the host changes (its copies are dropped and remade under
  the new host's keys), and host returning to a place another player kept.

## c93-47 (0.0.63 c970, 2026-12-07): vehicle presets, police, and a server bug found on the way

- **Server bug (the cause of "host has NPCs the players lack" and of parked cars missing, at least in part).**
  A host's keys are the low 16 bits of its entity ids. Peds and vehicles are numbered separately by the title
  (the id's type bits differ: 0x60000 peds, 0x40000 vehicles; the index is the low 17 bits). In this run the
  host had ped 0x0018 and vehicle 0x0018, ped 0x0019 and vehicle 0x0019 at the same time. The server kept
  entities by key alone, so one of each pair overwrote the other on every report. Fixed in c971: the store is
  keyed by (kind, key). Not yet measured how many pairs collide in a busy area.
- **Vehicle look.** The title's own traffic and parked vehicles have preset 0 at appearance component +0x2E4;
  only the save's own car has one (33a36a69). Our copies get the model's default preset from the post-create
  step, which is why they look different. The look is the list of fitted items (component +0x304 count,
  +0x308 pointers, hash at +0x20): two host cars of model c0867be1 had different lists. c971 sends the list
  (Event 19) and applies the difference with the title's add/remove item natives (0xF8D9720AB9633C40 →
  fn 0x3D1E490, 0xBAF45734DD937C4E → fn 0x3D1E200: the two calls its preset code makes per item).
  `GET_VEHICLE_COLOURS` in the native DB is not about paint (it returns two vectors from the entity matrix).
- **Police.** No ped near the host had relationship group 0xA49E591C ("COP") until 70 s after `wanted 2`;
  then 4 did. They never had a weapon the readers could see (host_armed 0, 0 shots). The host heard game 2's
  wanted level and sent the one police ped on foot after game 2's body 9 times; its target never became the
  body. The host was moved 320 m during the run (wanted level gone afterwards): arrested, most likely.
- `CLEAR_PLAYER_WANTED_LEVEL` with the player ped's handle did not clear the level.

## c93-48 / c93-49 (0.0.63 c971, c972; 2026-12-07 night)

- **Vehicle parts (A114): works.** The host sent 177-183 part lists; game 2 had 49 copies with a list: 45 with
  exactly the host's parts in c93-48 (the other 4 lacked 7 parts in all), **52 of 52 and 48 of 48 in c93-49**.
  A car has 130-156 fitted items; about 5,000 add/remove calls bring a street of copies into line in the first
  half minute. This is variant, paint and customisation in one: the title has no separate paint value.
- **Clothes (A115): not solved, cause narrowed.** The script command OUTFIT_ADD_ITEM refused 324 items
  (fn 0x1D8E120: an item with an owner-specific variant entry is taken only if that owner is on a list the
  title fills for two hard-coded keys). Writing the list into the outfit directly (capacity +0x48, count +0x4C,
  pairs +0x50, the title's allocator) put all items in (0 refusals) but the copy still wore 96 of 188: the two
  generic items at the start and the generic tail stay, the model's own items in the middle do not. The title's
  capture (fn 0x1AD8E10) resolves a ped's items under a key computed from the ped's clothing component
  (fn 0x537E320 over +0x154/+0x158 of the component from fn 0x50A16E0). Next: read that key on a real ped and
  on a copy; if a copy has none, find the spawn step that sets it (as the vehicle post-create step was).
- **Police (A116).** Relationship group 0xA49E591C marks them (0 before a wanted level, 4-10 within 60 m
  after). While they sit in a car they have no health component, which is why the first scans found none. The
  one officer on foot near the host had no weapon the readers could see (hud = unarmed) and the host as
  target. No armed NPC was seen in these runs, so weapon, aim and shot sync for NPCs is **untested**.
- **A copy going limp knocked the host's ped out.** The officer's copy on game 2 went into a ragdoll, game 2
  reported it "down", the host knocked the real officer out for 20 s. Now only the title's downed state or
  writhing is reported.
- Peds on foot within 100 m: host 62-66, game 2 40-52 with the 40-copy cap; cap raised to 60 in c973.

## c93-50 (0.0.63 c973, 2026-12-08 00:10)

- Peds on foot within 100 m: host 59, game 2 49-55 (40-46 with the old cap and the key collisions).
- Vehicle parts: 55 of 59 copies exactly as the host's (the other 4 lack 1 part each).
- Police: the 10 officers on foot around the host (6-16 m) have **no health component** either, so the check
  that was meant to skip far, simplified peds also skipped them; weapon and target were not read. c974 reads
  them (the target native needs the task component only, the shooting native checks its own).
- The host heard game 2's wanted level and sent officers after game 2's body 23 times (once per officer and
  20 s). Not known whether they then attacked it.
- With wanted level 4 and standing still the host was arrested at about t=135 and put at the police station
  320 m away; game 2 took the area over, police included: there the reader found **2 armed officers** (weapon
  298d4e30), so the weapon reader works on police.
- On game 2's screen the host's car lay on its side at t=130; not checked against the host's screen (the
  host showed the arrest).
- Both games ran to the end.

## c93-51 (0.0.63 c974 = the released build, 2026-12-08 00:25): NPC guns on the copies

- Host, wanted level 4, t=90-100: 5-6 officers on foot 11-29 m away with a weapon in hand (item 298d4e30 or
  5875b5dc), the host as target, flags combat + aiming + police; more armed ones in cars.
- **Game 2 at the same time: 5 copies holding the same weapon as their original** (`copy_holds` equals the
  host's item hash for each key; the weapon reader on the copies says the same), target = the host's player
  id, 61-101 aim tasks given. Two newer entries had not drawn yet.
- No officer fired in the window (shots 0 on the host), so playing NPC shots on the copies is still untested.
- The host was arrested at about t=105 again. Its order to the officers to go after game 2's body (8 sent when
  game 2's wanted level arrived) came right before that; its effect was not seen.
- After the arrest game 2 took the area over with the police in it and read 8 armed officers of its own.
- Both games ran to the end.

## c93-52 (0.0.64 c975, 2026-12-08 06:50 local): a wanted follower, and the host firing at police

- **A follower with wanted level 3 for 90 s: no police anywhere.** Its own game made none (0 peds of its own
  within 60 m, its population is switched off while it follows) and the host's game has no reason to send
  any. This is the tester's "police don't target the client". The host only hears the level.
- Host wanted 2: 4 officers arrived, 3 armed (item 5875b5dc), target the host, flags combat + aiming + police;
  game 2's copies held the same item, 42-84 aim tasks.
- The host's test shots (3 x 6, fixed direction) did not make them fire: shots seen 0. The host was arrested
  about 90 s after the wanted level, standing still. NPC shot playback remains unmeasured.
- The host's order to its officers to go for game 2's body (8 sent) changed nothing visible: their target
  stayed the host.
- After the host's arrest game 2 hosted the area, with the officers in it as its own, and was arrested by
  them (its level 3 was still there: `CLEAR_PLAYER_WANTED_LEVEL` does not clear it). So police do act on a
  player when that player's game hosts. c976 builds on that: a wanted player hosts its area.
- The runner had stopped at 02:30 local (no heartbeat, no window); started again through the desktop link.

## c93-53 (0.0.64 c976, 2026-12-08 07:00 local): a wanted follower becomes the host — and the old host's game crashed

- t=40, game 2 (follower) gets wanted level 3. Server log within the same second: `world #1 follows #3`,
  `#3 hosts its own area`. The swap itself works as designed.
- **Game 1 went down less than a second later**: first-chance 0xC0000005 at larp image+0x44F41A4, read of
  address 0xE5D; caller image+0x44C0729 (inside native IS_PED_IN_WRITHE, rva 0x44C06E0), called from
  revived-0.0.64-c976.dll. The title's worker (fn 0x44F4190) does `call 0x4FA1860; mov al, [rax+0xE5D]`: the
  component lookup's result is used unchecked. Some ped of game 1 that had just become a copy has no such
  component (a far, simplified ped). The same lookup is null-checked by IS_PED_SHOOTING (fn 0x2144960).
- Fix (c977): the three writhe queries ask only peds that have the component (`ped_has_writhe`), and a ped
  is taken over as a copy only with every component the copy code reads (`ped_claimable`: tasks, 0x4FA1860,
  and the two the task helper fn 0x1A5F680 and CLEAR_PED_TASKS_IMMEDIATELY's worker use unchecked).
- An audit of all 87 natives the mod calls (a script over the exe: component lookups whose result is read
  with no test in the native's worker, two calls deep) flags, besides this one: the task-component readers
  (GET_CURRENT_TARGET_FOR_PED, GET_ITEM_INTERACTION_STATE, TASK_KNOCKED_OUT, scenario start, the two
  entering-vehicle queries; lookup fn 0x4DA10F0, behind `ped_has_tasks` or asked about the player only),
  the task-giving helper every TASK_* native goes through (fn 0x1A5F680 reads the component of fn 0x4E371C0
  unchecked at 0x1A5F984) and CLEAR_PED_TASKS_IMMEDIATELY (fn 0x4E59150 at 0x44CBD8). Those last two were
  only ever used on copies the mod spawned itself (no fault in dozens of runs); peds taken over from the
  title are new in c976 and are now checked for all of them before they are taken, and again before the
  wander task when copies are kept as own NPCs.
- Before the crash: the host had 63-64 peds on foot. `cloth`: copies have the same body count and kind as the
  title's own peds (bodies=1 kind=0) but fewer equipped item instances (15 of 30, 29 of 39, 35 of 46, 28 of
  28) — so the missing clothes are missing items, not a wrong body kind.

## c93-54 (0.0.64 c977, 2026-12-08 07:08 local): the swap without the crash; police go after the wanted client

- t=40 game 2 gets wanted level 3; server: `#1 follows #3`, `#3 hosts its own area`. **No crash.** Game 1's
  area line: handbacks=1, claimed_peds=6, claimed_cars=2, 60 copies; its ped count went 62 -> 99 for a few
  seconds (its own 60 next to the new copies) and was back at 60 twenty seconds later. Only 6 of 60 of its
  own peds were matched to the new host's (same model within 3 m): the rest were replaced.
- **Police now go after the wanted client.** Game 2 (hosting since the swap) had 4-6 officers of its own
  30-40 s later, armed (items 5875b5dc, 298d4e30), target = game 2's player. Game 1 showed 4 copies holding
  the same weapon, target player 3, 20-67 aim tasks.
- Still no officer fired (shots seen 0 on both games), also after game 2 fired 6 real shots at t=90. Game 2
  was arrested about 75 s after its wanted level.
- **Game 1 got a wanted level of its own (1 at t=100, 2 at t=120) without doing anything**, ten seconds after
  game 2's real shots were played on its screen. When game 2's level went to 0 (arrest) the server made game
  1 the host (it was the wanted one), its officers arrested it too and moved it 320 m. To check in c93-55:
  does watching another player's shots give the watcher a wanted level?
- Clothes with the 8 s outfit keep: no change (copies 40/29/35/12/30/17 equipped items against the
  originals' 52/39/46/29/45/34; 248 adds refused; one sampled copy had 17 of its original's 34 items). After
  the swap game 2's own peds included one with no body at all (bodies=0, equipped=0) and one with 3 items:
  copies it had never dressed, kept as its own NPCs and passed on to game 1 as such. These are the tester's
  "missing bodies, only accessories" and "just loaded as a LOD model" (2026-12-08 07:14).
- **Why half the items never take (read from the exe):** an item variant can carry the property 0x92F4B557,
  "fits body X" (fn 0x3E49960(hash, variant, 0) returns it; the body key is at +8). The add-item command
  (fn 0x1D8E120) refuses such an item unless its body key is on the list at 0x78A94E0 (count 0x78A94DC), and
  the outfit request (fn 0x27993D0 -> 0x27743B0 -> 0x5BEF260) hands that same list to the resolver as
  property 0xA08F1B32 — which is why writing the items straight into the outfit (c93-49) changed nothing.
  The title only puts two bodies on the list: fn 0x2773FF0, for the keys 0x72B3FF4 and 0xD058819F (its two
  lead characters), through the list's add fn 0x2776A40; fn 0x27744E0 / 0x27745D0 take them off again.
  c978 adds the body key of every item it is about to put on a copy.
- The run ended at t=160: game 1's larp lost its GPU device ("host GPU device removed"; two games at 12-14
  fps each). Not a mod fault; result reason `larp_exited_`.

## c93-55 (0.0.64 c978, 2026-12-08 07:28 local): the allow list is not it; shots were never seen

- Clothes: `bodies_allowed=0 items_bound=3` — only 3 of some 1500 items carry the "fits body" property, so
  the allow list (c93-54 notes) is not why items go missing. Copies still wore 951 of 1593 items (52
  compared, 4 exact); 4-5 copies had under 10 items (the original 24-26): the bare NPC in the tester's
  screenshot of 07:32 was one of them. `adds_refused` counts mostly harmless "already in the outfit" answers.
- The title's own peds far from the host have no body either: `cloth own within_100m=68 no_body=10` on the
  host. A copy of such a ped has nothing to wear until the host's ped gets its clothes; c978 keeps it hidden
  and the host sends the outfit again when it changes (48 re-sent by the end of the run).
- Police fire: 45 fire tasks on game 2's copies, `copy_shooting_ticks=0` — but **`self_shooting_ticks=0` on
  game 1 too, although it fired 6 real shots**: the title's IS_PED_SHOOTING flag is up for one frame and
  the per-tick query never sees it. So the host never saw an officer fire in any run so far; nothing about
  shots ever reached a follower. (c979 counts shots by the drop in the ped's ammo instead.)
- **A player who only watches gets a wanted level:** game 2 had 2, then 3, from t=90, before game 1 had fired
  a real shot (its first `fire` was not sent, the window was not in front), with 4 armed police copies
  around it. Same in c93-51 and c93-54. The mod sets no wanted level; the title does it on its own once
  armed police copies stand near the player. Open.
- Run ended at 401 s (`larp_exited_`).

## c93-56 (0.0.64 c979, 2026-12-08 07:40 local): what an outfit holds; officers' shots seen by ammo

- `outfitdump` on the host: besides its items an outfit captured from a ped holds one 12-byte **asset
  reference** (the outfit asset the title dressed that ped from: three words, e.g. a47605d3.5be93524.ff070404;
  two peds of model 16d4dbc0 had 30799ed4 and 55bc59e1 with 39 and 46 items), a float (0.973-1.055, the
  ped's scale) and one property (5c6a2490 -> b2f35c25). Only the items were ever sent.
- c979 wrote the reference and the float into the copy's own outfit, as the capture does. **Game 2 went down
  about ten seconds after it entered the world** (12 copies dressed): 0xC0000005 at image+0x50B42E7 (the A107 address, seen before without this change), read of
  address 0, in a title worker thread (stack 0xC207E6, 0xC205C5, 0xC204D2, 0x256FB83). That way of passing
  the reference is off again (opt-in `REVIVED_OUTFIT_REFS=1`).
- **Officers' shots are seen now.** Game 1 alone, wanted 4, fired at the police at t=80: between t=80 and
  t=90 the ammo of 5 officers dropped by 53 rounds in all (28, 16, 4, 3, 2), all counted (`by_ammo=53`).
  The player was down ten seconds later.

## c93-57 (0.0.64 c980, 2026-12-08 07:48 local): copies dressed from the original's outfit asset — exact

The title's own way of dressing a ped it has just made: stream the outfit asset behind the 12-byte reference
(`OutfitRef_Stream`, fn 0x7A0E80: out, reference, owner 6, 16 zero bytes, two empty completion functors; the
request id is the reference itself), wait for OUTFIT_REQUEST_IS_LOADED, then PED_APPLY_OUTFIT_REQUEST. A/B on
game 2 by key parity:

| | copies compared | exactly the original's outfit | items original / copy / shared |
|---|---|---|---|
| asset alone (even keys), t=27 | 23 | **22** | 738 / 738 / 737 |
| asset, then the loose items (odd keys), t=27 | 18 | 7 | 550 / 396 / 396 |
| asset alone, t=110 | 22 | **21** | 724 / 724 / 723 |
| items only (c93-55, 0.0.63's way) | 52 | 4 | 1593 / 951 / 951 |

- The asset carries everything: body, base clothes, the ped's scale (copy 0.973 = original 0.973). Applying
  the item outfit afterwards replaces it with the half that resolves. c981 uses the asset alone.
- 105-113 references streamed, 102-110 applied, none given up; no crash in 5 minutes with two games.
- A ped the host has far from its player has no body and no reference yet (host: 23 of 60 within 100 m at
  t=26, 0 of 26 at t=110): 19-30 copies had nothing from the host and stayed hidden. c981 gives such a copy
  one of its model's own outfits (`Ped_BuildDefaultOutfitRef`) when it is within 75 m of the player, until
  the host's arrives.
- One ped had a second reference (7f16cd91.44e21c90.ff030401, kind 1: a single item); only the first is used.
- Police fire, host side: 117 shots counted by ammo between t=70 and t=110, sent on; game 2 heard 231
  updates, played the bullets and gave 151 fire tasks. Whether the copies visibly fire is not shown by this
  run (game 2's camera was on the ground behind a car; the title's "is shooting" query cannot be used).
- Game 2 kept wanted level 0 this time while standing among the armed copies (c93-51/54/55: 1-3).
- Not released by us yet: the stream requests we make (one per copy).

## c93-58 (0.0.64 c981, 2026-12-08 07:56 local): clothes identical, officers' shots played, watcher not wanted

Ran to the end (`live_end`, 335 s).
- **Clothes: every compared copy wore exactly its original's outfit**: 36 of 36 right after game 2 entered
  the world (1207 of 1207 items), 32 of 32 at t=27, 36 of 36 at t=47, 36 of 36 at t=103, 14 of 15 at t=143.
  No copy with under 10 items in any reading (c93-55: 4-6). 12-30 copies wore a provisional outfit of their
  model because the host had none for them yet. Copies with no body: only ones over 75 m away, as many as
  the host has itself (game 2: 16-18, host: 17 of 62 within 100 m).
- **Police fire:** the host counted 109 officers' shots by ammo (t=80 to t=120); game 2 played 109 and gave
  87 fire tasks; 8 copies armed, 150-226 aim tasks. A screenshot from game 2 at t=120 shows a police copy in
  full uniform a few metres from the camera; a still cannot show whether it plays the firing animation.
- **The watcher stayed at wanted level 0** (cap applied once) while the host had 4.
- After the host was arrested the server made game 2 the host for 11 s and back (game 1 was moved 300 m).

## c93-59 (0.0.64 release: client c981, server c982 with floor 0.0.64, 2026-12-08 08:05 local)

Release check, same script as c93-58; ran to the end (`live_end`).
- Clothes: 35 of 35, 33 of 33, 36 of 36 and 43 of 43 compared copies identical to their originals (1079,
  1006, 1091 and 1313 items, all shared); no copy with under 10 items.
- Police: 99 officers' shots counted on the host, 94 played on game 2 (the rest fell after game 2's copies
  were gone), 61 fire tasks; the watcher stayed at wanted level 0.
- Release ZIP: `Downloads\revived\release-0.0.64\ReVIved-0.0.64-Multiplayer-Windows.zip`, sha256
  `62dd4f729141e37321af1df08c84691f6a415dc0b6fd13cd65a75700f5075f48` (verified on the PC); client DLL
  `5dd44a31…e39d`, server `6bd50f59…69f3`.

## c93-60 / c93-61 / c93-62 (0.0.65 c983-c985, 2026-12-08 08:20-08:40 local): the area changes hands; top bar

Game 2 (follower) gets wanted level 3 and becomes the host; game 1 stops hosting with about 60 pedestrians.
- **Why only 6 of 60 were kept (c93-54):** not distance. c93-60: 46 of 63 tries failed on the component
  check; c93-61: 47 of about 60 of game 1's pedestrians lack the task component (fn 0x4DA10F0) and the
  components of fn 0x4FA1860 and fn 0x4EF6280 — the title keeps pedestrians away from the camera in a
  simplified form. They cannot be driven as copies, and SET_ENTITY_AS_MISSION_ENTITY does not change that
  (`made_fit=0`). 5-9 were full peds and were kept.
- **c985 pairs each simplified ped with the new host's ped** (same model, within 8 m), keeps it standing in
  until the copy made for it is dressed (hidden meanwhile), then puts the copy on its spot and heading and
  removes the ped in the same tick. c93-62: **7 kept, 47 swapped on the spot, 5 pairs ended otherwise, 1-3
  without a match** — 54 of 60. Pairs open: 38 one second after the swap, 6 after three seconds.
  Pedestrians on foot within 100 m: 64 before, 64 three seconds after (c93-54: 62 -> 99 -> 60 over 20 s; the
  94 counted at one second here includes the hidden copies). The copies wore their originals' outfits (57
  of 58 exact), so a swapped pedestrian looks the same.
- **Top bar:** a fourth part shows the area: green disc and "Your area" on the player who hosts, blue ring
  and "<name>'s area" on a follower (screenshots of both games after the swap: game 2 "Your area", game 1
  "viewer's area"). The movie (tags.gfx) was rebuilt from Main.hx.
- c93-62 ran to the end (`live_end`). Release ZIP `Downloads\revived\release-0.0.65\`, sha256
  `4f754aa351a5181c3b4472f896ed1eb61b9860aace25930f4ab3346506d7390a`; client DLL `c70c16bb…968d`, server
  `86bba648…edde`.
- Not covered: cars in the same situation (2 claimed), the other direction measured separately (a host
  returning to an area another player kept), three players.

## c93-64 .. c93-67 (0.0.68, c986-c989, 2026-12-08 13:55-14:25 local): a follower's hits on NPC copies (A119)

The tester: a client shoots an NPC it sees; on the host that NPC stands a little to the side and is never hit.
- c93-64 (health set directly on the host): the host applied 2 of 17 reported hits. **Most of the host's
  pedestrians have no health component** (it is made when the ped is first damaged: ped #00a9 read "no
  health" on its first hit and 120 on the next). The same gap stopped kills on such peds.
- From c987 the host always fires a bullet with the reported damage into the original, from 1 m on the
  shooter's side, owned by the nearest armed remote body; a kill on a ped without health is a deadly bullet,
  once a second until it is dying.
- c93-65 (simulated damage 20/30/40/250): 4 sent, 4 received, 4 bullets; both hits whose health could be
  read landed by the bullet (none had to be set).
- c93-66 (game 2 fires a real bullet of its own into its nearest copy, 6 times): found by the copy's health
  drop (6 reports); host by t+4 s: 4 received, 4 bullets, 3 landed (health dropped or the ped died), 1 on a
  ped without health (not checkable).
- c93-67 (release build c989, floor 0.0.68): 4 received, 4 bullets, 2 landed, 2 without health; ran to the end.
- The title's damage record (HAS_ENTITY_BEEN_DAMAGED_BY_ENTITY) never said yes (`by_damage_record=0`), on
  either side: unused in practice.
- Not shown by these runs: a hit that does not change the copy's health (a copy without a health component
  that the title does not give one on that hit); which player the ped turns on with two shooters.
- Versions: 0.0.66 and 0.0.67 were used by A121 (split screen) in a parallel session; this is 0.0.68.
  ZIP `Downloads\revived\release-0.0.68\`, sha256 `da76d3ad564c7986eab80b88a53b321dc09a9804cfcbedaf14f7a020d4fe7a8b`
  (with the launcher).

## c93-68..71-play: hand-played recording sessions (A123, 2026-12-08)

Client c990 (0.0.68 + recorder, `client/src/game/record.rs`), runner 0.4.8. The tester plays game 1 and presses
F4 (marker: `rec: MARK n` + a screenshot of both games); game 2 watches. What each marker was is the tester's
own description; the numbers are from the two command logs.

- c93-68-play: tester took too long, discarded. c93-69-play: game 2 froze (larp watchdog, image+0x2215C35, as
  c93-45) and runner 0.4.7 blocked on its window, so only marker 1 of 13 was photographed -> runner 0.4.8.
- c93-70-play (5 markers). m1 mask on, m2 mask off, m3 taking cover, m4 peeking from cover: none reached the
  client. Host log: mask = 4 items added at once (9920ad2a, f83fdfcf, ef7bc63e, dd88de40; 41 -> 45); a further
  single item f41cffd6 swapped for 3bfc95ae (same count). On the client's body#1 only the first two changes
  arrived (5 s and 21 s late, each with the body stripped to 0 items for 1-2 s), nothing after. Cover and
  peeking: the recorder logged nothing (no cover state is read), `ducking` (N_IS_PED_DUCKING) never true.
- c93-71-play (27 markers, 15:30:10-15:34:26 local, jewellery store robbery around (-920,-1043,7.6), death,
  respawn at (-718.8,-811.2,3.2)). Host log: 49 `obj changed ... broken=true`, 25 `looted=true`; most frequent
  models 9614e598 (12), ed86c391 (10), bee30465 (4). Client log: 3 broken, 0 looted. `pickup=true` never.
  Tester's descriptions:
  - m1-3: his character holds the gun hidden behind the back (so the guard is not alerted); the client shows
    him holding it out in front. (Log: item=362c337e in hand, aiming=false.)
  - m4: breaks glass, picks up jewellery. Log: second outfit asset ref on the player 1.2 s before
    (`refs=[38c6b1c7.44e21c90.ff0f0401]`, cloth bodies 1 -> 2, items 45 -> 46) = the stash bag appearing;
    wanted 3 two seconds later.
  - m5-6: guard killed/incapacitated on the host, alive on the client.
  - m5-8: jewels seen and picked up. m9-10: the client sees the host but not the glass breaking or the
    grabbing animation. m11-12: more glass and jewels; the client was teleported into the store next door
    (the watch teleport has a wide radius and the host was not visible).
  - m13: register popped open; m14-16: one bill taken per marker; m17: wall glass display broken; m18-19:
    jewels taken from it. None of it on the client.
  - m20: host dies (health 0 at 15:32:09; bag ref gone at 15:32:09.6, wanted 0 at 15:32:13). The title drops
    the stash bag on death; the client sees no bag on the floor to take.
  - m21-23: melee attacks: the client sees no animation.
  - m24: an NPC tries to take the host's gun: not played on the client. m25: host kills/incapacitates the NPC,
    the client sees it. m26: that NPC gets up and walks around on the client. m27: on the host it is on the
    ground.
  - The mask's 4 items (on at 15:29:55) reached the client's body#1 at 15:32:18, 143 s late, after the respawn.
- Open, in the tester's order of mention: concealed-weapon stance; object break + loot state; kills/knock-outs
  of NPCs by the host staying down on followers (m5-6, m26); loot/grab/melee/disarm animations of the remote
  player; register; dropped stash bag (A122); late player outfit; cover/peek/crouch; watch teleport radius.
- c93-72-dry / c93-73-dry: new test command `goto X Y Z` (client c991). Seated: nothing happened (the ped stayed
  in the car); after `leave_car`: landed at (-893.9,-994.4) in 0.5 s. The watcher must leave its car too.
- c93-74-play (14 markers, 16:11:48-16:19:05 local, host put at the store by `goto`; the tester also played the
  client window from about 16:15). Host log: 24 broken, 12 looted; client log: 18 broken, 7 looted (its own).
  Mask (the same 4 items) on at 16:11:21, on the client's body#1 at 16:11:32 after 3.6 s stripped to 0 items.
  Tester's descriptions:
  - m1: host crouched, client does not show it (`ducking=false` throughout: N_IS_PED_DUCKING is not the state).
  - m2-3: NPCs differ between the two games. m3: the client shows a gun in the host's hand; the host had put
    it away (log: item 362c337e -> a2719263 18 s before m2; a2719263 = nothing drawn).
  - m4: gun behind the back on the host, normal stance on the client.
  - m5-6: guard killed/incapacitated on the host, alive on the client.
  - m7: host dead, no bag dropped on the client. Tester then played the client: the same cabinet could be
    broken and looted again there, so neither glass nor loot is shared.
  - m8: mask on the host (after respawn: one item, 3bfc95ae, at 16:16:02) not on the client.
  - m9: body armor on the host (item aa9decef at 16:16:41) not on the client.
  - m10: the client's bag (its own cloth bodies 1 -> 2 at 16:14:58) is not shown on the host.
  - m14: host crouching, client does not show it.
- Cause of the late player outfit (code): a remote player's body got that player's list once, when the body
  was made (`own_outfit`); a later list was stored and never applied. 0.0.69 (client c993): a changed list is
  streamed and applied on the same body; the local outfit is read every 1 s (was 5).
- c93-75-dry: the `wear` test command refused (direct outfit fill is off by default) -> add-item path.
  c93-76-dry: game 2's command log has a 35 s gap over the mask steps (not explained); body armor item
  aa9decef on the client's body 4.5 s after the host, 41 -> 42, no strip.
- c93-77-dry (c993; `wear` on game 1, the title's capture of game 2's body of it read every 250 ms):
  mask on (4 items) 41 -> 45 after 1.7 s; mask off 45 -> 41 after 0.6 s; body armor 41 -> 42 after 0.8 s;
  mask on again 42 -> 46 after 0.8 s. Never 0 items in between. Both players sat in the car in the
  screenshots, so this is by the item lists only, not by eye. Not exercised: the stash bag's asset reference
  (`body_extra`), a real mask put on from the game's own menu.

## c93-78..82-dry: broken and looted objects shared (A123, 0.0.69, 2026-12-08)

- c93-78-dry (experiment, game 1 inside the jewellery store by `goto -920.2 -1044.5 7.6`, `objtest`):
  `BREAK_ENTITY_GLASS` (place, radius 3, damage 1000): "broken" stays false. `_DAMAGE_OBJECT_FRAGMENT_BY_INDEX`
  0..16: broken=true at once (fragment health 100 -> 75 on 9614e598, -> 98 on ed86c391). A bullet from 1 m:
  nothing on the object (and the guard arrested the player: "busted"). `_SET_ENTITY_FULLY_LOOTED(e, true)`:
  looted=true. Objects of one model stand 0.2 m apart there (9614e598 at y -1043.0 and -1042.8).
- c93-79-dry: nothing sent: the scan stopped at 600 objects and the store's are late in the pool -> cap 5000,
  radius 22 m (385-394 objects per pass there, longest pass 2.0 ms).
- c93-80-dry: sent 8; game 2 was not in the store (its player was still seated in its car when `goto` ran and
  the title put it back) -> `leave_car`, 12 s, `leave_car` before `goto` on game 2.
- c93-81-dry (c996): game 2 applied 6 of 6 it had by the end, 4.1 to 18 s after game 1 and growing, and
  reported each one back (game 1: in=5, already=5). The reliable channel carries 8 events at a time and the
  area's ped outfits were queued ahead.
- c93-82-dry (c997: no echo; WorldObject, Shot, Hit, Wanted, Outfit, Chat go ahead of queued bulk events):
  8 of 8 states on game 2 (5 broken, 3 looted on 3 models), 0.6 to 1.8 s after game 1 (mean 1.1 s); game 2
  sent 0, game 1 received 0.
- Not shown: what it looks like (in these runs game 2's window showed the car park it started at although
  its player and the objects it changed were in the store: after `goto` its camera did not follow; game 1's
  screenshots do not have the changed cases in view). Whether a real smash (a player's melee on the case)
  and a real grab read the same on the receiving game as the two commands do. A joiner arriving later (the
  server keeps the states; not run). The till. Objects knocked over by cars (they move, so they do not match
  by place and their reports wait out their 30 minutes).
- Release ZIP 0.0.69 on the PC: `Downloads\revived\release-0.0.69\`, sha256
  `5bbb28a447987d4a6f08207e4f2f47d5a3cde9877c2286edf67a2c00a05b8d12` (client DLL = c997,
  `b11611030a700fea1096565e5959c96a79535d9c38c36ad1eb88c8305411f6ba`; with launcher 2.1.1).

## c93-84..96-dry: holstered weapon, downed and dead NPCs, late-loading objects (A123, 2026-12-08 evening)

All two-game runs nobody played; client builds c998..c1007 (0.0.69 line), server c997.
- Holstered weapon (c93-74 m3). c93-84-dry: `SET_CURRENT_PED_WEAPON(ped, unarmed, true)` leaves the pistol in
  the local player's hand. c93-86-dry, on the local player: the 7-argument form and equipping the unarmed
  item: nothing; `_HIDE_PED_WEAPONS(ped, 2, true)` (0x21C39C1303337791), `…(ped, 0, true)` and
  `SET_PED_CURRENT_WEAPON_VISIBLE(ped, false, true, true)`: held item becomes a2719263 (unarmed) at once.
  On game 2 the body kept `item=362c337e meant=00000000` (asked again 4 times per period, in vain) = the
  tester's "gun out on client when I had put it away". c93-88-dry (c1001: a body told to hold nothing gets
  `_HIDE_PED_WEAPONS(2, true)`): body unarmed 0.4 to 1.0 s after its player, 3 of 3, once after aiming.
  `_IS_PED_CURRENT_WEAPON_HOLSTERED` stayed false throughout (not the state of "put away").
- Store people on the follower (c93-85-dry): game 2 in the store has copies of the store's people (60 copies,
  the 3 nearest are the store's); 2 NPCs knocked out on game 1 (`ko 2`) went down on game 2 (kos_copied=2).
- Death states (c93-87/89/91/93/95-dry, `killnpc`): 0 up; 3 = lying after a bullet, alive; 4 = downed
  (knocked out; state 3 turns 4 after 2 to 4 s); 5 then 6 = dying, dead. A 1000-point bullet into an NPC
  without the health component gives it the component and state 3, not death; health 0 half a second later
  gives 5. An ownerless bullet does not make the shooter wanted (owned by the player: wanted, guards shoot).
  Six bullets from one side missed an NPC behind a counter: `deadly_bullet` now changes side each try.
  - Bug 1 (fixed, c1002): state 3 was reported neither down nor dead; the copy got up 4 s later
    (c93-87: copy `host_down=1 state 4` -> `host_down=0 state 2`). c93-89: stays down (27 s, until gone).
  - Bug 2 (c93-95-dry): 4 originals killed (state 5, 6); their copies, knocked out a moment before as
    "down", stayed in state 4: `_FORCE_PED_DEATH` on a downed ped does nothing (forced_deaths=138,
    dead_here=0; also on the host in c93-91). c1007: a downed ped is finished with an ownerless bullet.
  - Not exercised: a dead original whose copy is up and has no health component (the bullet path of c1000).
- Objects for a player who comes later (c93-90/92/94-dry): game 1 breaks and empties 3 cases while game 2 is
  800 m away (reports wait as pending); game 2 is put into the store. c93-92 (c1004): when the cases loaded
  (16 s after the teleport) all 3 took "looted", none "broken" (frag=0: fragments not there yet) and the
  reports were dropped. c93-94 (c1005: a report stays until the title's own state shows it, tried every 2 s):
  3 of 3 broken and looted, 2 tries each, nothing reported back.
- Test rig: game 2's window keeps showing the car park after `goto` although its player, copies and objects
  are in the store (its screenshots are useless there). The watch step now stands 2.2 m from its player
  (was 4.5 m: next door, c93-71 m11-12); not run yet.
- c93-96-dry (c1007): 17 ownerless bullets did not finish a knocked-out copy either (it stays in state 4).
  c93-97-dry (c1008: a knocked-out copy whose original is dead gets health back, tasks dropped and health 0
  in one step): 5 of 5 copies dying (5) within about a second and dead (6); host_dead=5 dead_here=5.
- c93-98-dry (0.0.70 = client, server, bot c1009, both games in the store, everything in one run): 4 of 4
  object states on game 2 (0.9 to 2.2 s); 3 of 3 killed NPCs dead on game 2. Game 2 logged no body of game 1
  at all there (no `rec: body#` line), so mask and pistol were not re-checked in this run (they were at the
  car park: c93-77, c93-88). Why game 2 has no body of a player standing 2 m away in the store is not looked
  into (its window still shows the car park after `goto`; in the tester's own takes the watcher saw him in
  the store).
- Release ZIP 0.0.70 on the PC: `Downloads\revived\release-0.0.70\`, sha256
  `7c9988939e2b388638f394a73967311f6e29adc7f9ca54b56b0fb0f3db3b9b93` (client DLL
  `5f62396ed688a9a114e0f2cc4e54ce53710e37844dc32caddcaffade456ceefa`, server `ec1e76b1…a6d7`, launcher
  2.1.1). Server floor stays 0.0.69 (no protocol change).
- c93-99-play (369 s) and c93-100-play (232 s), 0.0.70, the tester walking and driving: game 1 stopped both
  times with exception 0x80000003 at image+0xD3BBEF (the title's own trap), frame #1 image+0x2A6598 = inside
  fn 0x2A6520, the entity-to-script-handle function `engine::script_handle` calls; the frames above differ
  (image+0x1FA1923 and image+0xF3DE8D: the title's own callers). No marker had been pressed in either.
  Cause: a script handle for every object within 22 m (objects_tick, 2.5 passes a second) and within 14 m
  (recorder): the pool behind the handles filled as new streets came into range. 0.0.69 has the same pass.
- 0.0.71 (c1010): broken = bit 1 of the dword at object+0xB0, looted = bit 0 of the byte at object+0xEE, read
  from the object; a handle only for an object a report is applied to. c93-101-dry: 4 states sent from the
  memory read, both cases broken and looted on game 2, 1 of 1 killed NPC dead there; ended by its script
  (`live_end`, 239 s), no exception in either game's log. Not yet shown: a long walk or drive without the
  trap (c93-102-play is the first).
- Release ZIP 0.0.71 on the PC: `Downloads\revived\release-0.0.71\`, sha256
  `551045efea336265fc07301002bb0099b76114ec4dcccd010d832138dbcbdf03` (client DLL `9f528d79…fb01`, server
  `73a47181…fbf6`). 0.0.69 and 0.0.70 must not be published or used.
- c93-102-play (0.0.71, c1010; 457 s, about 390 s in the world, both games played by the tester; ended when a
  game was closed): no exception in either game's log (0.0.70 stopped after 232 and 369 s).
  - Stash bag: host got it at 22:12:07 (`refs=[38c6b1c7.673ddfc2.ff0f0401]`, cloth bodies 1 -> 2); 9.7 s later
    game 2's body of him went `48 -> 0 items`, and the screenshots of markers 1 to 4 show the other player on
    each screen as the bag's straps in the air with no body (`body_extra`: the asset applied to a dressed body
    replaces everything it wears). Off by default from 0.0.72 (`REVIVED_BODY_REFS=1` turns it on).
  - Objects, both ways: looted 940112bd at (-921,-1042,8) host -> client, and 940112bd at (-920,-1039,8)
    client -> host 2.5 s later (the tester: a case he emptied as host could not be emptied as client).
    Broken: 4d1c6342 host -> client after 1.2 s; 2ef90805 after 10.8 s; 0bf59581 (the display case's glass:
    with it a second object of the same model appears, broken, frag 0) reached the other game in neither
    direction (host's at (-922,-1044,8), client's at (-920,-1038.5,8)). `_DAMAGE_OBJECT_FRAGMENT_BY_INDEX`
    was only ever tried on 9614e598 / ed86c391 / bee30465; glass is open.
  - Tester, by eye: other players' shooting looks wrong ("the gun making muzzle smoke and sliding back");
    NPCs' cower animations are not shown on the other screen.
  - Task types seen on the players (rec: tasks): 12+152 with aiming; 118 short bursts; 89+8b+120 for about
    1.2 s at each melee smash of a case; d+14a+15d (+12a once) at each grab; 154 for 2 to 3 s (not identified).
- Release ZIP 0.0.72 on the PC: `Downloads\revived\release-0.0.72\`, sha256
  `cc9ac0fe662d7537572a8146e272fbb67d0ea6b86c1f0c7ec91a00ff48d17dd2` (client DLL `7c4bb91f…fa51`).
  0.0.69, 0.0.70 and 0.0.71 must not be published or used.

### c93-103..107-dry, 0.0.73: "fix all in one batch" (2026-12-08 night, tester at his PC, playing in the check runs)
- c93-103: port 52914 is refused by Windows (os error 10013), the server did not start. c93-104: fragment
  damage leaves the wall display's pane 0bf59581 whole; `BREAK_ENTITY_GLASS(entity, at, 3.0, (0,0,-1), 1000.0,
  0, true)` after it turned "broken" on with fragment health 99, as the tester's own smash had.
- c93-105 (client c1013; the tester took over game 1 and pressed F4 at a guard on his knees and a clerk in a
  corner; both stood on game 2):
  - `_IS_PED_COWERING` answered no for every NPC, also for two given `TASK_COWER`: no copy was ever told to
    cower. The cower task is type **130** in the ped's task list; the guard under the gun ran **366**, 358, 367.
  - The stash bag: an object of model **037e818d** appears 0.5 m from the player 1.2 s before the bag's
    reference shows in his outfit and travels with him. The debd5461 objects of c93-71 are the store's ceiling
    lights (ten at z = 10), not a dropped bag.
  - The bullet path for a dead original's copy without the health component ran for the first time: copy
    #007d, death state 0 -> 3 -> 5 -> 6 in 3.5 s after one shot.
- Disassembly: `_IS_PED_INTIMIDATED` (0x47C1D415A88864AA, fn 0x5E8F0E0) looks for task type 366 in the task
  component's list (null-checked). `_TASK_INTIMIDATED_2` (0xE88E5D776CC533E5, fn 0x44E3D10): cells 0-1 the
  ped that gets the task, cells 2-3 the one it is intimidated by (refused when dying), an int, five flags.
  `_CUT_GAMEPLAY_CAM_TO_RELATIVE_HEADING_AND_PITCH` (0x19A22EB794602C16): two floats, used by the new `view`
  test command. `_DAMAGE_OBJECT_FRAGMENT_BY_INDEX` refuses an index past the object's last fragment.
- c93-106 (c1014; the tester played game 1 again): host reports COWER from task 130 and the new bit 6
  SURRENDER from task 366; copies get `_TASK_INTIMIDATED_2` towards the nearest player.
  - Guard #00f6 and clerk #00e1: copies ran 366 + 367, `_IS_PED_INTIMIDATED` yes on game 2. Clerk #0108 at his
    counter: no task held in 20 tries (not the intimidated, hands-up or cower task): his copy is also in a
    scenario and that branch came first and restarted the scenario over each try.
  - Shot bag2 (game 2, `bodyref 2 inject`): the other player's body dressed as before, with the bag on its
    back and the red strap across the chest. Shot bag3 (mode 3): no bag.
  - Wall display panes 0bf59581 and 2ef90805 that the tester smashed: visibly broken on game 2 (shots bag3,
    case0, copies1), fragment health 99 on both games.
  - Counter cases: ed86c391 host 88 / game 2 98, 9614e598 73 / 75; a44eb498 12, ed341bb8 50, 154ed3dc 50,
    1757566a 60 equal. Game 2 still offers "SMASH" at a counter case. Necklaces of emptied wall displays
    still lie there on game 2 (the stands fell over on the host). 30 of 39 reports applied, 6 pending.
  - Game 2 has NPCs of its own in the store next to the copies (`rec: npc`, intimidated too), for about 33 s.
  - The tester: "guard is cowering now but normal npcs are not"; "loot sync happens like a good 80% of the
    time"; "2 clerks on clients pc"; staff telling a player off behind the counter is not shown to others.
- 0.0.73 (c1015): the reaction is handled before the scenario; a copy that does not hold the intimidated task
  after two tries (the second towards a player's body) cowers; reports name an object by where it first
  stood (a looted stand falls over); fragment damage over every fragment (0..96); bag mode 2 is the default.
- c93-107 (c1015, nobody at the controls; `react intim` on the host's three nearest): copies #0070 (the
  clerk at the counter) and #0090 ran 366 with `_IS_PED_INTIMIDATED` yes; #00be (copy model 0bddff4b, host's
  b24ea25d) missed twice and cowered (130). Object reports 2 of 2 applied in 0.6 s. Fragment damage 0..96
  leaves ed86c391 at 98 on the host as well: the player's smash (88) is not reproduced by that command.
  Bag: reference on the body with its 45 items kept (the camera missed the body in that shot).
- Release ZIP 0.0.73 on the PC: `Downloads\revived\release-0.0.73\`, sha256
  `6e5d9499428ed77701bdbcdcfad3cbfcc017029575a2d9fc5406661b3ec84401` (client DLL `703bd687…97db`, the bytes
  c93-107 ran; server `c3e1d86b…be5d`; bot `d356157a…a66f`; server and bot also in
  `runner\bin\revived-0.0.73-c1015\`). Launcher and Host-Server.cmd / Join-Larp.cmd are both in it.
- Open after 0.0.73: a joiner's own store NPCs beside the copies; staff confronting a player (task types
  18, 338, 343, 398, 402 seen on such peds, not identified); the counter case's glass top and the visible
  jewels of emptied wall displays; other players' guns firing (`_SHOOT_TRIGGER_AT_COORDS` not yet run on a
  live body; force-fire and shoots-at-coord left ammo unchanged); the bag object 037e818d on the floor
  after a death (A122).
- 0.0.74 (2026-12-08 late night; the game code is 0.0.73's): the tester's multi-player test with 0.0.73 had
  two crashes with no logs handed in (the client log is replaced at every start) and "a car per player" when
  several players rode in one car (A125, queued). Join-Larp remembers its answers (`%APPDATA%\ReVIved\join.json`,
  no password) and keeps the last ten sessions' logs in `Larp\revived-logs\`; `Send-Logs.cmd` zips them to the
  Desktop; `docs/CRASH-REPORT.md` and `tools/diagnose/log_digest.py` for the players' agents (A126). The
  PowerShell changes have not been run: no PowerShell in this session. ZIP 0.0.74:
  `Downloads\revived\release-0.0.74\`, sha256 `37b0fc02e1efecac483d7137e82d6d29b67548845eb599fa21983a81dc30ba88`
  (client DLL `7fd14ecb…6956`, server `35275dc6…d549`).

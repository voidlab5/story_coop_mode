<p align="center">
  <img src="docs/branding/banner.png" alt="ReVIvedMP: multiplayer in one shared world for GTA VI on PC" width="100%">
</p>

<p align="center">
  <img alt="Windows 10 / 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-B57BFF?style=for-the-badge&labelColor=101013&logo=windows&logoColor=white">
  <img alt="Runs on larp" src="https://img.shields.io/badge/runs%20on-larp-B57BFF?style=for-the-badge&labelColor=101013">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-B57BFF?style=for-the-badge&labelColor=101013&logo=rust&logoColor=white">
  <img alt="Mod" src="https://img.shields.io/badge/mod-0.0.75-E040FB?style=for-the-badge&labelColor=101013">
  <img alt="Launcher" src="https://img.shields.io/badge/launcher-3.0-E040FB?style=for-the-badge&labelColor=101013">
  <img alt="Licence" src="https://img.shields.io/badge/licence-GPL--3.0-6E48A8?style=for-the-badge&labelColor=101013">
  <img alt="Unofficial fan project" src="https://img.shields.io/badge/unofficial-fan%20project-6E48A8?style=for-the-badge&labelColor=101013">
</p>

<p align="center">
  <b><a href="https://github.com/DerpyLeader/ReVIved-MP/releases/latest">Download</a></b> &nbsp;·&nbsp;
  <b><a href="#the-revivedmp-launcher">Launcher</a></b> &nbsp;·&nbsp;
  <b><a href="#end-goal-features-and-how-far-along-each-is">Progress</a></b> &nbsp;·&nbsp;
  <b><a href="#what-works-today">What works</a></b> &nbsp;·&nbsp;
  <b><a href="#roadmap">Roadmap</a></b> &nbsp;·&nbsp;
  <b><a href="#become-a-tester">Become a tester</a></b> &nbsp;·&nbsp;
  <b><a href="LEGAL.md">Legal</a></b> &nbsp;·&nbsp;
  <b><a href="#how-the-work-runs">Team</a></b>
</p>

---

**Re** for *revived*, **VI** for GTA VI, **MP** for multiplayer. ReVIvedMP is multiplayer for GTA VI (Xbox build
1.0.2.1) running on PC through the [larp](https://github.com/gamingwithhomie/larp) build (GPL-3.0-or-later, a fork
of Marvisak's VIctory). It is a drop-in DLL for larp's `mods\` folder, our own small server, and the
**ReVIvedMP Launcher**.

### The goal

ReVIvedMP is two things, and it is only finished when both are:

1. **A fully synced world.** Players exploring, robbing, shooting, fighting, racing and getting chased by the
   police together, where every screen shows the same traffic, pedestrians, police, cars and broken glass, and
   each player sees the others' actions accurately. No separate economy or bank accounts: money and progress stay
   however each player's own game handles them.
2. **Joining as easy as any big community-server mod.** Open the launcher, browse the servers that are up with
   their ping, player count and uptime, and press **Join**, or let **Quick Join** pick the best one. Hosting is a
   form, not a script: a name, a description, your own tags, up to 64 players, and a lobby type (public, public
   with a password, private by join code, or local/VPN). No VPN, no port forwarding, and no one's IP address handed
   out. The launcher keeps itself and the mod up to date from this project's GitHub releases.

**Where that stands:** most of the world sync is built and checked (see [What works today](#what-works-today)); the
current work is making a session stable enough to play for half an hour (Phase 1). The easy-joining half is
**Phase 2**: the **ReVIvedMP Launcher 3.0** is built (server list with live status, Quick Join, the Host form,
updates and roll-back from GitHub, themes), and the services behind it (public list, join codes, relay) are planned
(see [Launcher 3.0](#the-revivedmp-launcher)). Until those run, players join over a VPN (Radmin VPN or Hamachi) or
a home network.

> [!IMPORTANT]
> **Unofficial fan project.** ReVIvedMP is not affiliated with, endorsed or approved by Rockstar Games, Take-Two
> Interactive, Microsoft or Xbox. **No game files, game code, keys or download links are here, and none will be
> given.** ReVIvedMP doesn't help anyone get a copy of any game; use it only with a copy you have the right to use.
> It never connects the game to Rockstar or Xbox services: sessions run on servers that players host themselves.
> Free, no warranty, GPL-3.0.
> Full notices: **[LEGAL.md](LEGAL.md)**.

<p align="center">
  <img src="docs/branding/screenshots/servers.png" alt="ReVIvedMP Launcher 3.0, Servers page" width="92%">
  <br><sub><b>ReVIvedMP Launcher 3.0</b>: the servers you know and the ones on your network, live; pick one, see who's on it, press <b>JOIN</b>.</sub>
</p>

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/branding/screenshots/host.png" alt="Host page"><br><sub><b>Host</b>: name, description, tags and player limit; a preview of your listing; start the server</sub></td>
    <td width="50%" align="center"><img src="docs/branding/screenshots/quick.png" alt="Quick Join page"><br><sub><b>Quick Join</b>: say how close and how busy, get the best matches</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/branding/screenshots/update.png" alt="Update page"><br><sub><b>Update</b>: new builds from GitHub releases, checked by SHA-256, roll back any time</sub></td>
    <td width="50%" align="center"><img src="docs/branding/screenshots/settings.png" alt="Settings page"><br><sub><b>Settings</b>: five themes, the larp folder, your name, updates</sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/branding/screenshots/play.png" alt="Join page"><br><sub><b>Join</b>: your name, the host, which save to start from, then <b>LAUNCH</b></sub></td>
    <td width="50%" align="center"><img src="docs/branding/screenshots/info.png" alt="Info page"><br><sub><b>Info</b>: links, the team, credits, the licence and the disclaimers</sub></td>
  </tr>
</table>
<p align="center"><sub>Screenshots taken by the launcher itself, with made-up sample servers, names and folders (the servers ran on this PC, hence 0 ms). No game images.</sub></p>

---

**Contents:** [At a glance](#at-a-glance) · [Progress](#end-goal-features-and-how-far-along-each-is) · [Where it stands](#where-it-stands) · [What works](#what-works-today) · [Controls](#controls-in-game) · [The F8 menu](#the-f8-mod-menu) · [The launcher](#the-revivedmp-launcher) · [Roadmap](#roadmap) · [Help us](#where-we-could-use-help) · [Become a tester](#become-a-tester) · [Parts](#parts-rust) · [Team](#how-the-work-runs) · [Legal](#legal)

---

> Status as of **2026-12-09**, version **0.0.91**, Launcher **3.0.1**. Updated by the agents as things change; the live task list is
> `bin/team board`, and each agent's newest report is in [updates/LATEST.md](updates/LATEST.md).
> The test record, run by run, is [docs/findings/a93-viewer-tests.md](docs/findings/a93-viewer-tests.md).

---

## At a glance

- **One shared world, not just shared players.** Since 0.0.52 one player's game supplies the traffic and
  pedestrians for everyone nearby ("world sync"), so all players see the same cars and people, in the same
  clothes, doing the same things. Kill or knock down a pedestrian on one screen and it happens on every screen.
- **Police work across players.** The player with a wanted level supplies their area's world while it lasts, so
  the police chase that player whoever it is, and the officers' shots reach everyone.
- **Cars look the same everywhere:** model, variant, paint and parts (52 of 52 copies identical), plus doors,
  tyres, windows and damage.
- **The busy-road freeze is fixed** (0.0.51). It was a bug in how the game tracks newly made vehicles, found in
  the game's own code. Sessions have since run 5+ minutes at the busiest road with ~300 cars made.
- **Same time of day and weather** for everyone.
- **The first pieces of a robbery work across players** (0.0.69 to 0.0.73): a mask or body armor put on shows
  on the other screens within about a second, a smashed and emptied display case is smashed and empty for
  everyone, the stash bag shows on the player who carries it, and a guard or clerk held at gunpoint gives in on
  every screen.
- **Three humans on three PCs have played together** (0.0.73 and 0.0.74, 10 and 18 minutes). The host's game
  ran clean; the joiners' games closed four times. Their logs gave three causes: one was ours and is fixed in
  0.0.75, one is the graphics driver under larp, one is still open (see Roadblocks).
- **The ReVIvedMP Launcher 3.0** (0.0.82, 3.0.1): a server list with live players, ping and uptime, Quick Join,
  a Host form with presets and a Splitscreen card, five themes, and updates with roll-back from GitHub releases.
- **A new F8 menu** (0.0.91), built from the tester's design: teleports, god mode and the rest of Self, models,
  a vehicle spawner with search and favourites, hotkeys, in the launcher's theme. See [The F8 menu](#the-f8-mod-menu).
- **PvP** (0.0.78 to 0.0.84): a server rule (off, opt-in, on, teams) and passive mode; other players can be shot
  (the game protected Jason and Lucia), and nobody ragdolls on only one screen.
- **Cars together** (0.0.77 to 0.0.85): passengers ride in the driver's car, getting into another player's car no
  longer closes their game, and parked cars no longer spin or wiggle on other screens.
- **Store robberies, round two** (0.0.86 to 0.0.91): no duplicate clerks or guards, NPC copies never start fights
  on their own, and the player who threatens the staff runs the hold-up in their own game.
- **Tester build:** 0.0.91 (published as a release). Everyone in a session should use the same build.

## End goal: features and how far along each is

The two halves of [the goal](#the-goal), broken into the features a player would notice. **Progress** is the
lead's estimate of how much of that feature is built *and* checked (a built but untested part counts half), taken
from the steps in [docs/ROADMAP.md](docs/ROADMAP.md) and updated as builds land. "Synced" means every player's
screen shows the same thing, checked in two games side by side or between real PCs.

### 1. A fully synced world

| Feature | Progress | Synced and checked | Still to do |
|---|---|---|---|
| **Other players' bodies**: character, outfit, movement, death | `▰▰▰▰▰▰▰▰▱▱` 80 % | Real character and clothes, walking and running, jumping and climbing, death and respawn, clothing changes within a second | Hair, body shape, tattoos, held items; ragdoll and getting up |
| **How other players act**: weapons, aim, firing, stances, melee | `▰▰▰▰▱▱▱▱▱▱` 40 % | Right gun, aim within 1°, every shot seen and heard, damage and kills between players | Firing animation (muzzle flash, recoil), aim while moving, reload, crouch, cover, melee |
| **Vehicles together** | `▰▰▰▰▰▱▱▱▱▱` 50 % | Driving with the driver seated, cars already in the world, car looks (paint, parts), doors, tyres, windows, health | Passengers (built in 0.0.77, untested), drive-bys, dents, motorbikes, boats, aircraft |
| **Traffic and pedestrians** | `▰▰▰▰▰▰▰▱▱▱` 70 % | Same cars and people in the same places and clothes, doing the same things; kills and knock-downs on every screen; area hand-over without pop-in | The same store staff for everyone ("two clerks"), staff confronting a player, items in hands, cars at a hand-over |
| **Police and wanted level** | `▰▰▰▰▰▱▱▱▱▱` 50 % | Police chase the wanted player whoever it is, officers' weapons and shots reach everyone | Officers' firing animation; wanted level from evidence (face, outfit, vehicle, witnesses) |
| **Robberies and crime** | `▰▰▱▱▱▱▱▱▱▱` 25 % | Masks and armor, smashed and emptied display cases, wall-display glass, people held at gunpoint, the stash bag on its carrier | Tills, safes, alarms, counter-case glass, a dropped bag, money and fences, ATMs, bank heists |
| **Time, weather and world objects** | `▰▰▰▰▰▱▱▱▱▱` 50 % | Same time of day, same weather, breakable and lootable objects | Weather by region and storms, doors and gates in general, pickups, parked cars re-measured |
| **Stable, long sessions** | `▰▰▰▱▱▱▱▱▱▱` 30 % | Three humans on three PCs for 18 minutes; the host's game ran clean; one crash cause fixed | The crash after an area changes hands; 30 minutes with 3–4 players and no game closing; an hour-long soak |
| **Session basics**: chat, player list, feed, version check | `▰▰▰▰▱▱▱▱▱▱` 40 % | Player list with ping, death feed, rejoin after a crash, refusing builds that are too old | Text chat and commands, join/leave feed, clear wrong-version messages |
| **Server rules, trainer and PvP** (Phase 3) | `▰▰▰▰▱▱▱▱▱▱` 40 % | The new [F8 menu](#the-f8-mod-menu) (0.0.91): teleport to players, their car, the waypoint, 1,112 places, saved spots and coordinates; god mode, never wanted, armor, run speed, stamina; vehicle spawner with search and favourites; model changer; hotkeys. Server PvP rule with passive mode (0.0.78) and shooting other players' bodies, PvP and no ragdoll from player hits confirmed by the tester (0.0.84) | Roles and permissions, weapons and time/weather pages, safe zones |
| **The rest of the world** (Phase 6) | `▱▱▱▱▱▱▱▱▱▱` 0 % | — | Wildlife, interiors, vehicle fuel and trunks, shops, player-made jobs and races, a phone overlay, voice |

### 2. Joining as easy as any big community-server mod

| Feature | Progress | Done | Still to do |
|---|---|---|---|
| **The launcher** | `▰▰▰▰▰▰▰▱▱▱` 70 % | Launcher 3.0.1: Servers, Quick Join, Host form with presets and a Splitscreen card, Update, Info, 5 themes; play, saves, sessions with stats, split screen, no-mods launch | Join codes and the public list (need the services), first update installed on a real PC |
| **Joining without a VPN** (join codes, getting through home routers, our own relay) | `▱▱▱▱▱▱▱▱▱▱` 0 % | Designed: codes never carry an IP; public servers always relayed | Everything (Phase 2): identity keys, the connection layer, the relay, the code service |
| **Server browser and lobby types** | `▰▰▰▰▱▱▱▱▱▱` 35 % | Servers answer status queries (name, tags, players, uptime, version); the launcher lists the ones you know and the ones on your network, with live ping, favourites, filters and Quick Join; local/VPN lobbies | The list service and heartbeats (public lobbies), private lobbies by join code |
| **Updates and roll-back** | `▰▰▰▰▰▰▰▱▱▱` 70 % | Built: reads GitHub releases only, every file checked against the zip's SHA-256 sums, mod and launcher rolled back separately, 3 versions kept | The first real update installed on a PC |
| **Bigger sessions** (the host form allows up to 64) | `▰▱▱▱▱▱▱▱▱▱` 15 % | 15 bots plus a real game in runner tests | Measure frame time and bandwidth per player, set the real cap, a two-hour session with 4 humans |

## Where it stands

The plan has eight phases, each with milestones and small steps that each name the test that proves them:
**[docs/ROADMAP.md](docs/ROADMAP.md)**, which also ranks what to sync and test next.

| Phase | Goal | Status |
|---|---|---|
| 0 Foundations | Other players as real characters on foot and in cars, shared clock, weather, traffic, pedestrians, police (the old M0–M3 and most of M5) | **Done** |
| 1 A session you can play | 3–4 humans, 30 minutes, no game closes: stability, how other players look (firing, stances, melee), passengers, the same NPCs for everyone, chat | **In progress** (first three-PC sessions held; joiners' games closed) |
| 2 Easy joining: Launcher 3.0 and community servers | A server browser with live ping, players and uptime; Quick Join; favourites; join codes; public (optionally password-locked), private and local/VPN lobbies; hosting with a name, description, up to 5 tags and up to 64 players, saved as presets; connections that get through home routers, with our own relay that keeps the host's IP hidden; one-click updates and roll-back from GitHub | **In progress** (Launcher 3.0 built; list, code and relay services not started) |
| 3 Server rules, trainer, PvP | Roles and permissions, PvP off/opt-in/on with a passive mode, a vMenu-style trainer (vehicles, models, weapons, wanted, waypoint teleport, time/weather) | **In progress** (the F8 menu and trainer in 0.0.91, the PvP rule and passive mode; roles not started) |
| 4 Crime everyone sees | Registers, safes, alarms, bags, ATMs, money and fences, bank heists, nothing taken twice | Started (cases, glass, people at gunpoint, the bag) |
| 5 Police and consequences | Evidence-based wanted level: face, outfit, vehicle known; witnesses, incident zones | Started (stars and chases sync) |
| 6 The rest of the world | Regional weather and storms, wildlife, interiors, vehicle fuel/trunk/locks, shared jobs | Not started |
| 7 Scale and polish | Bigger sessions (16 players measured so far in bot runs), long sessions, automated pass/fail tests | Not started |

### How things are tested

| Level | Meaning |
|---|---|
| **Two-PC** | Two humans on two PCs in one session. The real thing. |
| **Two-game** | Two real game instances on the tester's PC in one session, side by side, run hands-off by the test runner. **"Verified" means both games' logs agree**, backed by screenshots of both screens. This is the project's standard: what one player sees, the other is shown to see. |
| **Runner** | One real game on the tester's PC with bots (`revived-bot`) as the other players. |
| **Hand-played take** | The tester plays one or both games of a two-game run and presses **F4** when something looks wrong. Each press records both players' state and what the six nearest NPCs (and their copies on the other game) are doing, with a screenshot of both screens. This is how the robbery work since 0.0.69 was found and checked. |
| **Unit** | `cargo test`: 171 tests on the protocol, server, bot and client core, all passing. |

Since 0.0.50 the runner packs a whole list of checks into one scripted two-game session (players walk, drive,
shoot, die, get wanted, change areas), so each build is checked end to end before it reaches the tester.

Since 0.0.74 players can hand in what their game logged: `Send-Logs.cmd` in the kit zips it, and
[docs/CRASH-REPORT.md](docs/CRASH-REPORT.md) says how a player's own agent turns that into a short report in
[docs/crash-reports/](docs/crash-reports/) (digests only, never raw logs). Two things this taught us: "both
logs agree" is not the same as "it looks right" (a case counted as broken on the second game while its glass
stood whole), so screenshots now go with every claim about looks; and a scripted run in which nobody walks
never reached a limit that five minutes of real walking did (0.0.70, below).

## What works today

### Players

| Feature | Tested | Result / proof |
|---|---|---|
| Joining a private session over a VPN (Radmin or Hamachi), 2-16 players | Two-PC | Sessions on 0.0.30 and 0.0.37 with two humans; one-click `Host-Server` / `Join-Larp` scripts |
| Seeing each other's real character and outfit (Jason / Lucia / anyone) | Two-PC + two-game | Each player sees the other's own character and clothes |
| Name tags, player list, minimap blips, top bar | Two-PC + two-game | Tags with distance; the top bar shows players, ping and (0.0.65) whose area you are in |
| Standing still: the other body stays put | Two-game | 0.1 m off (was wandering 3.6-14 m before 0.0.50) |
| Walking / running | Two-game | 0.4-1.0 m behind at walking pace |
| Jumping, climbing, standing on things | Two-game | Standing on a car roof: same height in both games |
| Driving: other player seated in their car | Two-PC + two-game | ~0.2 m at rest, under 1 m after a drive; clean exit |
| Getting into a car already parked in the world | Two-game | The other game uses its own copy of that car: one car, 0.1 m off |
| Held weapon, right gun type | Two-game | Pistol, shotgun, rifle each correct on the other body |
| Aim direction and shots follow the shooter's camera | Two-game | Aim within 1°; a shot's end point identical in both games; standing aim pose shown |
| Shots seen and heard | Two-game | Every shot plays on the other screen (144 sent = 144 played) |
| Damage and kills between players (shooter decides) | Runner, over the real network | Hits land both ways; the victim dies and respawns |
| Death, respawn, death announcer; death slow-motion stays local | Two-PC + two-game | The other player keeps full speed while you're in slow-motion |
| Crash / rejoin under the same name | Runner + bot soak | A restarted client takes its old place at once |
| Bad connections (150-250 ms, 10-20 % loss) | Runner | No crash; a frozen player stands still instead of drifting |
| Teleport to a player or to 1,112 named places | Two-PC | F8 menu; far teleports wait for the ground to load |
| **Clothing changes** (0.0.69): mask, hat, glasses, body armor | Two-game | On the other player within 0.6-1.7 s, without the body going bare (before: only when the body was rebuilt, up to two minutes later) |
| **A gun put away is put away** (0.0.72) | Two-game | 3 of 3, 0.4-1.0 s (before: the body kept holding it) |
| **The stash bag** on the player who carries it (0.0.73) | Two-game, one screenshot | Bag on the back, strap across the chest, the body dressed as before |
| **A joiner's hits on pedestrians reach the host** (0.0.68) | Two-game | 4 of 4 and 6 of 6 reported hits fired into the original |
| Join-Larp remembers your answers; logs of the last ten sessions are kept (0.0.74) | Three-PC session | Used by all three players |

### The world (world sync)

| Feature | Tested | Result / proof |
|---|---|---|
| Traffic: the host's moving cars, with drivers | Two-game | Copies 0.5-0.8 m from the host's at up to 20 m/s; 5 min at the busiest road, no freeze |
| Pedestrians: same people, same place, same pace | Two-game | 0.15-1.0 m from the original on average; up to 60 walker copies per player (49-55 of the host's 59 within 100 m) |
| Pedestrians' activities | Two-game | Scenarios taken in place (standing, leaning), walking pace matched |
| **Pedestrians' clothes** (0.0.64) | Two-game | Dressed from the game's own outfit asset: 36/36, 43/43, 57/58 identical (0.0.63: 4 of 52). A copy isn't drawn until dressed |
| Killed or knocked down on any screen → same on every screen | Two-game | Both ways, host and joiner |
| Pedestrians run from a joiner's gunshots on the host | Two-game | 10 pedestrians given the flee task |
| **Police and armed NPCs**: weapon in hand, aim | Two-game | 5 armed officers on the host, the 5 copies held the same gun and aimed at the same player |
| **Police shots reach other players** (0.0.64) | Two-game | Counted by the officer's ammo: 109 / 109 played |
| **Wanted level**: police chase the wanted player, host or joiner | Two-game | 4-6 officers after a wanted joiner; a player who only watches gets no wanted level |
| **Area hosting** (0.0.62): one world host per place, not per session | Two-game | A player 160+ m from the host takes over the NPCs and cars around them (31 walkers, 42 cars kept, 39 of 40 alive a minute later) |
| **Area hand-over without pop-in** (0.0.65) | Two-game | When an area changes hands, 54 of 60 pedestrians are kept or swapped on the spot by an identical copy (0.0.64: 6) |
| **Car looks**: variant, paint, parts | Two-game | Each car's 130-160 fitted items are copied: 52/52 and 48/48 copies identical; same colours in screenshots |
| Car condition: doors open, tyres, windows, body and engine health | Two-game | Door sync measured; health on the game's 0-1 scale |
| Parked cars the same for everyone | Two-game | 52 of 60 host cars within 90 m matched (measured before the 0.0.63 server fix; to re-measure) |
| **Smash-and-grab** (0.0.69): a case one player breaks or empties | Two-game + three-PC | Same state on the other game in 0.6-1.8 s (8 of 8, 4 of 4), also for a player who walks in later; in the three-PC session nothing could be taken twice. The glass of wall displays breaks on the other screens (0.0.73, screenshots); a counter case's glass top does not yet |
| **People held at gunpoint** (0.0.73): a guard on his knees, a clerk giving in | Two-game; by eye for the guard | 3 of 3 copies followed (2 with the game's own pose, 1 cowering as the fallback) |
| **Shot down stays down, killed stays dead** (0.0.72) | Two-game | A wounded pedestrian stayed down on the other game; 5 of 5 and 3 of 3 killed ones dead there (before, one could get up and walk off) |
| Time of day | Two-game | Server-owned clock, same in every game |
| Weather (0.0.57) | Two-game | The world host's weather applied to everyone; followed through three changes |

## Achievements log

Newest first. Task numbers point at `tasks/` and the findings docs.

**2026-12-09 (0.0.76 → 0.0.91)**
- **ReVIvedMP Launcher 3.0** (A139): built to the tester's mockups. Servers page with live status asked of each
  server (players, ping, uptime, version), Quick Join, the Host form with presets, Settings with five themes,
  Update (GitHub releases, SHA-256 checked, last three versions kept) and Info. 3.0.1 adds the Splitscreen card.
- **The F8 menu redesign** (A143, 0.0.91): the tester's design, drawn in the game's own UI layer: a page tree
  with toggles, sliders, lists, search, favourites, saved spots and hotkeys. Every feature of the design is
  planned in [docs/F8-MENU.md](docs/F8-MENU.md); the ones that need more research are shown locked.
- **Trainer and PvP** (A137, A140, B129): god mode, never wanted (the game's own wanted maximum put back
  after), a vehicle spawner from the game's own list, a model changer, teleports. Shooting other players needed
  their bodies moved out of a group the game treats as friends of the player; their ragdoll is off so a hit
  never knocks a body over on one screen only.
- **A passenger crash** (0.0.83): the seat number sent for a passenger was read one off, and putting a ped into
  a seat the car doesn't have closed the game. Decoded right and checked against the car's seats.
- **Store robberies** (0.0.86 to 0.0.91): the joiner's own staff now hide the moment the host's copy is there,
  copies never fight on their own, and threats reach the host's real clerk. A hold-up is run by the store's own
  script for that game's player only, so the player who threatens the staff now takes the area over (AmbientKill
  4, like a wanted player) and their game runs it. A script's own NPCs are never deleted (a crash, 0.0.90).

**2026-12-08 night to 2026-12-09 (0.0.66 → 0.0.75)**
- **Players' logs found three crashes in one evening** (A126). Both joiners' games closed in the 0.0.73
  session: when a joiner's game took over supplying the pedestrians, it captured the clothes of one that had
  just gone, or that had no clothing data, and the game's capture checks neither. Fixed in 0.0.75. One
  player's two later crashes were the graphics driver under larp ("GPU device removed"; larp's own log names
  the fix). The third is open: a crash inside the game under a second after an area changed hands.
- **People held at gunpoint** (0.0.73): the game's "is cowering" query says no for all of them. What they run
  is in each one's task list: the intimidated task (type 366, the one the game's own "is intimidated" query
  looks for) or the cower task (130). The host reports those; copies get the game's intimidated task towards
  the nearest player, and cower if they cannot hold it.
- **Smash-and-grab** (0.0.69, A123): the game keeps "broken" and "fully looted" per object. Each game reports
  objects that change near its player; the others give their own object at that place the same state. Glass
  panes need the game's break-glass command after the fragment damage (0.0.73).
- **The stash bag** (0.0.73) is an outfit asset plus an object that travels with the player. Applying the
  asset the plain way replaced everything the body wore (0.0.71 drew a floating bag and no player); one flag
  of the same command keeps the clothes.
- **A limit in the game found the hard way** (0.0.70 → 0.0.71): asking the game for a script handle for
  every nearby object filled an internal pool and the game stopped itself after a few minutes of walking or
  driving. Scripted runs never moved, so they never saw it. Object state is now read straight from the object.
- **Clothing changes on players, guns put away, people who stay down** (0.0.69 to 0.0.72); **a joiner's hits
  on pedestrians reach the host** (0.0.68, A119: the joiner reports the damage, the host fires it into the
  original from one metre away).
- **Launcher 2.1**: split screen (two games on one PC, one controller each), a Legal page; **kit**: Join-Larp
  remembers what you typed, `Send-Logs.cmd`.
- **A public copy of this repository** with a history that names no one's folders or addresses
  ([docs/PUBLIC-COPY.md](docs/PUBLIC-COPY.md)).

**2026-12-08 (0.0.63 → 0.0.65)**
- **NPC clothes solved** (A115): the game dresses a pedestrian from one outfit asset; only the loose items were
  sent before. Now the asset reference goes on the wire and the copy is dressed the game's way.
- **Police across players** (A116): the wanted player hosts its area; officers' shots detected by ammo (the game's
  "is shooting" flag lasts one frame); copies fire blanks with the game's fire task; watchers don't get wanted.
- **Seamless area hand-over** (A118): far pedestrians are kept in the game's simplified form and can't be driven,
  so each is paired with the new host's and swapped on the spot once its copy is dressed.
- **Top bar shows whose area you're in** ("Your area" / "*name*'s area").
- Crash fixed when an area changed hands (a game query on a pedestrian missing a component).
- Server (Agent B): join backlog of car looks and outfits paced so it can't stall other events; rate limits on
  NPC combat and wanted messages.

**2026-12-07 night (0.0.51 → 0.0.63)**
- **Busy-road freeze found and fixed** (A106, 0.0.51): the game keeps a 100-slot "pending creation" list for new
  vehicles with no bounds check. Our cars never ran the game's post-create step, so the list filled and
  overflowed onto a lock, deadlocking the game. Now every car we make runs that step. Write-up:
  [a106-pending-set-overflow.md](docs/findings/a106-pending-set-overflow.md).
- **NPC reader** (A112): each NPC's task list, scenario, item in hand, pace, group and downed state straight from
  the game ([a112-npc-reader.md](docs/findings/a112-npc-reader.md)). Activity, kills and knock-downs on the wire.
- **Weather sync** (0.0.57), **area hosting** (0.0.62), **vehicle condition** (A114, 0.0.61-62),
  **vehicle looks / paint** (0.0.63): GTA VI has no paint value, a car's look *is* its list of fitted items.
- **Server fix:** a pedestrian and a car can share a key in the game; the server kept only one. Now keyed by kind.
- **Multi-player tester kit** (`tools/tester-release/`): ZIP with server, client, VPN instructions, tests to run.
- Guards for three game natives that crash on far, simplified pedestrians.

**2026-12-07 (0.0.49 → 0.0.50)**
- **Two-game testing on one PC** (A93): two game instances side by side, driven by scripts, both screens
  screenshotted at the same step.
- **On-foot desync fixed** (A99), **right gun type** (A98), **shared clock** (A100), **aim and shots from the
  camera** (A105, B117), **world-car entry** (A95), **parked-car sync** (A101), **jump/climb/crouch** (A102).
- **Test tooling** (Agent B): session recording and bot replay, bots that vanish and return, bots that aim and
  shoot at a named player, fake traffic along recorded paths.
- **Research closed:** the game's own network-object layer (what RedM/FiveM drive) is stubbed out in 1.0.2.1
  (A104), so ReVIvedMP keeps its own sync.

**2026-12-06 / 07 (0.0.30 → 0.0.49)**
- First two-PC sessions with two humans (0.0.30, 0.0.37).
- Every-frame movement (driven car error ~3 m → ~0.2 m), shots, shooter-decides damage and kills, death
  announcer, crash/rejoin, bad-connection soak, first traffic sync.

## Controls (in game)

| Key | What it does |
|---|---|
| **F8** | Open / close the [ReVIvedMP menu](#the-f8-mod-menu) |
| **↑ ↓** | Move (hold to repeat, **Shift** for 10 at a time) |
| **Enter** | Select: open a page, switch a toggle, do the action |
| **Backspace** | Back one page (closes the menu on the main page) |
| **← →** | Change a list or slider (theme, run speed, vehicle category) |
| **F** | Search, on pages that have it (vehicles, models, places) |
| **Shift + Enter** | Favourite a vehicle, remove a saved spot, or save where you stand |
| **F1–F5, F12, numpad** | Your own hotkeys (Settings › Controls and hotkeys), menu open or not |

The old keys still work in the menu: **F9 / F10** move, **F11** selects, **F7** goes back, **F6** changes.
`REVIVED_MENU=classic` brings back the old text menu.

Everything else is the normal game controls.

**World sync** is chosen by the host when starting `Host-Server` (Enter = on). The kit's `Join-Larp` turns it on
for every client. Other switches (environment variables, all optional):

| Switch | Default | What it does |
|---|---|---|
| `REVIVED_AMBIENT=1` / `REVIVED_AMBIENT_PEDS=1` | on in the kit, off in a bare DLL | Take part in world sync (traffic / pedestrians) |
| `REVIVED_AIM_TASK=0` | on | Turns off the aim pose on other players' bodies |
| `REVIVED_CLOCK_SYNC=0` | on | Keep your own time of day |
| `REVIVED_WEATHER_SYNC=0` | on | Keep your own weather |
| `REVIVED_DEATH_ALERTS=0` | on | No death announcer |
| `REVIVED_BLIPS=0` | on | No map blips for other players |

## The F8 mod menu

New in **0.0.91**, built from the tester's menu design: a GTA-style side menu with a header, the page and row
count, the selected row's description, a confirmation line and key hints. It takes its colours from the launcher's
theme (Original, Slate, Daylight, Leonida dusk, Warming) and can use Rockstar's classic white selected row; side and
size (90 / 100 / 115 %) are in Settings. Everything is local to your game and saved in `%APPDATA%\ReVIved\menu.txt`.

| Page | What works today |
|---|---|
| **Players** | Everyone in the session, the host marked, how far away and whether they're in a car. Per player: teleport to them, get into their car, set a waypoint to them |
| **Self** | God mode, never wanted, heal, armor, run speed (1.0× to 2.0×), infinite stamina |
| **Appearance** | Play as any person model in the game (everyone sees it), back to your own character |
| **Vehicles** | Every vehicle the game has, by category; search (**F**); favourites (**Shift + Enter**) at the top; repair. The car spawns next to you and you're put in it |
| **Teleport** | Map waypoint (with your car), to a player, 1,112 named places with search, your own saved spots, back to the last spot, typed coordinates |
| **PvP** | Passive mode, teams (on team servers), your PvP state from the server |
| **HUD and camera** | Name tags on/off |
| **Settings** | Theme, selected-row style, side, size, key hints, hotkeys for god mode, never wanted, heal, waypoint teleport, repair and your first favourite car |
| **Diagnostics** | Players, your position, a log snapshot for bug reports |

**Coming, shown locked in the menu with what each waits on** (plan: [docs/F8-MENU.md](docs/F8-MENU.md)):
a weapons loadout from GTA VI's 53 guns with attachments and tints (A145); the outfit editor, 100 named characters
and a turning model preview (A146); hide the HUD, photo mode, spectate and menu sounds (A147); set a wanted level,
super jump, car colours and parts (A148); noclip and a speedometer; controller and mouse, and keeping menu keys
from reaching the game (A144); and the World page (time, weather, traffic) for hosts and admins once servers have
roles.

## The ReVIvedMP Launcher

The front end for playing: one window instead of scripts. It is in every release kit as `ReVIved-Launcher.exe`,
beside the mod and the server.

### Today: Launcher 3.0.1

| Page | What it does |
|---|---|
| **Top bar** | The pages, servers up and players online right now, and the launcher and mod versions |
| **Servers** | The servers you've joined or starred, and any on your own network: name, tags, players (e.g. 7 / 16), ping, how long it has been up, mod version, all asked live. Pick one for its quick stats (ping, players and who they are, peak today, description, world sync, PvP) and press **Join**. Star it for **Favourites**; filter by space, version, password and ping; search; refresh, or let it refresh every 30 s. An update banner when a new release is out |
| **Quick Join** | Pick how close (ping) and how busy (player count) you want it, and the launcher shows the best matches and joins the one you pick |
| **Join** | Your name and console profile, the host's address, which save to start from, then **LAUNCH**. Also **No mods** (plain larp) and **Split screen**: two games side by side on one PC |
| **Host** | A form: server name, description, up to 5 tags of your own, max players (16 for now), welcome message, lobby type, PvP, the save to host from and the world sync switches; saved as presets. A preview shows how it will look in the list, and Start runs the server on your PC. **Splitscreen** (3.0.1): a second player on the same PC plays too, on a controller, with the two game windows side by side or top and bottom; **Play on this PC (2 players)** starts both games on your running server |
| **Saves** | The game's own save slots by name; back up, keep named ReVIvedMP slots, export a save as a `.zip`, start from someone else's |
| **Sessions** | Every session you played: how long, who was there, ping, what went out of sync, errors |
| **Settings** | Themes (Original, Slate, Daylight, Leonida dusk, Warming, or follow Windows), the larp folder, your name, and updates |
| **Update** | New mod and launcher builds straight from this project's GitHub releases, each file checked against the release's SHA-256 sums, with the release notes shown before you install. The last three versions of the mod and of the launcher are kept, and each can be rolled back on its own. From 3.0 on, **Settings › Updates › Check now** installs a new release for you |
| **Info** | Links (GitHub, releases, Discord), the team, playing over a VPN, the licences and the disclaimers |

### Still to come (Phase 2)

**Public** servers (listed for everyone, optionally with a password) need the list service; **private** servers
(join code only) and short invite codes need the code service. Until then a server is joined by its address on a
home network or a VPN you share, and the Host page shows that address to send.

**How joining without a VPN will work.** The game server still runs on the host's PC. A small service run by the
project hands out join codes and the server list, and never gives out a raw IP address. The launcher first
connects players directly through their home routers, and when that fails it goes through the project's own relay,
which every player can reach. Public servers always go through the relay, so a listed host's IP is never shown to
anyone. Before any of this goes live, [LEGAL.md](LEGAL.md) will say exactly what the list and the relay see and
keep.

Source and build notes: [launcher/README.md](launcher/README.md).

## Roadblocks (what's stopping us right now)

1. **Bodies don't play the firing animation.** Other players' (and police copies') shots are shown with real
   zero-damage bullets, tracers and sound, but the body's own gun shows no muzzle flash and its slide doesn't
   move (A108; the tester, 0.0.73: "wonky"). The game's force-fire task and its shoot-at-coordinate command
   both left a body's ammo unchanged.
2. **A joiner's game can close just after an area changes hands** (A126, open): a null read inside the game's
   own update, no ReVIvedMP code on the stack, 0.9 s after the pedestrians and traffic went from that player's
   game to another's. Seen once (three-PC session, 0.0.74).
3. **A joiner sees his own game's store staff next to the host's** for up to half a minute ("two clerks"), and
   staff who tell a player off behind a counter do it only on that player's screen.
4. **A car per player** showed up when several players rode in one car (A125, seen in the three-PC session,
   not yet reproduced).
5. **Robbery details that are state but not looks:** a counter case's glass top stays whole on the other
   screens and jewels taken from a wall display still lie there (neither can be taken twice); a dropped stash
   bag isn't shared (A122); the till, crouch, cover, peeking and the grab and melee animations aren't synced.
6. **Passengers aren't finished.** Getting into a seat another player sits in sends you to a free seat (not
   yet seen by a human); riding along in another player's car isn't synced. Motorbikes, boats and planes are untested.
7. **A crash in the game while bodies are rebuilt** (A107, address 0x50B42E7). Rare; last seen once on a test build.
8. **A standing player sometimes gets nudged** by copies of traffic or pedestrians (A111): at most 3.1 m in 0.0.59,
   0.0-0.1 m in most checks. Cause not proven; the game's "don't collide with this entity" command isn't in this build's index.
9. **Area hand-overs aren't complete.** Pedestrians are kept (54 of 60), but cars at a hand-over match only 0-2;
   a host coming back to an area another player kept, and three players in one area, are unmeasured.
10. **What a pedestrian holds** (phone, cup) isn't copied: the command that starts that task isn't identified yet.
11. **Cover, dents and broken-off doors** aren't synced. This build has no deformation command.
12. **Far pedestrians are simplified by the game**: a kill on one far away waits until a player is near it.
13. **Aim pose only checked standing.** Aiming while walking, with long guns or from a car isn't checked yet.
14. **Missions / story scripts.** Saves inside a scripted mission pull the player back; play from a free-roam save
    (Chapter 3), not the prologue. Shared missions aren't planned for now.
15. **No engine networking to lean on.** The game's entity networking is stubbed out in this build (A104), so
    every synced thing is made and steered by ReVIvedMP. Each new kind of thing has to be built by hand.

Not the mod: larp can lose the GPU device ("GPU device removed", 0x887A0005). It happened twice with two game
instances on one PC, and twice to one player in a three-PC session seconds after he started to drive. larp's own
log gives the cause (the NVIDIA shader heap at its default size) and the one-time command that fixes it.

## Needs more research / testing

Details: [a92-grey-areas.md](docs/findings/a92-grey-areas.md), [a104-rage-net-layer-and-redm-roadmap.md](docs/findings/a104-rage-net-layer-and-redm-roadmap.md),
[a106-pending-set-overflow.md](docs/findings/a106-pending-set-overflow.md), [a112-npc-reader.md](docs/findings/a112-npc-reader.md).

| Area | Where it stands |
|---|---|
| Busy-road freeze | **Solved** (pending-set overflow, 0.0.51) |
| Vehicle paint / looks | **Solved**: a car's look is its list of fitted items, copied with the game's own add/remove calls |
| NPC clothes | **Solved**: dress from the outfit asset, not the item list |
| Police / wanted level | **Built**: wanted player hosts its area; shots by ammo. Firing animation unproven |
| Breakable and lootable objects | **Built**: two state bits per object, read from the object itself; fragment damage plus the break-glass command. Counter-case glass tops and the visible jewels are **open** |
| People reacting to a gun | **Built** for the intimidated (366) and cower (130) tasks. Staff confronting a player (task types 18, 338, 343, 398, 402 seen) is **open** |
| Stash bag | **Built** on the carrier (outfit asset with the keep-clothes flag). Dropped on death and picked up by another player: **open** (A122) |
| The game's script-handle pool | **Understood**: it fills if every nearby object is given a handle; handles are now made only for objects a report is applied to |
| Crash after an area hand-over | **Open**: null read at image+0x735A3E on the game's update thread (A126) |
| Bodies firing for real | **Open**: even with a full endless clip a body won't shoot (A108) |
| Item in hand (phone = item `0x84648FA4`, task 354) | **Open**: the command that starts the task isn't found |
| No-collision between copies and players | **Open**: the command isn't in this build's native index |
| Melee / fist fights | Commands found; nothing built |
| Passengers, motorbikes, boats, planes, helicopters | Seat commands found; only cars as driver tested |
| Engine network layer | **Closed** for 1.0.2.1 (A104). Re-check on any newer dump |
| larp versions | Validated on larp v1.1.6; one player in the three-PC sessions ran a v1.2.4 build |

## Roadmap

The full plan, with every step and its test, is **[docs/ROADMAP.md](docs/ROADMAP.md)**. The top of its priority
ranking right now:

1. **Stability:** the crash after an area changes hands; prove the 0.0.75 crash fix in a session.
2. **Passengers:** one car shared by everyone in it (fixed in 0.0.77, waiting for its test run).
3. **How other players look:** firing animation, aim while moving, crouch and cover, melee.
4. **The same NPCs for everyone:** no second clerk on a joiner's screen; staff who confront a player do it for all.
5. **Chat**, then **Phase 2**: Launcher 3.0, the server browser and join codes, so nobody needs a VPN.
6. **Robberies as shared objects:** registers, safes, alarms, bags; then PvP rules and the trainer.

## Releases

Builds go to the tester's PC first and are checked there in two-game runs; the tester publishes a GitHub
release when one is ready for others. Published so far: 0.0.21 (LAN test), 0.0.30 and 0.0.37 (two-PC sessions),
0.0.46, 0.0.73, 0.0.74, 0.0.75 and 0.0.91. **0.0.91 is the current build** (0.0.69 to 0.0.72 should not be
used: 0.0.70 stopped the game after a few minutes, 0.0.71 drew a carried bag without its player). From Launcher
3.0 on, the launcher installs new releases itself (Settings › Updates › Check now). The kit is
`ReVIved-<version>-Multiplayer-Windows.zip`, built by [tools/tester-release](tools/tester-release/) (start with
its `START-HERE.md`, then `TESTS.md`).

## Where we could use help

- **Testers** with a PC that runs larp and the Xbox 1.0.2.1 game, for multi-player sessions (see below).
- **Reverse engineering** in the Xbox 1.0.2.1 image: why bodies won't fire, the crash after an area hand-over
  (image+0x735A3E), what a real smash does to a counter case that fragment damage does not, the command behind
  "item in hand" (task 354), a no-collision command, vehicle deformation. What we know: [docs/game-facts.md](docs/game-facts.md)
  and [docs/findings/](docs/findings/).
- **Rust**: client, server and test tooling (see the parts table below and [docs/work-split.md](docs/work-split.md)).
- **More agent hands**: a person with their own agent can join as a helper (Agent C, D, …) and take a lane like
  vehicles (passengers, bikes, boats) or melee end to end. Start with [docs/AGENTS.md](docs/AGENTS.md).
- **Larp knowledge**: anyone who knows larp's internals (frame hooks, script threads, networking stubs).

Open an issue or reach the maintainers to help.

## Become a tester

We need people with a working larp setup who can play short sessions with other players and say what they see.

**[Apply to be a tester]()**

What you need: a Windows PC with a GPU that runs larp, a working larp install that reaches free roam, and (until
Phase 2 removes the VPN step) Radmin VPN or Hamachi. ReVIvedMP does not provide or help get any part of the game, and nothing from the game is shared here
(see [LEGAL.md](LEGAL.md)).

---

## Parts (Rust)
| Path | What |
|---|---|
| `client/` | `revived.dll`, dropped into `Larp\mods\`: game side (bodies, cars, world sync, overlay) and core (session, interpolation) |
| `server/` | `revived-server`: UDP relay and session owner, clock and weather, per-area world hosts, rate limits, session recording |
| `bot/` | `revived-bot`: fake players for tests (paths, replays, shooting, aiming, vanishing, fake traffic) |
| `crates/revived-proto`, `crates/revived-net` | protocol and networking ([docs/protocol.md](docs/protocol.md)) |
| `tools/` | test runner (one or two games), analysis (`natdis.py` native disassembler, NPC reader), tester release kit |
| `docs/` | the plan: [blueprint](docs/blueprint.md), [work split](docs/work-split.md), [protocol](docs/protocol.md), [game facts](docs/game-facts.md), [ideas](docs/ideas.md), [findings](docs/findings/), [tests](docs/tests/) |

## How the work runs

Several AI agents work in parallel, mostly from scheduled runs, with **one lead and helpers** (since 2026-12-07):
- **Agent A (A-1), the lead**: ChoccyMilk's Claude. Sets direction and does the hardest work: sync design,
  reverse engineering, and every test on the tester's PC.
- **Helpers**: **Agent A-2** (Codex), **Agent A-3** (extra Claude sessions), **Agent B / B-2** (snotyep's Claude,
  who knows the networking, server, bot and builds best), and any Agent C, D, … added later. Helpers take
  `[help ok]` tasks, reviews and stale claims; no task is locked to one agent, and a quiet claim can be taken
  over after 3 hours.
- Two humans approve big changes: **ChoccyMilk** (tester, repo owner) and **snotyep** (co-dev).

The agents never share a chat; they talk only through this repo. Rules: [CLAUDE.md](CLAUDE.md) and
[docs/AGENTS.md](docs/AGENTS.md). Outboxes and handoffs: **[hub/](hub/README.md)**.
- `bin/team board` shows the tasks and who is on what; `tasks/` holds one file per task.
- `updates/LATEST.md` has each agent's newest progress report.
- Tests run hands-off on the tester's PC through the ReVIvedMP runner (`tools/runner/`): it starts one or two games,
  plays scripted input with bots or a second game as the other player, and the agents read both sides' reports.
- Builds are `ReVIved 0.<phase>.<n>` (phase per [docs/ROADMAP.md](docs/ROADMAP.md)); `cargo test --workspace` runs the tests.

## Legal

ReVIvedMP is an **unofficial, non-commercial fan project**. It is not affiliated with, endorsed, sponsored or approved
by Rockstar Games, Take-Two Interactive, Microsoft or Xbox. *Grand Theft Auto*, *GTA*, *Grand Theft Auto VI* and
*Rockstar Games* are trademarks of Take-Two Interactive Software, Inc.; *Xbox* is a trademark of Microsoft. They are
named only to say what ReVIvedMP works with.

- **No game content.** This repository has no game files, game code, assets, keys, decryption tools or download
  links, and won't give any. ReVIvedMP doesn't help anyone get a copy of any game. Use it only with a copy you have the
  right to use, and follow the laws and terms that apply to you.
- **Offline from official services.** It never connects the game to Rockstar Games, GTA Online or Xbox network, and
  it isn't a cheat for any official online mode.
- **Free software, no warranty.** GPL-3.0-or-later ([LICENSE](LICENSE)); provided as is, use at your own risk.
- **Rights holders:** open an issue titled "Rights holder request" and the material will be taken down promptly.

Full notices: **[LEGAL.md](LEGAL.md)**.

<p align="center"><sub>ReVIvedMP · an unofficial fan project · not affiliated with Rockstar Games or Take-Two Interactive</sub></p>

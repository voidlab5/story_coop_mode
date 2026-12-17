# ReVIvedMP roadmap: phases, milestones and steps

Written 2026-12-09 by Agent A at the tester's request ("it isn't as simple as 5 steps"). It replaces the five
milestones M0–M5 in [blueprint.md](blueprint.md) §8 as the plan of record. M0–M3 were met and stay as history
(Phase 0 below). Inputs: what the 0.0.66–0.0.77 builds and the first three-PC sessions taught us, and a research
report on GTA VI's confirmed systems and on FiveM, RedM, SA-MP/open.mp, vMenu, txAdmin, Minecraft's Essential mod
and Valheim (summarised where it is used; sources are in the report the tester holds, not here).

**How to read it.** A *phase* is a goal a player would notice. A *milestone* is one part of it. A *step* is one
piece of work small enough for one task, with a **done when** that names the test that proves it. Every step
has an ID (`P2.3.4` = phase 2, milestone 3, step 4); tasks name the step they serve (`A131 (P1.2.1) ...`).

**Test levels** (weakest to strongest; a step names the level that must pass):
| Level | What it is |
|---|---|
| Unit | `cargo test`, protocol/server/bot/client-core |
| Bot | runner job: one real game, `revived-bot` as the other players (also NAT/loss simulation) |
| Two-game | runner job: two real games on the tester's PC, both logs agree, screenshots of both screens |
| Hand-played | the tester plays one game of a two-game run and marks what he sees with F4 |
| Session | two or more humans on their own PCs; every player hands in Send-Logs |
| Soak | a session or bot run of 1 hour or more, counters checked for drift and growth |

"Done" needs the named level *and* a written result (findings doc or task notes with numbers). A screenshot is
needed for anything that is about looks: two logs that agree are not proof that it looks right.

**State marks:** ✅ done (level passed) · 🟡 built, not yet proven at its level · 🔴 open, known broken ·
⬜ not started.

---

## Priority ranking: what to sync and test next

The ranking weighs four things: does it break a session (crashes, desync that makes play impossible), does every
player run into it in the first ten minutes, is it at the centre of GTA VI's own design (crime: robbery,
evidence, money, police), and what it costs. Work goes top to bottom; a lower item may start when an upper one is
blocked (waiting for the PC, a decision or a human).

| Rank | System | Why here | Phase step | State |
|---|---|---|---|---|
| 1 | **Trainer (urgent, set by the tester 2026-12-09)**: teleport to waypoint, model switcher, god mode, never wanted, vehicle spawner by category, player chooser (teleport to a player or into their car) | Every session uses it; the tester moved it to the top; makes testing faster too | P3.4, P3.5, P3.7 | 🟡 0.0.79 built, untested in game; the tester's menu redesign replaces the F8 menu (A143, plan in [F8-MENU.md](F8-MENU.md); research A144–A148) |
| 2 | **PvP on/off and shooting Jason/Lucia (urgent, set by the tester 2026-12-09)**: passive/PvP from the F8 menu, and bodies of other players that the game lets you damage (story protagonists are protected by default) | Players can't hurt each other at all today; the server rule (B129) is useless until hits land | P3.2 | 🟡 server rule in 0.0.78; client toggle and body damage in 0.0.79, untested |
| 3 | **Phase 2: Launcher 3.0 (next after ranks 1–2, set by the tester) and joining without a VPN** (server list, Quick Join, join codes, relay, lobby types, updater) | The VPN step is the biggest barrier for new players; half of the project's goal | P2 | 🟡 launcher designed; ⬜ the rest |
| 4 | **Crashes and stability** (hand-over crash, outfit capture, GPU device advice, crash pipeline) | A session that ends is worth nothing; joiners closed 4 times in the first three-PC sessions | P1.1 | 🔴 hand-over crash open; capture fix 🟡 |
| 5 | **Passengers and shared cars** | Players ride together within minutes; "a car per player" seen in the first session | P1.3 | 🟡 0.0.77, untested |
| 6 | **Remote firing, aim, stances, melee** | The other player is what you look at most; firing "looks wonky" | P1.2 | 🔴 firing; ⬜ stances, melee |
| 7 | **Same NPCs and staff for everyone** | Two clerks, staff only scolding one player: breaks robberies and immersion | P1.4 | 🔴 |
| 8 | **Text chat and session basics** | Every multiplayer mod has it; also the admin command line | P1.5 | 🟡 Agent A (took over from A-2): chat queue for commands in 0.0.79 |
| 9 | **Robbery objects** (registers, safes, alarms, bags, staff) | GTA VI's core loop; the smash-and-grab part already works | P4.1–P4.6 | 🟡 cases, glass; ⬜ the rest |
| 10 | **Evidence-based wanted level** (face/outfit/vehicle known, incident zones, witnesses) | GTA VI's police design; builds on the wanted sync we have | P5 | 🟡 stars sync; ⬜ evidence |
| 11 | **Money and fences** (cash, bank, bags until fenced) | Gives robberies a point; must be one ledger | P4.9 | ⬜ |
| 12 | **Friends, presence, invites** | Finding your friends once the server list works | P2.9 | ⬜ |
| 13 | **Vehicle state** (fuel, trunk, locks, alarms, trackers) | Small, and the per-entity state store makes it cheap | P6.2 | ⬜ |
| 14 | **ATMs** (rob at the wall; tow one out if the game has it) | Fan favourite; needs the robbery framework and passengers first | P4.8 | ⬜ |
| 15 | **Bank heists** (instanced, multi-stage, police perimeter) | High value, high cost; needs ranks 7, 10, 11 | P4.10 | ⬜ |
| 16 | **Bikes, boats, aircraft** | Common, but cars cover most play | P1.3 | ⬜ |
| 17 | **Regional weather and hurricanes, wildlife, interiors** | The world "feels" the same; not session-breaking | P6 | 🟡 weather (global) |
| 18 | **Save-and-resume host, long sessions, bigger sessions** | Matters once people play for hours | P2.10, P2.12, P7 | ⬜ |

Not on the list on purpose: the story missions (the game's scripts assume one player; shared free-roam jobs
instead, P6.6), the in-game phone UI (our own overlay does chat, invites and photos), and anything that touches
official online services (never).

---

## Phase 0: foundations (old M0–M3) ✅

| Step | What | Level | State |
|---|---|---|---|
| P0.1 | DLL loads under larp, logs the local player; server and bot run; protocol tests in CI (old M0) | Unit, Bot | ✅ |
| P0.2 | Ghosts: name tags and map blips follow other players (old M1) | Bot | ✅ |
| P0.3 | Puppets on foot: other players as real characters that walk, run, die, respawn (old M2) | Two-game | ✅ |
| P0.4 | Vehicles: other players' cars follow them with the driver seated (old M3) | Two-game, Session | ✅ |
| P0.5 | Two humans on two PCs (old M4, first part) | Session (0.0.30, 0.0.37) | ✅ |
| P0.6 | Shared world basics (old M5): clock, weather, character and outfit, weapons, shots, damage, traffic, pedestrians with clothes, police and wanted, car looks, area hosting | Two-game | ✅ (details in the README's feature tables) |

---

## Phase 1: a session you can actually play

**Goal:** three or four humans on their own PCs play for 30 minutes (drive together, shoot, rob a store, die,
respawn) and no game closes. **Exit test:** a Session at that size and length, run from a checklist in
`tools/tester-release/TESTS.md`, every player's Send-Logs ZIP read, a findings section with the numbers.

### P1.1 Stability
| Step | What | Done when | State |
|---|---|---|---|
| P1.1.1 | Crash reports from every player (Send-Logs, log digest, `docs/crash-reports/`) | A crash in a session reaches the lead as a digest | ✅ 0.0.74 |
| P1.1.2 | NPC outfit capture only for peds in the pool with a clothing component (A126) | Two-game run with area hand-overs, no exception; then a Session | 🟡 0.0.75, run queued |
| P1.1.3 | The crash after an area hand-over (null read image+0x735A3E, A126) | Cause found; a Two-game run that hands an area over 20 times without a stop | 🔴 |
| P1.1.4 | A107 crash while bodies are rebuilt (0x50B42E7) | Cause found or not seen in 5 Soak hours | 🔴 rare |
| P1.1.5 | F4 recorder on in every game (not only with a command file), markers named in the client log | A player's F4 press shows in his Send-Logs digest | ⬜ |
| P1.1.6 | larp's "GPU device removed": its own fix in the kit notes and the launcher (check the shader heap, offer the command) | Launcher shows the warning on an affected PC | 🟡 notes only |
| P1.1.7 | Soak: one hour, three bots + two games, counters flat (handles, pools, memory, bodies) | Soak passes with no growth | ⬜ |
| P1.1.8 | Exit test of Phase 1 (above) | Session passes | ⬜ |

### P1.2 How another player looks
| Step | What | Done when | State |
|---|---|---|---|
| P1.2.1 | Firing animation on bodies: muzzle flash, slide, recoil (A108) | Hand-played: the tester sees the other player fire like a player; Two-game: the body's own gun fires | 🔴 |
| P1.2.2 | Aim pose while walking, running, with long guns, from a car | Two-game, aim within 5° in each case, screenshots | 🟡 standing only |
| P1.2.3 | Reload and weapon switch animations | Hand-played | ⬜ |
| P1.2.4 | Crouch, cover, peek, gun behind the back | Two-game (stance flags agree) + screenshots | ⬜ |
| P1.2.5 | Melee: punches, kicks, gun-butt, takedowns, and their damage | Two-game: hits land once on both sides | ⬜ |
| P1.2.6 | Grab and use animations (cases, registers, doors, pickups) | Hand-played | ⬜ |
| P1.2.7 | Ragdoll, falls, getting up; injured walk | Two-game | ⬜ |
| P1.2.8 | Hair, body shape, tattoos, held items (phone, cup) | Two-game, screenshots | ⬜ |

### P1.3 Vehicles together
| Step | What | Done when | State |
|---|---|---|---|
| P1.3.1 | Passenger rides in the driver's car, no car per player (A125) | Two-game at 6/15/25 m/s (c93-110-dry), then a Session | 🟡 0.0.77 |
| P1.3.2 | Getting into a seat another player sits in; swapping seats; driver leaves, passenger takes over | Two-game | 🟡 seat choice exists, unproven |
| P1.3.3 | Drive-by: the passenger aims and shoots from the car | Two-game: shots from the passenger seat land the same | ⬜ |
| P1.3.4 | Cars at an area hand-over keep their place (0–2 of N today) | Two-game: 90 % of cars kept | 🔴 |
| P1.3.5 | Smoothness at speed (over 30 m/s), crashes between player cars | Two-game, error under 1 m at 30 m/s | 🟡 |
| P1.3.6 | Motorbikes and bicycles (rider seated, lean) | Two-game | ⬜ |
| P1.3.7 | Boats and jet skis | Two-game | ⬜ |
| P1.3.8 | Helicopters and planes (higher update rate, extrapolation) | Two-game | ⬜ |
| P1.3.9 | Damage: dents, broken-off doors, burst tyres (needs a deformation command) | Two-game, screenshots | 🔴 no command found |

### P1.4 The same world for everyone
| Step | What | Done when | State |
|---|---|---|---|
| P1.4.1 | A joiner's own NPCs gone where the host's copies stand ("two clerks"; A117) | Two-game in a store: one clerk on each screen within 5 s of arrival | 🔴 |
| P1.4.2 | Staff and NPCs who confront a player (behind the counter, followed, provoked) do it on every screen | Two-game: the copy runs the same confront task | 🔴 |
| P1.4.3 | NPC reactions: cower, hands up, flee, fight back (intimidated 366 / cower 130 done) | Two-game per reaction | 🟡 two of five |
| P1.4.4 | Parked cars the same for everyone (re-measure after the server fix) | Two-game, 90 % matched | 🟡 |
| P1.4.5 | Three players in one area; the area host leaving | Bot + Two-game | ⬜ |
| P1.4.6 | Doors, gates, barriers, breakable props in general (beyond cases and glass) | Two-game | 🟡 objects module |
| P1.4.7 | Pickups and dropped items (weapons, cash, bags) | Two-game: picked up once | ⬜ |

### P1.5 Session basics
| Step | What | Done when | State |
|---|---|---|---|
| P1.5.1 | Text chat: all, nearby, team; slash commands | Bot + Session | 🟡 A-2's task, stale 30 h |
| P1.5.2 | Join/leave/death feed, kick reasons shown | Bot | 🟡 death feed done |
| P1.5.3 | Player list with ping, area owner, PvP state | Two-game | 🟡 |
| P1.5.4 | Version and mod check with a clear message (wrong build, wrong larp) | Bot | 🟡 server floor only |
| P1.5.5 | Reconnect after a drop to the same body and car | Bot | ✅ crash/rejoin |

---

## Phase 2: easy joining: the ReVIvedMP Launcher 3.0 and community servers

**Goal** (tester, 2026-12-09): ReVIvedMP becomes two things, a fully synced world (Phases 0, 1, 3–6) *and* joining
as easy as the big community-server mods: open the launcher, see the servers that are up, press Join or Quick Join,
and be in the game from any home connection, with no VPN, no port forwarding and no IP address shown. Hosting is a
form in the launcher, not a script. **Exit test:** a Session with players on at least three different home networks,
some joined from the server list and some by code; the share of direct versus relayed connections measured; and one
player who has never used ReVIvedMP installs the launcher and joins a listed server with no help.

### Design inputs
- **Transport** (from the research): keep `revived-server` as the authority and put it behind a Rust QUIC layer that
  punches through NAT and falls back to our own relay (iroh is the candidate: dial by public key, end-to-end
  encrypted, ships a relay). Keep this layer free of game code so it stays useful whatever happens to the game side.
- **The launcher** (mockups "ReVIved Launcher 3.0", 2026-12-09, held by the tester; reviewed screen by screen):
  - *Servers*: one tab (the old "Find a session" folded in). Table: favourite star (click to toggle), name with a lock
    if passworded, tags, players / max with a bar, ping, up for, mod version. Quick stats for the selected server:
    host and region, description, ping with lowest/highest, players connected with peak today, up since, world sync,
    the player list with each ping, a version check line, JOIN, Favourite, Copy invite code. Tabs All / Favourites /
    Recent / On my network; search; filter chips; a footer with Refresh, "updated N s ago" and auto-refresh every 30 s;
    a join-code box; a **Quick Join** button.
  - *Quick Join* (sub-view of Servers): ping limit and player-count filters, version and password checkboxes, the best
    matches with the reason each fits, JOIN.
  - *Host*: server name (≤ 48 characters), description (≤ 200), tags made up by the host (no fixed list, ≤ 5,
    ≤ 20 characters each), max players 2–64, lobby type, save to host, sync switches, a live preview of the list
    entry, the join code with New code, START SERVER, Save as preset (with a preview of what is saved; the password
    and join code are not), Load preset (a dropdown of saved presets).
  - *Lobby types*: **Public** = listed; optional password, then listed with a lock and joinable only with it.
    **Private** = not listed; join code only. **Local / VPN** = not listed; the code works only for players on the
    host's network or a VPN they share; join by IP stays for this case.
  - *Update*: Installed vs Latest for the mod and the launcher; progress as one line of steps (download, verify,
    back up, install, restart); SHA-256 checked against the release's `SHA256SUMS`; **the last 3 versions of each
    are kept and each is rolled back on its own** (mod or launcher, never both by force); channel Stable / Test builds.
  - *Info*: links (GitHub, releases, Discord), the team (ChoccyMilk lead dev, snotyep dev, InkyScud and Micro.wav
    testers, Claude.ai support), built-on credits, licence, disclaimers.
  - *Top bar on every screen*: servers up, players online, and the launcher and mod versions labelled separately.
  - Look: the existing purple-on-black palette ("Original") is the default, no glow on buttons or cards, wordmark
    "ReVIvedMP".
  - *Settings › Themes* (tester, 2026-12-09): every scheme tried in the mockups ships as a choice, picked from cards
    with a small preview and applied at once: **Original** (default), **Slate** (lighter grey-blue), **Daylight**
    (light), **Leonida dusk** (warm purple, pink buttons) and **Warming** (dark grey; red only for the main actions,
    the selected tab, row and filters, the logo and bad ping; darker red links). Optional "follow Windows light/dark".
    The palettes are listed in the mockup's Settings screen; build them as one colour table per theme, not per-screen
    colours.
- **Infrastructure** (tester, 2026-12-09: "I'm the owner of this project"):
  - ChoccyMilk owns the VPS, the domain and every account behind them, with two-factor login. Anyone else who needs
    access gets their own login under his account, never a shared password.
  - The launcher talks to **hostnames under a domain the project owns** (e.g. `relay.` and `list.`), never to a
    hard-coded IP, so the server can move providers by changing DNS.
  - SSH keys, server signing keys (P2.1) and account logins never go in this repository (it is public); a second
    copy is kept offline, since losing a server key breaks its codes.
  - Where they run (tester, 2026-12-09: "my pc can host whatever would go on the VPS unless its super demanding"):
    **on the tester's own PC first**, no VPS. The code service (P2.4) and the server list (P2.6) are tiny (a few MB
    of memory, a few KB per lookup or heartbeat) and go behind a **Cloudflare Tunnel** on the project's domain: no
    port forwarding, and the PC's home address is never published. The relay (P2.3) is the only heavy part, about
    100 KB/s each way per relayed player ([protocol.md](protocol.md); about 360 MB per player-hour, 16 relayed
    players about 13 Mbit/s up and down). It needs a port forward and makes the PC's address visible to the players
    it relays, so where it runs is the tester's call (DECISION NEEDED (tester): relay on the PC, or the PC for the
    small services and a free VPS such as Oracle Cloud's Always Free tier for the relay only). Until P2.3, the P2.2
    spike can use iroh's own public relays. Because the launcher only knows hostnames, any service can move to a VPS
    later by changing DNS. When the PC is off, the list and codes are down and the launcher falls back to the servers
    it knows and joining by address, as today.
- **Privacy rule:** a public (listed) server always goes through the relay, so its host's IP is never published;
  private and local servers may connect directly.

| Step | What | Done when | State |
|---|---|---|---|
| P2.1 | Identity: an Ed25519 key per install and per server; names bound to keys; bans and allow-lists by key | Unit | ⬜ |
| P2.2 | Transport spike: iroh endpoint in server and client next to the current UDP (positions as datagrams, events as streams) | Bot over a simulated NAT (network namespaces) and over the relay | ⬜ |
| P2.3 | Our own relay (on the tester's PC or a VPS, see "Where they run"; owner and hostnames as above); throughput cap per session | Bot through the relay; bandwidth per player measured, provider choice confirmed | ⬜ |
| P2.4 | Rendezvous service (small Rust HTTP service): persistent server codes and one-time invite codes, never a raw IP, rate-limited lookups | Unit + Bot | ⬜ |
| P2.5 | Lobby types in server and launcher: public (optional password, listed with a lock), private (code), local/VPN (code on the host's network only; join by IP kept); relay-only for public | Two-game per type; a forged join to a passworded public server refused | ⬜ |
| P2.6 | Server browser service: signed heartbeat every 60 s with name, description, tags (≤ 5), players / max (≤ 64), uptime, version, lobby type; entries expire; clients measure ping themselves | Bot (lists, expires, refuses a forged heartbeat) | ⬜ |
| P2.7 | **ReVIvedMP Launcher 3.0**: the screens above (Servers with Quick Join and favourites, Host with presets, Update, Info, top bar) | Two-game by code and from the list on one PC; then Session | 🟡 built 3.0.0 (A139): every screen of the mockups, servers list from the 0.0.79+ status query (servers you know and your network); join codes and the public list wait for P2.4 / P2.6 |
| P2.8 | Updater (was P7.3): GitHub releases only, SHA-256 checked, mod and launcher separately, 3 kept versions, roll-back of either | Bot: update, roll back the mod alone, roll back the launcher alone | 🟡 built in 3.0.0 (A139): reads the real release list; first install on a PC still to check |
| P2.9 | Friends and presence: who is online and hosting, invite, accept | Session | ⬜ |
| P2.10 | Save-and-resume: the host snapshots world state every 60 s; another player can continue from it | Bot + Two-game | ⬜ |
| P2.11 | Abuse limits: join rate limits, lock server, rotate code | Bot | ⬜ |
| P2.12 | Max players: the host form allows up to 64; above the size measured in P7.1 the launcher warns | Bot at the warned size | ⬜ |
| P2.13 | LEGAL.md and the privacy section say what the list, the code service and the relay see and keep, **before** any of them go live (today LEGAL.md truthfully says no data goes to the project) | Lead review | ⬜ |
| P2.14 | Exit test (above) | Session | ⬜ |

---

## Phase 3: server rules, trainer and PvP

**Goal:** the host picks a preset (friends sandbox, free-roam PvP, crime) and the session behaves that way for
everyone; a player-friendly trainer works within those rules; everything it does is checked by the server.
**Exit test:** a Session on each preset with its checklist.

| Step | What | Done when | State |
|---|---|---|---|
| P3.1 | Roles (host, admin, moderator, player, guest) and named permission nodes on the server; every trainer and admin request checked there, rate-limited, logged | Unit + Bot (a player without the node is refused) | ⬜ |
| P3.2 | PvP: server rule off / opt-in / on / teams; per-player passive toggle with cooldowns (in after a kill: locked 2 min; out: 30 s unarmed countdown); damage only if both are active; NPC damage through the same check | Unit + Two-game | ⬜ |
| P3.3 | Safe zones and forced-PvP zones; passive shown on tags and blips | Two-game | ⬜ |
| P3.4 | Trainer, self: heal, armor, god mode, wanted set/clear/lock, model changer with search, outfit save/load, noclip, super jump | Two-game: the other game sees each change | 🟡 model/outfit sync exists |
| P3.5 | Trainer, vehicles: spawn by name or list, replace previous, repair, clean, delete, colours/parts | Two-game: one car, same look on both | ⬜ |
| P3.6 | Trainer, weapons: give one/all, ammo, attachments, remove | Two-game | 🟡 test command `weapon` |
| P3.7 | Trainer, teleport: to waypoint, to player, to places, to coordinates, back | Two-game | 🟡 F8 players/places |
| P3.8 | Trainer, world: time, weather (incl. storms), traffic and pedestrian density, freeze time | Two-game: every game follows | 🟡 sync exists, no menu |
| P3.9 | Admin: spectate, go to, bring, freeze, kick, ban, announcements, action log | Bot | ⬜ |
| P3.10 | Context limits: no god/noclip/wanted-clear while PvP-active, in a robbery or shot by a player in the last 30 s; no spawning in interiors or robbery zones | Bot + Two-game | ⬜ |
| P3.11 | Launcher Host presets (Sandbox / Free-roam PvP / Crime) and a per-node editor | Session per preset | ⬜ |

---

## Phase 4: crime that everyone sees

**Goal:** a robbery from walking in to fencing the loot is the same on every screen, and nothing can be taken
twice. **Exit test:** a Session robbing a store, an ATM and a bank, Hand-played marks on both sides agree.
Foundation first (P4.1): one server-owned state machine per robbable thing and one generic per-entity key/value
state, so each new thing is data, not a new packet (the idea behind FiveM's state bags).

| Step | What | Done when | State |
|---|---|---|---|
| P4.1 | Generic per-entity state (key/value, server-owned, replicated, bounded) and a robbery state machine (idle, alarmed, being robbed, looted, cooling down) | Unit + Bot | ⬜ (needs a protocol change: B) |
| P4.2 | Display cases and wall displays: glass, emptied, the jewels shown (A123) | Two-game, screenshots | 🟡 counter-case top and visible jewels open |
| P4.3 | Registers: open, emptied, cash taken once | Two-game | ⬜ |
| P4.4 | Safes: blown (faster, damages loot) or cracked by code; codes found or bought | Two-game | ⬜ |
| P4.5 | Alarms and CCTV: triggered on every screen, feed the wanted system (P5) | Two-game | ⬜ |
| P4.6 | Duffel bags as entities: carried, dropped on death, picked up by anyone, carry limits per vehicle (A122) | Two-game | 🟡 bag on the carrier |
| P4.7 | Staff and witnesses: hands up, cower, fight back, call the police (one decision, made by the area host) | Two-game | 🟡 hands up and cower |
| P4.8 | ATMs: rob at the wall; if the game has a towable ATM, sync rope/winch and the ATM following the driver; else a later FiveM-style version | Two-game | ⬜ |
| P4.9 | Money: one server ledger (bank), cash on the body (dropped on death), bag loot only spendable after a fence | Unit + Two-game | ⬜ |
| P4.10 | Bank heists: instanced, multi-stage, police perimeter, forced-PvP zone if the preset says so | Session | ⬜ |
| P4.11 | Cooldowns per store/ATM/bank, shared by everyone | Bot | ⬜ |

---

## Phase 5: police and consequences

**Goal:** the police know the same things about each player on every screen, as GTA VI's evidence system does.
**Exit test:** Two-game and Session runs of a robbery, an escape, a change of clothes and a barber visit.

| Step | What | Done when | State |
|---|---|---|---|
| P5.1 | Stars and the chase (wanted player hosts its area) | Two-game | ✅ 0.0.64 |
| P5.2 | Evidence per player: face, outfit, vehicle known; cleared by mask, clothes, barber, new car | Two-game | ⬜ |
| P5.3 | Incident zones that stay after an escape, shared | Two-game | ⬜ |
| P5.4 | Witnesses and cameras: one authoritative "seen by" event from the area host | Two-game | ⬜ |
| P5.5 | Per-player or per-crew heat (a server rule); one partner arrested while the other is free | Two-game | ⬜ |
| P5.6 | Arrest, cuffs, busted; police shots and firing animation on copies (P1.2.1) | Two-game | 🟡 shots |
| P5.7 | Vehicle trackers and police helicopters | Two-game | ⬜ |
| P5.8 | Criminal profile shown per player (local unless NPC reactions use it) | Unit | ⬜ |

---

## Phase 6: the rest of the world

| Step | What | Done when | State |
|---|---|---|---|
| P6.1 | Weather by region and storms/hurricanes (today: one global weather from the world host) | Two-game in two regions | 🟡 |
| P6.2 | Vehicle state on the per-entity store: fuel, trunk contents, locks, alarms, trackers | Two-game | ⬜ |
| P6.3 | Wildlife as ambient peds under the area host; dangerous animals' damage and death | Two-game | ⬜ |
| P6.4 | Interiors and instances: who is in which, no bodies streamed into the wrong space | Two-game | ⬜ |
| P6.5 | Shops and customization: purchases checked by the server, hair, body | Two-game | ⬜ |
| P6.6 | Player-made jobs in shared free roam (races, deliveries, hits) instead of story missions | Session | ⬜ |
| P6.7 | Our own phone overlay: photos shared with the session, invites, map pings | Session | ⬜ |
| P6.8 | Voice (optional, push-to-talk, proximity) | Session | ⬜ |

---

## Phase 7: scale and polish

| Step | What | Done when | State |
|---|---|---|---|
| P7.1 | 16 players: frame budget and bandwidth per player measured, caps set | Bot (15 bots + 2 games) | 🟡 15-bot runs done |
| P7.2 | Two-hour Soak with 4 humans | Session | ⬜ |
| P7.3 | (moved to P2.8: the updater is part of Launcher 3.0) | — | — |
| P7.4 | Test system: scenario files with a comparator that turns both games' reports into pass/fail | Unit | ⬜ (README roadmap) |
| P7.5 | Player docs: quick start, troubleshooting, FAQ | — | 🟡 START-HERE, TESTS |

---

## How this changes the way we work

- **Tasks name their step.** `bin/team new "A131 (P1.1.5) F4 recorder in every game" ...`. The board stays the list
  of work; this file is the map. A step changes state here when its task is done and the result is written down.
- **The lead updates this file** after each build that moves a step; helpers propose changes with
  `DECISION NEEDED (lead)` as before.
- **Sessions are part of the plan, not a single milestone.** The old rule "ask for two PCs once, when M3 passes"
  is replaced by: every phase ends in a Session, and a Session is also held whenever a build changes something a
  human must judge by eye. Between sessions everything runs hands-off (runner, two games, bots).
- **Build numbers:** builds stay `0.0.<n>` until the Phase 1 exit test passes; then `0.1.<n>` for Phase 2,
  `0.2.<n>` for Phase 3, and so on (the minor number is the phase that is being worked towards, minus one).

## Tasks filed for the top steps (2026-12-09)
A126 (P1.1.2, P1.1.3) · A107 (P1.1.4) · A131 (P1.1.5) · A138 (P1.1.7) · A132 (P1.2.1) · A133 (P1.2.4) ·
A134 (P1.2.5) · A125, A130 (P1.3.1) · A136 (P1.3.4) · A117 (P1.4.1) · A135 (P1.4.2) · A-2's chat task (P1.5.1,
stale: any helper may take it over) · B126 (P2.1–P2.3) · B127 (P2.4, P3.1) · B129 (P3.2) · A137 (P3.4–P3.8) ·
B128 (P4.1) · A122 (P4.6).

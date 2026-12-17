# ReVIved blueprint

## 1. Goal and non-goals
**Goal:** two to eight friends in the same free-roam world. Each player sees the others walk, drive
and fly where they really are, with name tags and map blips. Later come shared weather and time,
weapons and damage, and simple game modes (ideas.md).

**Non-goals (v1):**
- The story and its missions. Each player keeps their own save.
- Syncing ambient traffic and pedestrians. Each client simulates its own (see 5.4).
- The title's own online mode.
- Any Rockstar or Xbox service. ReVIved never makes the title reach them, never fakes accounts and
  never touches anti-cheat. Everything goes over our own sockets to our own server.

## 2. Shape
```
 PC 1: larp.exe + game_scarlett_master.exe            PC 2: same
 ┌───────────────────────────────────────────┐        ┌──────────────┐
 │ Larp\mods\revived.dll                     │        │ revived.dll  │
 │  ├ game thread hook (once a frame)        │        │              │
 │  │   read local player ─┐  apply remotes  │        │              │
 │  │                      ▼        ▲        │        │              │
 │  │           lock-free mailboxes │        │        │              │
 │  ├ net thread (UDP, 20 Hz) ──────┘        │        │              │
 │  └ overlay (D3D12 present hook):          │        │              │
 │      name tags, list, chat, connect box   │        │              │
 └──────────────────┬────────────────────────┘        └──────┬───────┘
                    │ UDP 7790 (protocol.md)                 │
                    └─────────► revived-server ◄─────────────┘
                     (one player's PC, a VPS, or anywhere; Windows or Linux)
```
There are three programs, all in Rust:
- **`revived.dll`**: the client. A `cdylib` dropped into larp's `Larp\mods\` folder, which larp loads
  at startup. Removing the file, or setting `LARP_NO_MODS=1`, turns ReVIved off.
- **`revived-server`**: a small relay plus session owner. No game files are needed.
- **`revived-bot`**: a headless fake player. It joins a server and replays a recorded path, so one PC
  can test everything up to M3.

## 3. Why larp, and what to check first (M0)
Per its README and docs, larp has a native `mods\` loader for `.dll` and `.asi` files
(`LARP_NO_MODS=1` skips it), F9/F10 overlays, and a trainer hook (`LARP_TRAINER`). It targets the
same exe build as us (1.0.2.1: its `LARP_FIRST_PERSON` is "build 1.0.2.1 only"). So every address
we found for xVIce (game-facts.md) should hold under larp.

Not documented, so Agent A checks these on the PC first (A65):
1. **When mods load.** Before the title's entry point? After the title image is mapped? This decides
   whether `DllMain` can install hooks right away or must wait on a thread for the image.
2. **How to find the title image.** `GetModuleHandleW(L"game_scarlett_master.exe")`, or a scan of the
   mapped modules (VIctory maps the title with `LoadLibraryExW`).
3. **Whether larp keeps the title offline.** xVIce's `net.rs` limits the title to loopback. If larp
   doesn't, the title might try the real services. ReVIved then blocks the title's Winsock and
   WinHTTP exits itself, the way `net.rs` does. Our own sockets are made by our own code and are not
   affected.
4. **Whether the addresses match.** Check the prologue bytes of each hook target in game-facts.md
   before using it. All our hooks already compare bytes before patching.
5. **Overlay.** Whether larp's F9/F10 overlays leave room for ours, or whether we hook `Present`
   ourselves (5.3).

## 4. The client DLL
### 4.1 Threads (no async runtime, as in xVIce)
- **Game thread hook.** One title function that runs once per game frame on the title's update
  thread. All game memory reads and writes happen there, never from another thread. This avoids
  tearing reads and racing the title's own writes; teleport.rs learned the hard way that the title
  writes positions back.
  First candidate: `look_pull` (0x140e4e3d0, called every frame by both cameras; xVIce hooks it
  already). Better: the world update itself, which Agent A finds in A66.
- **Net thread.** Owns the socket and sends at 20 Hz, whatever the frame rate. Talks to the game
  thread through two single-producer single-consumer mailboxes: `LocalState` going out, and
  `RemoteWorld` (the newest snapshot set) coming in.
- **Overlay.** Runs on the present thread and reads a copy of what the game thread last computed
  (screen positions of tags).

### 4.2 Hooks
Port xVIce's `victory-loader::callhook` (GPL-3.0, same license). It provides entry hooks and
call-site redirects with full register save and an after-return stub. It checks the bytes before
writing and patches only while no title code runs, or with a thread suspend in the DLL case. One
table lists every hook with its RVA and expected prologue. If any check fails, ReVIved logs it and
stays off. It never patches blind.

### 4.3 Budget
At most **0.3 ms a frame** on the game thread. The game runs about 15 to 20 fps on a 4070, so
frame time matters more than bandwidth. Agent B measures it from M1 onwards (B92).

## 5. How remote players appear (in tiers; each tier works without the next)
### 5.1 Tier 1, ghosts (M1)
A name tag, a distance and an arrow are drawn on screen where each remote player is, plus a dot on
the pause map. This needs only the local camera's view-projection matrix and the remote position.
- Camera: find the active camera's matrix in memory (camera objects `camOrbitAimRigNode` /
  `camFirstPersonOrFreeCam`, whose update functions we know), or the view-projection constant buffer
  the title uploads each frame. A66.
- Pause map: the map's screen↔world function (`MAP_SCREEN_NORM_TO_WORLD`, 0x1422da8c0) gives the
  mapping. Its inverse places blips.

Ghosts are enough to drive around together, and they are robust: nothing is put into the title's
world.

### 5.2 Tier 2, puppets on foot (M2)
A real ped in each client's world stands in for each remote player. There are three ways to get
one, tried in this order:
1. **Borrow an ambient ped** (no spawn function needed). Pick a pedestrian from the ped pool
   (0x0abb6918) near the remote's position. Pin it so it isn't recycled, clear its AI so it doesn't
   flee or fight, and drive it. Downside: it looks like a random pedestrian until we find how to set
   the model.
2. **Call the title's ped-creation function.** Find it by hooking the ped pool's allocation and
   catching who calls it while the world spawns pedestrians. The caller chain leads to
   "create ped(model, transform)". This gives the right model (Lucia or Jason).
3. **Script natives.** The title's scripts (`script.rpf`) call engine functions through a native
   table. Finding the table and its dispatcher would give hundreds of ready functions (create ped,
   set coords, tasks, blips, weather), but their names are unknown in VI. This is a research track,
   not a dependency.

**Moving the puppet.** Writing the position alone doesn't stick: the title puts it back within a
frame (teleport.rs). So:
- First, snap: call the title's own set-transform function (to find), or write every copy of the
  transform each frame, as teleport does.
- Then, natural motion: set the puppet's desired heading and move speed (walk, run, sprint) through
  the motion or task system, so the title animates it. Snap only when it drifts more than 2 m.
- Remote animations beyond walk, run, idle, jump and in-vehicle come later (ideas.md).

### 5.3 Overlay rendering
larp renders through host D3D12 with a real DXGI swapchain, so a standard `IDXGISwapChain::Present`
hook works. Draw with a small immediate-mode UI (an imgui-rs D3D12 backend, or our own quad
renderer with the font atlas xVIce already ships in `victory-gpu/host/font.rs`). The overlay shows:
- name tags;
- player list (Tab);
- chat (T);
- a connect box (F8: server address, name, password);
- ping.

The overlay must not take the mouse unless a box is open.

### 5.4 Tier 3, vehicles (M3)
When a remote player is in a vehicle, the sender adds the model hash (`CVehicleModelInfo`), the
transform, velocity, angular velocity, steering, throttle, brake and the seat. The receiver spawns
or borrows a vehicle of that model, puts the puppet in the seat (seat manager known:
`CSeatComponent` slot → `CSeatManager`), and drives the transform toward the received one with
interpolation. Physics stays local: we set velocities as well as positions, so collisions look
right. Aircraft and boats are the same message with a different type
(`eVehicleType` at veh+0x1dc).

## 6. Sync model
- **Owner-authoritative.** Each client owns its own player and the vehicle it drives, and sends their
  state. The server relays it, timestamps it, and owns the session: the player list, clock, weather
  and chat. These are friends' sessions, so there are no anti-cheat checks.
- **Rates.** 20 Hz snapshots, unreliable, newest-wins. Events (chat, enter or exit vehicle, shot,
  damage) are sent reliably with acks.
- **Smoothing.** Receivers render remote players 100 ms in the past (interpolation buffer of 2 to 3
  snapshots). They extrapolate up to 250 ms on loss, then freeze. Clocks are synced NTP-style with a
  ping every 1 s.
- **World coordinates.** World metres as f64 on the wire, converted from the title's packed form
  (`x + 32·sx`, `y + 32·sy`, z). This removes sector boundaries from the protocol.
- **Shared world state (M5).** Time of day and weather come from the server. Each client writes them
  on its game thread. Ambient traffic stays local.
- **Pause and menus.** A client in a menu or the pause map keeps sending its last state with a
  `paused` flag. Others show the tag dimmed.

## 7. Network, connection and safety
- UDP, default port 7790. The server can run on a player's PC (with a forwarded port) or a cheap VPS.
  For groups behind NAT, Tailscale or ZeroTier is the simplest option. No matchmaking service.
- Joining:
  1. The client sends `Hello` with its name, the session password hash, the ReVIved version and
     **the SHA-256 of the title exe**.
  2. The server refuses a different build or version, so nobody joins with mismatched addresses.
- The title stays offline (section 3, item 3). ReVIved's sockets are its own and connect only to the
  server address the player typed.
- Releases are only for the friends in the session, and never with game files. The project stays
  private (README "Needs a human").

## 8. Milestones
**Replaced on 2026-12-09 by [ROADMAP.md](ROADMAP.md)** (phases, milestones and steps). M0–M3 were met; the
table below is kept as history.

| | Name | Done when | Who |
|---|---|---|---|
| M0 | Foundations | DLL loads under larp and logs the local player's position. Server and bot run. Protocol tests pass in CI. | A + B |
| M1 | Ghosts | On the tester's PC, a runner job shows the bot's name tag and map dot following its recorded path (screenshots). | A (overlay, camera), B (net, client core) |
| M2 | Puppets on foot | The bot appears as a ped that walks and runs its path without popping (screenshots plus position log). | A |
| M3 | Vehicles | The bot drives a car along a road path, and the puppet sits in it. | A + B |
| M4 | Two real players | Two PCs and two humans drive around together for 15 minutes. | Humans (ask once) |
| M5 | Shared world | Time and weather sync, chat, the right character models, weapons and damage between players. | A + B |

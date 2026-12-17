# ReVIved 0.0.75: multi-player test (2 to 16 players)

**Everyone needs this exact build**, client and server from this ZIP: the server refuses older clients with a
"please update" message, and an older server can't read what this client sends.

**New since 0.0.37:**
- Guns: the gun the other player holds, their aim (direction and up/down), and their shots land where they aimed.
- Jumping, climbing and standing on things (a car roof) show on the other screen.
- Time of day is the same for everyone, and so is the **weather** (it follows the world host, or the first
  player when world sync is off).
- Parked cars: the same cars stand in the same places for everyone.
- **World sync (new, the host chooses it in Host-Server):** one player's game supplies the traffic and
  pedestrians for everybody, so you all see the same cars and people. That player is the **world host**: the
  first player to join the server. Pedestrians walk at the original's pace, stand and lean where the
  original does, and one that is **killed or knocked down on any screen** dies or goes down on every screen.
- **New in 0.0.64, pedestrians' clothes:** a copy is now dressed from the same outfit the game gave the
  original, in one step (measured with two games: 36 of 36 pedestrians identical on both screens; in 0.0.63
  about half of the items arrived, and some copies had accessories with no body or no clothes at all). A copy
  is not drawn before it is dressed.
- **New in 0.0.75, a crash fixed:** in the 0.0.73 test both joiners' games closed a few seconds after their
  game took over supplying the traffic and pedestrians. Found in their logs and fixed. Use 0.0.75 on every PC.
  **If your game closes with "GPU device removed"** (larp says so in `Larp\logs\play.log`), that is larp and
  your graphics driver, not ReVIved: larp's own advice in that log is to run, once, from an Administrator
  PowerShell in `Larp\bin`: `.\larp.exe nv-profile --mb 2048` (NVIDIA cards).
- **Since 0.0.74:**
  - **Join-Larp remembers** your Larp folder, save choice, host address and player name: press Enter to take
    each again. The password is never saved. (`ReVIved-Launcher.exe` already remembers its settings.)
  - **After a crash:** start again as usual, then double-click **`Send-Logs.cmd`**. It puts your logs into
    one ZIP on your Desktop; send that ZIP to the host. Join-Larp now keeps the logs of your last ten
    sessions (before, the next start replaced them and the crash was gone).
- **Since 0.0.73 (use it instead of 0.0.69 to 0.0.72):**
  - **The stash bag** shows on the other players: bag on the back, strap across the chest, the body dressed
    as before (0.0.71 drew a floating bag with no body; 0.0.72 drew no bag).
  - **People you hold up:** a guard who goes on his knees, or a clerk who gives in, while a gun is on him
    does so on the other screens too. A copy that cannot take that pose cowers instead.
  - **Glass:** the panes of the wall displays break on the other screens when a player smashes them.
  - **Loot:** a stand that fell over when it was emptied is now found on the other games too (before, about
    one in five emptied stands could be emptied again by another player).
  - **Still wrong:** a joiner can see **two clerks** in one spot for up to half a minute (his own
    game's clerk next to the host's); staff who walk up and tell a player off for being behind the counter do
    not do it on the other screens; the glass top of a counter case stays whole on the other screens (what
    was in it is gone there) and jewels taken from a wall display still lie there (they cannot be taken
    twice); other players' guns do not show their own muzzle flash and slide.
- **0.0.70 and 0.0.69:** 0.0.70 stopped the game after a few minutes of walking or
  driving (it used up one of the game's internal pools). 0.0.71 and later have the same features without that.
- **Since 0.0.72, guns put away, and people who stay down:** a gun a player puts away is put away on the
  other screens too (before, the body kept holding it). A pedestrian or guard the host shot down or killed
  stays down, or dies, on the other screens (before, it could get up and walk off there). A case smashed and
  emptied before you walked in is smashed and empty when you get there.
- **Since 0.0.69, players' clothes and smash-and-grab:** a mask, hat, glasses or body armor a player puts
  on or takes off shows on the other players within about a second (before, only after that player's body
  was rebuilt, up to two minutes later, bare in between). A display case one player smashes is smashed for
  everyone, and one a player has emptied is empty for everyone (measured with two games: 8 of 8 cases, 0.6 to
  1.8 s). Everyone needs 0.0.69 or newer (the server refuses older versions); use 0.0.75 on every PC.
- **Since 0.0.68, shooting pedestrians as a joiner:** a pedestrian you hit on your screen is hit on the
  host's screen too, even when it stands a little to the side there. Your game reports the damage your shot
  did to its copy; the host's game fires that damage into the original from one metre away.
- **New in 0.0.65, the top bar** shows whose game supplies the traffic and pedestrians where you are: a green
  disc and "Your area", or a blue ring and "<name>'s area".
- **New in 0.0.65, when an area changes hands** (a player gets a wanted level, or the area's player leaves):
  the pedestrians of the player who stops supplying the area are kept or replaced on the spot by an identical
  copy (measured: 54 of 60; in 0.0.64 only 6 were kept and the rest disappeared and came back).
- **New in 0.0.64, police:** the player with a wanted level supplies the area's world while it lasts, so the
  police go after that player whoever it is; the officers' shots now reach the other players (0.0.63 never
  noticed an officer firing); a player who only watches no longer gets a wanted level from it.
- Fixed: the game froze after about 100 cars had been created by the mod (30 to 60 seconds at a busy road with
  world sync, sooner or later in any long session). Found in the game's own code and fixed in 0.0.51
  (confirmed: two games, 5 minutes at the busiest road, about 300 cars created, three runs).
- Changed for this build, not yet seen by a human: a parked car of another player is left alone (it used to be
  pushed every frame), and getting into a seat another player sits in sends you to a free seat.

**Known limits (please don't report these as new):** the other player's body does not play the firing animation
(you see the bullet and the tracer); riding as a passenger in another player's car is not finished; pedestrian
copies walk where the host's walk but can lag a step behind (0.5 to 1 m on average at a busy road); what a
pedestrian holds (a phone, a cup) is not copied yet, so a copy may hold nothing or something else; far-away
pedestrians are simplified by the game, and a kill on one of those waits until a player is near it; motorbikes, boats and planes are untested.

**larp version:** validated on **larp v1.1.6** (Windows NVIDIA Stable, c048b3a).

Two or more players, each on their own PC, all on one private VPN (Radmin VPN **or** Hamachi). One player **hosts**
(runs the server and plays), the others **join**. Each player needs their own working larp install with the Xbox
1.0.2.1 game, already able to reach story-mode free roam with `series-s.cmd`. Nothing from the game is in this ZIP.

What's in the ZIP:

| Path | What |
|---|---|
| `mods\revived-0.0.75-lan.dll` | the ReVIved client (goes into `Larp\mods`; Join-Larp does it) |
| `server\revived-server.exe` | the session server (host only) |
| `presets\locations.tsv` | 1,112 named map locations for the in-game menu's Presets tab |
| `Host-Server.cmd` | host: starts the server on your VPN address |
| `Join-Larp.cmd` | every player (the host too): installs the client and starts larp connected to the host |
| `Send-Logs.cmd` | every player: puts your ReVIved logs into one ZIP on the Desktop, to send after a crash or a test |
| `ReVIved-Launcher.exe` | the same as Host-Server and Join-Larp in one window; remembers your settings |
| `TESTS.md` | what to test, in order, and how to report |
| `SHA256SUMS.txt` | checksums |

## 1. The VPN (every player, once)

Pick **one** of the two; everyone uses the same one.

**Radmin VPN (recommended, simpler):**
1. Install Radmin VPN from radmin-vpn.com and open it.
2. Host: **Network → Create network**. Pick a network name and password. Send both to the other players privately.
3. Joiners: **Network → Join network**, enter the name and password.
4. Everyone: you should see each other in the list with a green dot. Your own address is shown at the top (26.x.x.x).
   Right-click the other player → **Ping** should answer.

**Hamachi:**
1. Install LogMeIn Hamachi and power it on.
2. Host: **Network → Create a new network** (ID + password), send them privately.
3. Joiner: **Network → Join an existing network**.
4. Everyone: you appear in the network list with a green dot. Your address is the 25.x.x.x shown next to the power button.

If the ping fails: on every PC, make sure Windows set the Radmin/Hamachi network to **Private**
(Settings → Network → the VPN adapter → Private).

## 2. Unzip

Extract the whole ZIP to a normal folder, e.g. `C:\ReVIved-0.0.75`. Don't run it from inside the ZIP.

## 3. Host: start the server

1. Double-click **`Host-Server.cmd`**.
2. It shows the VPN address it found. Press **Enter** to use it (or type your 26.x / 25.x address).
3. Optionally type a session password, then Enter.
4. **Share traffic and pedestrians between players?** Press Enter for yes (world sync on). Type `n` for the
   older behaviour: everyone keeps their own traffic and pedestrians and only sees the other players.
5. If Windows Firewall asks about `revived-server.exe`, tick **Private networks** and allow.
6. Leave this window open. It prints `listening on udp <your VPN address>:7777`, then one `join` line per player.
7. Send the joiners: **your VPN address** (and the session password if you set one).
8. **The host joins first** (section 4), so the host's game is the world host. If the world host leaves, the
   next player takes over and the traffic and pedestrians are replaced by theirs.

## 4. Every player (the host too): join

Close larp first if it's running. Then:
1. Double-click **`Join-Larp.cmd`**.
2. Enter your **Larp folder** (the one with `series-s.cmd` and `bin\larp.exe`).
   Any older ReVIved DLL in `Larp\mods` is moved to `Larp\mods-off` automatically.
3. **Save:** it asks which free-roam save to start from. **Don't use a save in the story prologue**: the prologue
   locks you into scripted scenes and multiplayer can't work there. Give it a folder (or `.zip`) that contains a
   `0009000000000001` folder from a later save (e.g. the host's Chapter 3 save, sent to you privately), or press
   Enter / type `-` to keep your current save. Your current save is copied to `Larp\save-backups\<date-time>` first.
4. Enter the **host's VPN address** (the host enters their own), a **player name** (unique), and the password (or Enter).
5. larp starts (Series S). Continue the save so you're in free roam.
6. When everyone is in free roam, the server window shows one join per player and the game shows
   `<name> connected | N/16 players`.

## 5. Meeting up and the menu

You probably spawn far apart. In free roam:
- **F8** opens/closes the ReVIved menu, **F7** next page, **F9/F10** up/down (hold **Shift** for 10 at a time),
  **F11** does the selected thing, **F6** the page's second action (each page says what it is). Pages (0.0.79):
- **Players**: pick a player; **F11** teleports you to them, **F6** puts you in a free seat of their car.
  Far teleports wait until the ground there is loaded (up to 10 s, "Loading the destination..."), then land you.
- **Self**: god mode, never wanted, heal, teleport to your map waypoint, repair your vehicle (**F11** on a row).
- **Vehicles**: the game's own vehicles with their names, by category (Cars, Emergency, Motorcycles, Bicycles,
  Quads, Boats, Helicopters, Planes, Other); **F6** next category, **F11** spawns it in front of you and puts you in
  the driver's seat. The next spawn replaces the last one unless you are sitting in it.
- **Model**: play as another character: your own, the other players' characters, people around you, or any ped
  model. On foot only. "My own character" brings you back.
- **Teleport**: the map waypoint (in a car you go with the car) and 1,112 named places.
- **PvP**: your PvP state and everyone's (passive, PvP on, leaving passive); **F11** switches passive mode on or
  off (the server answers in the same page), on a teams server **F6** changes your team.
  Other players' bodies can be shot when you both have PvP on (0.0.79: the game's block on shooting Jason/Lucia is
  lifted for them).
- **Diagnostics**: **F9** writes a snapshot to the log (do this whenever something looks wrong), **F10** turns
  name tags on/off, **F6** saves your position, **F11** returns to it.
- F9 may also open larp's own performance overlay; that's harmless.

## 6. Test and report

Follow **`TESTS.md`** in order. When something happens, press F9 in the Diagnostics tab and note the time.

Logs to send after a session (every player):
- `Larp\mods\revived-lan-client.log` (the client log)
- `Larp\mods\revived-lan-status.json`
- host only: the newest `server\server-*.log` in this folder

## 7. Stop and undo

Close larp. Host: Ctrl+C in the server window. To return to your normal setup, move
`Larp\mods\revived-0.0.75-lan.dll` out of `mods` (or into `mods-off`), and copy your old save back from
`Larp\save-backups\<date-time>\0009000000000001` into `Larp\data\7952987A\saves\` if you swapped saves.

## Troubleshooting

- **Host never sees the join:** wrong address (must be the host's VPN address, not their home IP), the VPN network
  isn't Private, or the firewall blocked `revived-server.exe`. The joiner's client log says `refused` or nothing.
- **"refused: WrongVersion"**: you're on different builds; everyone must use this exact ZIP (compare `SHA256SUMS.txt`).
- **"refused: NameTaken"**: someone else in the session already uses that name; pick another. (Restarting after a crash under
  your own name works at once with a 0.0.48 or newer server. With an older server, wait ~10 s or update the server.)
- **"refused: Password"**: password mismatch.
- **Joined but no body:** the other player must be in free roam too; bodies only appear once both are in the world.
  Press F9 in Diagnostics on each PC and send the logs.
- **The game stops responding (frozen picture, then closes after ~30 s):** note the time and send the client log;
  its last lines say where the game was stuck. This was the 100-car freeze before 0.0.51 and should be gone.
- **Traffic or pedestrians look wrong for one player only:** that player presses F9 in Diagnostics; send the
  world host's log too. To play without world sync, the host restarts Host-Server and answers `n`.
- **PowerShell won't run the .cmd:** right-click the `.cmd` → Properties → tick **Unblock** → OK, then try again.

# ReVIved ideas (after M3; unordered)

## Play
- Shared waypoint: one player's map marker shows for everyone.
- Races: the server places checkpoints, there is a countdown, results show in chat.
- Simple modes: tag, hide and seek, convoy, stunt points, a taxi job between players.
- Spectate a player (camera follows their puppet).
- Teleport to a friend (reuses xVIce teleport.rs; needs the house save rule: no scripted scenes).
- Passengers: ride in a friend's car, so the seat is synced and the driver owns the vehicle.
- Friendly fire on/off per server.

## World
- Time, weather and wanted level synced or turned off server-wide.
- Persistent server world: parked cars stay where players left them.
- Synced ambient traffic and pedestrians near players (FiveM OneSync style). Big; needs a human OK.
- Research only: the title's own sync code driven by our server instead of Rockstar's. Huge, and a
  different kind of project; needs a human OK before anyone starts.

## Players
- The right character model and outfit (Lucia/Jason, clothes) on puppets.
- More synced animations: emotes, phone, enter/exit, weapons aimed where the player aims.
- Voice chat (Opus over the same UDP; push-to-talk; proximity volume).
- Server-side scripting (Lua or Rhai) for modes, so new modes don't need a client release.

## Tools
- Server browser for friends: a list of saved servers with ping.
- Replay: record a session from the server (states only) and play it back with bots.
- Desync visualizer: overlay of the ghost (received) next to the puppet (shown).

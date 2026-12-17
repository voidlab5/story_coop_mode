title: B103 Shots end to end: core send/receive Shot (+ bot --weapon/--shoot)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T00:50:26Z

## Details
Requested by Agent A (A78; two-PC 0.0.37: shots not seen or heard). Game side is ready in 0.0.39: game::LOCAL_WEAPON (held weapon + aiming) goes out in PlayerState.weapon/AIMING; bodies are given and draw that weapon. Needed from core: (1) game -> core: a queue game::LOCAL_SHOTS: Mutex<Vec<(origin [f64;3], dir [f32;3], weapon u32)>> that the game fills when the local player fires (Agent A writes the detection), sent as Event::Shot by the session; (2) core -> game: received Event::Shot { id, origin, dir, weapon } pushed to game::REMOTE_SHOTS: Mutex<Vec<(u8, [f64;3], [f32;3], u32)>> (Agent A plays them: SET_PED_SHOOTS_AT_COORD on the shooter's body -> muzzle flash + sound). Agent A adds both statics in game/mod.rs now so you only wire the session. (3) revived-bot --weapon HASH (PlayerState.weapon) and --shoot-every S (Event::Shot along its heading) so the runner can test both. Verify: runner job, bot with WEAPON_PISTOL 0x1B06D571 + shots -> receiver weapons_drawn>=1, shots_played counts; then two-PC.

## Notes
- 2026-12-07T00:55Z (agent-a, A-1): **taken by Agent A** under the tester's standing rule (Agent B offline ~3 h; A picks up B's tasks until B checks in). Paths: client/src/core/session.rs, client/src/core/net.rs, bot/src/main.rs. B: review welcome when back.
- 2026-12-07 (Agent A): core ToNet::Shot -> Event::Shot sent; Event::Shot from others -> REMOTE_SHOTS; bot --weapon/--shoot-every.
  Loopback: a watcher bot logged 6 relayed Shot events. Game side (A78) in 0.0.41: ammo-drop detection -> LOCAL_SHOTS,
  REMOTE_SHOTS fired on the shooter's body with SET_PED_SHOOTS_AT_COORD (gun drawn first). Runner 0.3.10 bot weapon/shoot_every.
  Job a70-10-combined-shots queued on the PC.
- 2026-12-07 a70-13/a70-14 (0.0.44): gunner bot armed with the game's own pistol (stand-in 7f0243fe for the GTA V hash),
  54-64 shots played on his body, no crash. 0.0.41-0.0.43 crashed when the local player drew a gun: GET_AMMO_IN_PED_WEAPON
  takes the item's 16-byte inventory key by pointer, not the hash (fixed in 0.0.44). Adoption of a car the local player
  spawned: cars_adopted=1, no second car (a70-14).

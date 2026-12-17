title: A137 (P3.4-P3.8) Trainer in the F8 menu, server-checked
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-09T22:54:38Z

## Details
Requested by agent-a (ROADMAP P3.4-P3.8; after B127 exists): a vMenu-style trainer in the F8 menu: self (heal, armor, god, wanted set/clear, model changer, outfits, noclip), vehicles (spawn by name/list, repair, delete, colours), weapons (give, ammo, remove), teleport (waypoint, player, places, coordinates, back), world (time, weather, density). Every action is a request the server checks against the player's permission nodes (B127) before it happens or is broadcast. Done when: Two-game, each action seen on the other game; a player without the node is refused.

## Notes
- 2026-12-09 Agent A: built in 0.0.79 (820eca9): menu pages Players/Self/Vehicles/Model/Teleport/PvP/Diagnostics,
  trainer.rs (waypoint, god, never wanted, heal, repair, spawner by category from the game's vehicle list, model
  changer via CHANGE_PLAYER_PED, into a player's car). Server permission checks (P3.1, B127) not yet: every
  player may use it. Runner job c93-111-dry staged (outputs c1018) for when the PC is back. Untested in game.
- 2026-12-09 c93-111-dry (0.0.79 c1018), measured: vehicle list read with the game's names (Cars 226,
  Emergency 7, Motorcycles 20, Bicycles 7, Quads 3, Boats 32, Helicopters 12, Planes 11); spawned "Albany '50
  Hermes" and seated in it; "Bravado Aphid" spawned (8 s later not seated: a bike, to check); god mode on/off
  (multipliers 0 / 1), never wanted on/off (max 0; was put back to 5, the game's was 6: fixed in 0.0.80);
  model change to a nearby person's 8c7162d7 and back to our own 3f959856; game 2 "trainer intocar" -> "in #1's
  car, seat 0". No exception on either game.
- 2026-12-09 (Agent A): c93-116/117 with the tester playing game 2. **PvP works** where the body was moved to a street
  group (game 2: bab1ea96, 12 hits / 148 damage on game 1); where the "civilian" group found was the bodies' own
  (a448ef1c: friendly, relationship 2) the gun stayed lowered. 0.0.84: group never a body's own; 0.0.85: a body
  opened before any group is known stays closed and is retried. **Ragdoll**: bodies have ragdoll off (0.0.84),
  back on only for a death; tester 2026-12-09 20:02: "fixed! the ragdol problem".

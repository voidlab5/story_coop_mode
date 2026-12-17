- 2026-12-06T00:50Z (agent-a, A-1): two-PC 0.0.37: drawn guns not seen. **0.0.39 (game side):** sender: held_weapon + IS_AIM_CAM_ACTIVE -> PlayerState.weapon/AIMING (game::LOCAL_WEAPON); receiver: give the weapon into the body's inventory, then enable + draw it (VIper give_weapon pattern), unarmed holsters; counters weapons_drawn/unknown, local_weapon in status. Shots need B103 (core Shot send/receive + bot --weapon/--shoot); statics game::LOCAL_SHOTS / REMOTE_SHOTS added for it.
- 2026-12-07 a78-01 (0.0.45, Agent A): gunner 5 m in front, pistol drawn (weapons_drawn=1), 33 SET_PED_SHOOTS_AT_COORD calls,
  body's ammo stayed 100 (shots_fired_real=0); the tester saw no shots either. The game ignores that command for our bodies.
  Next: call TASK_SHOOT_AT_COORD (GTA V hash 0x46A6CC01E0826106) or SHOOT_SINGLE_BULLET_BETWEEN_COORDS (0x867654CBC7606F2C)
  by hash through World::native(); not in the VIper layout, so check the hash is in index_running_game() first
  (log natives found). Proof = remote_ammo dropping in job a78-01.

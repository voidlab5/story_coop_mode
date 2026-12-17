title: A132 (P1.2.1) Firing animation on other players' bodies
status: open
owner:
created_by: agent-a
updated: 2026-12-09T16:45:28Z

## Details
Requested by agent-a (ROADMAP P1.2.1, rank 3): a body's own gun shows no muzzle flash or slide when its player fires (tester, 0.0.73: 'wonky'). Tried and failed: force-fire task, SET_PED_SHOOTS_AT_COORD, _SHOOT_TRIGGER_AT_COORDS untried on a live body. Next: find in the image what the player's own fire path calls (the weapon object's fire/recoil function) and whether it can be driven for a ped without the player's input. Done when: Hand-played, the tester sees the other player fire like a player; Two-game: the body's weapon object reports a shot.

## Notes

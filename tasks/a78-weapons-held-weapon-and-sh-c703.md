title: A78 Weapons: held weapon and shots visible/audible
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T14:01:25Z

## Details
From the two-PC test: drawing a gun isn't seen; shots aren't seen or heard. Send PlayerState.weapon (exists) + AIMING/FIRING flags; on the body give+draw that weapon. Shots: Event::Shot{origin,dir,weapon} (exists) -> body fires toward dir (task or shoot-at-coord) so muzzle flash and sound play locally. Needs the native names from A76 (shoot/aim tasks).

## Notes
- 2026-12-07T14:10Z (agent-a): SDK signatures read (ScripthookVI folder now approved). Remote shots now also fire a
  real zero-damage bullet: SHOOT_SINGLE_BULLET_BETWEEN_COORDS_IGNORE_ENTITY 0xF485D0741C588BD1 (Vec3 from, Vec3 to,
  i32 damage, bool, i32 weapon, ped owner, bool audible, f32 speed, bool invisible, ignore1, ignore2), from 0.7 m in
  front of the body along the shot. `REVIVED_SHOT_BULLET=0` turns it off.
- a78-02-bullets (DLL revived-0.0.48-a78a80.dll sha256 a1b29d9a…76d1): 21 bullets fired, no crash, no damage to
  anyone (hits_ignored 0, our life stayed 100). Tracers not visible from the camera angle; proof job a78-03 aims them
  at us with damage 15 (REVIVED_TEST_BULLET_AT_ME).
- a78-03 (from the gunner's spot), a78-04 (straight down at us, revived-main) and a78-05 (same, frame mode): bullets
  called (13-21 each) but **no damage**: the game drops them. **a78-06 (variant 1: no owner and no ignore entity):
  works**, life 100% -> 38% -> 19% -> dead from damage-40 bullets. So the game rejects one of our bodies as the
  bullet's owner (likely why SET_PED_SHOOTS_AT_COORD did nothing too). Default is now no owner (DLL
  revived-0.0.48-a78shots.dll sha256 e62c47a1…6356); the bullet starts 0.7 m in front of the body, so it can't hit it.
  a78-09 checks damage 0 really does nothing.
- a78-07 (variant 3) and a78-08 (variant 7) also hurt us (life -> dead): only the owner handle matters.
  **a78-09-zero-damage (default build): passed**, 10 bullets at us with damage 0, life stayed 100%.
  So in play: other players' shots now fire real zero-damage bullets (tracers, sound, impacts) from their bodies;
  damage goes through A79 hits. Left: a two-PC look/listen check; SET_PED_SHOOTS_AT_COORD is kept for the aim pose.
- 2026-12-07T15:55Z (agent-a): tester (watching the runner) said the gunner's gun/aim isn't synced (she just walks
  around) and the bullets don't look like they come from her. Changes: the body turns to the shot direction and
  keeps facing it 1.5 s after each shot, and while PlayerState AIMING is set; bullets start at her gun hand
  (0.5 m ahead, 0.2 m right, chest height). No aim *pose* yet: neither the SDK nor VIper names an aim task.
  B112 asks the bot to set AIMING and aim at a target. Job a78-10 (DLL aimface sha256 28e584c8…b08b).

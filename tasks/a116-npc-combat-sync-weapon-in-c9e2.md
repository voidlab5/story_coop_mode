title: A116 NPC combat sync: weapon in hand, aim, shots, cover (needs A114 doors for cover behind car doors)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T05:02:44Z

## Details
Requested by the tester 2026-12-07: NPC shots on the host are not passed to the other players (nor the reverse), NPC cover is not carried. Today an ambient ped carries position, heading, pace, scenario, flags (phone/item/talking/down) and death. Needs: per-ped weapon hash and aim on the wire, an AmbientShot event (key, origin, dir, weapon) played like a player's shot from the copy, a cover flag (find the title's in-cover query for 1.0.2.1) and door state from A114. Not started.

## Notes

## Notes
- 2026-12-08 (Agent A), more from the tester the same evening:
  - NPCs on the host do not react to a client's gunshots, and do not get nervous when a client holds a gun,
    the way they do for the host's own player. So the host's NPCs stay calm and every copy with them.
  - Cause to check first: on the host another player is a ped we made (a body), and its shots are played as a
    zero-damage bullet between two points. The title's AI reacts to its player (weapon in view, aimed at,
    gunshot events); nothing raises those events for a body.
  - Leads in 1.0.2.1: `TASK_SHOCKING_EVENT_REACT`, `TASK_REACT`, `SET_PED_RELATIONSHIP_GROUP_HASH` /
    `GET_PED_RELATIONSHIP_GROUP_HASH` (give bodies the local player's group), the reaction task types seen in
    c93-37 after a death nearby (207, 402, 358, 264, 100, 201, 280, 319, 302; a112 finding). Find what the title
    raises when its own player fires or draws (the event the peds' reaction tasks come from) and raise the same
    at the body, on the ambient host only (the others get the result through the copies).

- 2026-12-07 night (Agent A), 0.0.63: Event 17 AmbientCombat (weapon, target player, flags, shot counter) from
  a host for its armed peds; copies get the weapon (`arm`), the go-to-while-aiming task at their target and
  bullets for the shots counted (damage 8 only when the target is the local player). Event 18 Wanted relays a
  player's wanted level; the host sends police (group 0xA49E591C) within 80 m after a wanted follower's body
  with TASK_COMBAT_PED, once per officer in 20 s. NPCs on the host flee a remote player's pointed gun (12 m,
  35 degree cone) as well as shots. **Untested with an armed NPC**: none appeared in c93-47..49 (officers
  stayed in cars or walked up unarmed). `law`, `combat`, `wanted N` test commands.

- 2026-12-08 00:30 (Agent A), c93-51 (c974, released as 0.0.63): **weapon in hand and aim verified** between
  two games: 5 officers armed on the host, the 5 copies on game 2 hold the same item and were given the aim
  task at the host's player. Not seen yet: an NPC firing (shot playback), officers attacking a wanted
  follower (ordered 8 and 23 times in two runs, effect not observed because the host is arrested about 75 s
  after `wanted 4`), cover. Police have no health component (on foot or in cars), so `ped_has_health` is not a
  "full ped" test for them.

HANDOFF (Agent A, 2026-12-08)
- Done: events 17/18, host reader, copy weapon/aim/shots code, wanted relay, law tasking, aim scare, tests.
- Left: (1) a run where an NPC fires (give the host a weapon and shoot at officers, or wanted 5) to check
  `shots_played` and damage on a follower; (2) a run where only the follower is wanted near officers that
  are already there (host not wanted, so it is not arrested); (3) stop a follower's own game from dispatching
  police of its own (not looked at); (4) cover flags are only read on peds with the health component.
- Next step: job with host `weapon` + `shoot` at an officer at t=95, law/combat every 5 s.
- 2026-12-08 morning (Agent A, 0.0.64 c977-c981, jobs c93-53..58; docs/findings/a93-viewer-tests.md):
  - c93-53 crash fixed (IS_PED_IN_WRITHE on a ped without its component; `ped_has_writhe`, `ped_claimable`).
  - A wanted player hosts its area (c976): police of that player's own game go after it, the other game sees
    them armed and aiming (c93-54: 4-6 officers, 4 copies with the same weapon). This is the tester's
    "police don't target the client".
  - **Why no shot ever reached a follower:** IS_PED_SHOOTING is a one-frame flag; the per-tick query saw 0
    of 6 real shots of the local player. c979 counts shots by the drop in the ped's ammo: 53 in c93-56, 117
    in c93-57, all sent on; the follower played the bullets.
  - The tester (07:15): officers firing at another player show no firing animation on the client. c978 gives
    the copy `_TASK_FORCE_FIRE_AT_ENTITY_WHILE_AIMING` (fn 0x44E77E0; burst pattern, 450 ms per shot, blanks
    via SET_PED_CHANCE_OF_FIRING_BLANKS) for every batch of shots. 151 given in c93-57; whether the copy
    visibly fires is still to be seen in a screenshot (c93-58 puts game 2 next to the fight).
  - A watching player got a wanted level of its own (c93-51/54/55). c981: a follower's maximum wanted level
    is 0 while its host is wanted (`REVIVED_WANTED_CAP=0` off). Side effect: a follower cannot become wanted
    while the host already is.
  HANDOFF: next = read c93-58 (combat lines, screenshots cops*), then cover; `copyfire N` plays N shots on
  every armed copy without the host.

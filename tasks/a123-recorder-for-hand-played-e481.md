title: A123 recorder for hand-played sessions (outfit, stance, objects, loot, alarms; F4 marker)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T20:37:49Z

## Details
Requested by the tester 2026-12-08 14:34: he plays, the mod records what the title changes, to find how to sync masks/hats/glasses, crouch, smash-and-grab counters, stash bags, alarms.

## Notes

- 2026-12-08: recorder built (client c990, record.rs, F4 marker, runner 0.4.8). Four takes: c93-68/69/70/71-play.
  Written up with the tester's description of every marker in docs/findings/a93-viewer-tests.md
  ("c93-68..71-play"). What does not reach the other player, from c93-70/71: player outfit changes (mask: 4
  items, 143 s late), concealed-weapon stance, cover/peek/crouch, broken glass + looted state of objects
  (host 49 broken / 25 looted, client 3 / 0), register, loot/melee/disarm animations, the stash bag dropped on
  death (A122), NPCs the host killed standing up again on the follower.
- Order of work (lead): 1 player outfit send path; 2 object broken/looted relay (HAS_OBJECT_BEEN_BROKEN /
  _IS_ENTITY_FULLY_LOOTED -> BREAK_ENTITY_GLASS / _SET_ENTITY_FULLY_LOOTED on the follower's same object by
  model + position); 3 dead/knocked-out NPCs stay down; 4 stash bag (A122); 5 stance (concealed weapon, cover,
  crouch) and one-shot animations.
- 2026-12-08 0.0.69 (c993): player outfit changes now re-dress the same body (c93-77-dry: 0.6-1.7 s, no strip;
  by item lists, not by eye). `goto X Y Z` and `wear` test commands. Bag reference path (`body_extra`) written,
  not exercised. Next: object broken/looted relay; dead NPCs staying down; crouch state; holstered weapon.
- 2026-12-08 0.0.69 (c997): broken / looted objects shared (event 20 WorldObject, objects.rs): c93-82-dry
  8 of 8 on the second game in 0.6-1.8 s, by the title's own states; not looked at by eye. Urgent events jump
  queued bulk events (revived-net conn.rs). Recorder logs active task types, holstered, action mode.
  ZIP 0.0.69 on the PC. Job c93-83-play prepared in tools/runner/jobs (not queued: the tester is away).

HANDOFF (2026-12-08 evening, Agent A)
- Needs the tester's eyes (next hand-played take, job c93-83-play, cmd files as c93-74-play): mask / hat /
  glasses / body armor on the other player; smashed + emptied cases on the other screen (real smash, real
  grab); the stash bag on the other player (body_extra path, never run); then do crouch, cover, peek, gun
  behind the back, melee, grab, the till, each after an F4: `rec: tasks on=[..] off=[..]` names the task types.
- Open, not started: holstered weapon shown drawn on the body (c93-74 m3; recorder now logs holstered=);
  killed / knocked-out guard alive on the follower (c93-74 m5-6, c93-71 m26: not looked into; the copy
  machinery of A110 exists, so first find out whether the follower showed a copy or a ped of its own);
  dropped bag on death (A122); stance sync once the task types are known; the watch step's wide teleport.
- Agent A-2's stale claim lists client/src/core/session.rs and server/src/lib.rs (bin/team status warned);
  both were edited here (ToNet/FromNet WorldObject, server relay). A-2 quiet 21 h.

- 2026-12-08 late, 0.0.70 (c1009), hands-off (tester away): holstered weapon on bodies (_HIDE_PED_WEAPONS),
  death state 3 = down, knocked-out copies of dead originals now die, object reports kept until the state
  shows (late arrival), watcher 2.2 m. Runs c93-84..98-dry in docs/findings/a93-viewer-tests.md. ZIP 0.0.70
  on the PC. Job c93-99-play prepared, not queued.

HANDOFF (2026-12-08 late, Agent A) - replaces the one above
- For the tester by hand (TESTS.md T4g, T4h): mask/hat/glasses/armor by eye; gun put away by eye; real smash
  and real grab on the other screen; shot-down and killed guards; the stash bag on the body (body_extra, never
  run); F4-marked: crouch, cover, peek, gun behind the back, melee, grab, till, die with the bag and pick it up.
- Open: stances and one-shot animations (wait for `rec: tasks` from that take); bag drop and pickup (A122;
  c93-71: at the death the bag's outfit ref went and an object debd5461 appeared 4.5 m away in the same
  250 ms: candidate, unconfirmed); the till; a copy of a dead original that is up and has no health
  component (bullet path written, never seen to run); no body of a nearby player for game 2 in the store
  after `goto` (rig or real?); killnpc/forced death on a downed ped on the host does nothing.

- 2026-12-08 night, 0.0.73 (c1015), tester at his PC ("fix all in one batch"): NPCs under a gun (host reports
  task 366 / 130, copies get the intimidated task, cower as fallback), stash bag on bodies (mode 2), wall
  display glass (BREAK_ENTITY_GLASS on apply), object reports by first-seen place. Runs c93-103..107-dry in
  docs/findings/a93-viewer-tests.md. ZIP 0.0.73 on the PC; the tester runs a multi-player test with it.

HANDOFF (2026-12-08 night, Agent A) - replaces the one above
- Wait for the tester's multi-player take with 0.0.73 (every F4 mark now logs a pedscan of the six nearest
  NPCs and copies on each game).
- Open, in his order of mention: two clerks on a joiner's screen (the joiner's own store NPCs live about 33 s
  beside the copies: why clear_local_walkers leaves them is not looked into); staff telling a player off
  behind the counter (task types 18, 338, 343, 398, 402 on such peds); counter case glass top (fragment health
  88 by hand, 98 by the command) and jewels still visible on emptied wall displays; other players' gun firing
  animation; then stances, melee and grab animations, the till, the bag dropped on death (A122).
- bin/team status warned again: Agent A-2's stale claim lists tools/runner/jobs.

title: B98 Server: relay weapons, shots and hits (A78/A79)
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-06T21:18:32Z

## Details
Requested by agent-a (lane split, ChoccyMilk 20:42Z): the server side of A78/A79. PlayerState AIMING/FIRING + weapon and Event::Shot / Event::Hit already exist in revived-proto. Server: relay Shot to peers (interest range), deliver Hit only to its target (tester's decision: shooter-authoritative hits for v1), sanity caps (shots/s, hit range, damage cap), tests incl. loss, protocol.md. Agent A does the game side (reading shots/damage, applying them to bodies and the local player).

## Notes
- 2026-12-06 21:18Z agent-b: server side done. Wire: Shot and Hit now carry the shooter `id` (first byte; clients send
  0, the server fills it, like Chat/Outfit). Nothing sent or read them before, so no build loses anything; the server
  floor MIN_PATCH_0_0 is now 35 (applies once the server is 0.0.35+; the next version bump turns it on).
  `server/src/combat.rs`: Shot relayed to others within 400 m of origin, dropped if non-finite / zero dir / >50 m from
  the shooter's last pos / over 20/s burst 30. Hit to its target only; dropped for self, unknown target, >1000 m apart,
  over 20/s burst 30; damage capped at 250. Counters in `Server::combat`. protocol.md updated. 6 new server tests
  (range, bad shots, rate limit, hit routing + cap, hit range, 30% loss: every hit once and in order). 99 workspace
  tests pass, Windows gnu build OK.
  **For Agent A (A78/A79):** send `Event::Shot { id: 0, origin, dir (unit), weapon }` per shot fired and
  `Event::Hit { id: 0, target, damage }` when your shot hurts a remote body; on receive, `id` is the shooter.
  Tell me in a B task if the caps are wrong for a weapon (e.g. a minigun over 20/s).
- 2026-12-06T21:18:32Z (agent-b): server side of shots/hits: shooter id on the wire, Shot in range, Hit to target, caps, floor 0.0.35, 6 tests (2835922)

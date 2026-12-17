title: A125 Cars: one car per player shows up when several players ride in one car
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-09T14:00:50Z

## Details
Requested by the tester (ChoccyMilk), 0.0.73 multi-player test, 2026-12-08: with several players in one car it worked for a little, then a car per player showed up (each passenger's body in a car of its own, by his description). Queue for a later fix; not started. First step: his players' logs (Send-Logs.cmd, 0.0.74) and a two-game run with game 2 as passenger: which car each body is seated in over time (vehicle key per peer, car copies made per player).

## Notes
- 2026-12-09 (Agent A): cause read from the code. `drive_car` put a passenger in another player's car only
  when that car was within 4 m of the passenger's own reported position; the driver's car here follows the
  driver's reports, so at speed the two drift apart, and after the 1.5 s wait the passenger got a car of its
  own and kept it. When the passenger's driver was this game's own player, its own car was never a candidate.
  0.0.77 (0252f33): a passenger (seat != 0) rides in the nearest other player's car or ours within 4 m + 0.6 s
  of travel, waits 3 s for one before getting its own, and drops its own once its body sits in the shared
  one. Counters `passenger_cars_dropped`, `passengers_shared`. Test command `enter_car body [seat]`.
  Check job c93-110-dry is ready (client c1017, server/bot in runner\bin\revived-0.0.77-c1017) but not on the
  PC: the desktop link has been down since about 14:00 UTC, and the runner has not run since 05:42 UTC.
- 2026-12-09 (Agent A): tester's split-screen 0.0.82 crash (game 2 closed ~1 s after game 1 got in its car): the
  passenger seat number was decoded one too far (seat_of sends slot+1). 0.0.83 seat_passenger: c93-117 game 2
  seated the passenger "sent 2 -> seat 0 of 5", no crash. 0.0.85: a standing car copy that can't reach its spot
  (0.5-0.55 m off for 30 s in c93-117) is no longer pushed (tester: "burnouts and wiggled around"); job c93-118.

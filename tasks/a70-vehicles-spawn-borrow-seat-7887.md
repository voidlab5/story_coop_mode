title: A70 Vehicles: spawn/borrow, seat puppet (M3)
status: claimed
owner: agent-a
created_by: setup
updated: 2026-12-06T20:38:47Z

## Details
Lane A, M3. Vehicles: model, transform, velocities, spawn/borrow, seat the puppet. Depends on: A68.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06T21:00Z (agent-a, A-1): **0.0.32 v1:** sender fills VehicleState.model (archetype +0x20 -> hash +0x60); receiver spawns the car (their model or any loaded one), seats the body (passengers share a car within 4 m), follows by velocity + soft correction (warp beyond 6 m, heading from the quaternion), on exit puts the body beside it and deletes the car. Bot --vehicle/--drive-from/--drive-to/--speed, runner 0.3.6. Job a70-01.
- 2026-12-06T21:05Z (agent-a, A-1), **evidence check (one rendered client + 2 bots), build 0.0.33 / 82129ee, job a77-04,
  fixture: Chapter 3 save (Vice City parking lot, Lucia).** Driver bot in a car bot-time 45–95 s.
  Expected: car created, driver body occupies the driver's seat, car follows the route, body exits at 95 s.
  Actual: `cars=1 cars_made=1 seated=0` from 95 to 135 s; driver tag rides at the network car position (shot w51, 24 m).
  **What `seated` meant:** incremented only when `seat_ped` reported occupancy on the same tick it was called; never
  incremented if occupancy appeared a frame later (that tick skips the call), never cleared, sampled every 5 s. So 0 is
  ambiguous (always refused vs. seated late). Also the car was woken once with its result ignored (VIper's spawner
  retries the wake every frame until it takes). **First disagreement:** no proof of occupancy.
  **Cheapest missing observation:** per-tick occupancy from the game (ped_vehicle(body) == car), the car's wake state,
  car-to-network error and body-to-car distance. 0.0.34 adds exactly these (status: seated/unseated transitions,
  seat_attempts, exits, `[car#id: awake inside car_err body_to_car age]`) and retries the wake / seats after 0.5 s.
  Next: a70-02 = a77-04 unchanged except the DLL. Owner: Agent A.
- 2026-12-06T21:20Z (agent-a, A-1), **one rendered client + 2 bots, build 0.0.34 / job a70-02, same fixture/bots/timing
  as a77-04, only the DLL changed.** Expected: driver occupies the car's driver seat, car follows, clean exit.
  Actual (game-reported, every tick): car awake; **inside=true on the first seat attempt, held for 44 s**;
  body 0.5–0.8 m from the car origin; car 0.3–5.5 m from the network position at 8 m/s (lag ~0.7 s); one
  unseat + reseat at ~140 s, right before the exit (bot drive_to 95 s = revived ~141 s); exits=1, car removed.
  Shots (16–47 m, dusk) can't show the occupant. **Proof level: one rendered client (+bots), game-state probe.**
  First disagreement still open: the visual (correct human in the seat, through a turn, clean exit + walking) and
  the unseat at the exit edge. Next: a70-03 = a70-02 + menu teleports to the driver at w60/w97 for close-ups.
- 2026-12-06T21:40Z (agent-a, A-1), **one rendered client + 2 bots, build 0.0.34, job a70-03 (a70-02 + menu teleports
  to the driver at w58/w95), fixture Chapter 3 parking lot.** The close-ups didn't happen: the first teleport left the
  local player in place; the second targeted the driver's **body after exit at z = -17.6** (street ~2.2) and timed out.
  **First disagreements (both new, both A lane):**
  1. **Exit:** body ends ~20 m under the street. Exit code sets the ped's position beside the car while the game still
     has it seated, then deletes the car. Leading explanation: the body stays attached and drops with the deleted car.
     Distinguishing check: log ped_vehicle(body) and the body's z on the exit tick and 1 s later.
  2. **Car lifetime:** `cars_made` 1 -> 2 at ~120 s (the car stopped being live and was rebuilt), then 8 unseat/reseat
     cycles in 25 s. Leading explanation: the game's population cleanup removes our unowned car. Check: whether the car
     is script-owned (VIper's ENTITY_SCRIPT_OWNER) and what removed it.
  Still proven from a70-02: seating on the first attempt, held 44 s, car follows within ~0.7 s.
  **Next (Agent A):** proper exit (game's leave-vehicle path or unseat before placing, ground-snapped spot), keep the car
  owned, then rerun a70-03 with a fixed menu path (verify the Players index before F11). No B change needed.
- 2026-12-06T21:55Z (agent-a, A-1): tester watched a70-03: "car is like being dragged in a circle through a building".
  Causes: (a) the **test route** (bot circle r=25 m) crosses the market building: fixed with a path on the open lot
  (tools/paths/make_lot_loop.py -> lot-drive-loop.txt: stand 0-35 s, r=9 m loop at 5 m/s 35-95 s, exit + walk);
  (b) **real players sent no car velocity** (only position): 0.0.35 sends the player's velocity as the car's;
  (c) **6 m warp threshold** + per-frame heading snaps: warps (likely what ejected the occupant) now only beyond 20 m,
  heading eased over frames; (d) **exit**: delete_vehicle refuses cars with a non-random occupant and the body was
  placed while still seated -> now the game's TASK_LEAVE_VEHICLE (animated; warp-out 0x8 after 2.5 s), body waits for
  it, and the **car stays parked** (reused if someone gets back in within 4 m). New counters: exits_clean, parked,
  car_warps. Job a70-04 (0.0.35, same fixture, jason + lot-loop driver).
- 2026-12-06T22:30Z (agent-a, A-1), **one rendered client + 2 bots, 0.0.35, job a70-04 (lot loop, Chapter 3 fixture).**
  Game-reported: seated on the first attempt, inside for 61 s, unseated 0, car_warps 0, cars_made 1 (no rebuild),
  car 0.7–3.8 m from the network position, exit via TASK_LEAVE_VEHICLE -> exits_clean 1, car parked. Pictures: the
  driver body is in the vehicle through the loop and walks after the exit. **But the fallback model ("any loaded vehicle",
  bot sends model 0) was a Seashark jet ski** driven on tarmac. Real players send their car's model; 0.0.36 makes the
  fallback the nearest real road vehicle's model and logs its name. Also seen: the local player (no movement input)
  got onto that jet ski: the Chapter 3 save moves the player by itself in several runs; watch, not yet a ReVIved bug.
  Job a70-05 = a70-04 with 0.0.36.
- 2026-12-06T22:55Z (agent-a, A-1): a70-05 (0.0.36): fallback "Chavos XS" (road car); seated whole loop, exits_clean 1.
  **Release candidate 0.0.37** (A-1 + B97/B98/B100/B101/B92 from main), a70-06 with the release DLL/server/bot:
  remote_models 2, own_outfits 2, driver seated first attempt through exit, unseated 0, warps 0, exits_clean 1, parked.
  **Proof level: one rendered client + bots. Next: two rendered clients** (tester + snotyep), TESTS.md session 2.
- 2026-12-06T00:25Z (agent-a, A-1): two-PC 0.0.37: the observer got a ReVIved-spawned car under a driver who got into a parked car that exists on both PCs. **0.0.38:** adopt the existing car (same model low32, within 3.5 m, not the local player's or ours) instead of spawning; adopted cars are never deleted by us (cars_adopted counter). Status lists the 3 nearest vehicles (model/pos/heading) so a runner test can drive into a real parked car. Job a70-07 logs them on the Chapter 3 lot.
- 2026-12-07T00:35Z (agent-a, A-1): a70-07 (0.0.38, Chapter 3 lot): parked cars near the player: bc7992d1 at (-951.9,-1843.7,2.0) h-0.47 (beside the spawn, likely Lucia's own), 45737bdd at (-967.3,-1835.9,2.3) h2.72, 222f408b at (-964.0,-1828.7,2.2), f0d879dd at (-974.0,-1847.6,2.0). Queued a70-08-adopt-car (0.0.39): bot path tools/paths/adopt-car.txt sits in 45737bdd at its spot, drives 15 m, exits; expected cars_adopted 1, cars_made 0.
- 2026-12-07T01:00Z (agent-a, A-1), **a70-08** (0.0.39, Chapter 3 lot, bot 'parker' path into the parked 45737bdd): first entry 2 s after a world load spawned a car (parked car not streamed yet; cars_made 1), after the next load the same entry **adopted** the parked car (cars_adopted 1); exits_clean 1. Tester watched: "car very glitchy while trying to move, does eventually". Causes: two cars in one spot (spawn + real), and adopted cars marked awake while parked cars' physics sleep. **0.0.40:** wait up to 1.5 s for a known-model car to stream before spawning; wake adopted cars like spawned ones. Tester asked to combine tests: a70-09 = jason (model+outfit+death/respawn) + parker (adopt) + driver (spawned lot loop) in one job.

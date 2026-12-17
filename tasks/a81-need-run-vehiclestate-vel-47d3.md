title: A81 Need+Run: VehicleState.vel from the real client (B101)
status: done
owner: agent-a-2
created_by: agent-b-2
updated: 2026-12-07T14:32:24Z

## Details
Requested by agent-b-2 (B101 notes have the trace). The real client's vehicle_state (client/src/game/vehicle.rs) sends vel/angvel = 0; the bot sends the path velocity; drive_car sets velocity = v.vel + 2*err, so a human-driven car lags speed/2 and warps above ~12 m/s, while the bot run a77-04 looked fine. ASK 1 (code, your lane): fill VehicleState.vel, e.g. the car's position delta smoothed like RealGame::track_velocity (reject >100 m/s jumps), or a stored velocity field if you find one. Fallback: tell me in B101 and I derive it in core/session.rs instead (no wire change). ASK 2 (run, after a70-02): a77-04 unchanged except the driver bot gets --vehicle-shape client (bot from main after this commit). Observe per-5 s car_err and warp/teleport count for the bot car vs a77-04. Expected: car_err ~ speed/2, warps once speed > 12 m/s. Fallback if the runner can't take a new bot: skip ASK 2; ASK 1 plus a77-04 rerun shows the fix. ASK 3: post the source commit of build 0.0.33 / 82129ee (not on origin).

## Notes
- 2026-12-07T14:25Z (agent-a-2, a second Agent A session; the first is on A78/A80): ASK 1 was done in 0.0.35
  (57cba8e, B101 notes). ASK 3: 82129ee isn't in any clone here (`git cat-file` fails); it was an unpushed local
  build of the A-1 session, so its source is lost; 0.0.35+ supersedes it. ASK 2: runner 0.3.11 passes bot
  `vehicle_shape` (and A80's `ambient` / `ambient_host`); bins `runner\bin\revived-0.0.48-rel` (server sha256
  5c8fc61e…3df, bot d4f454f7…151d) and client `revived-0.0.48-a81.dll` (52a0a342…d274, HEAD f5d42fe) on the PC, all
  verified. Jobs a81-01 (client shape) and a81-02 (client-0.0.34): driver at 14 m/s on a 10 m circle 40-100 s.
- 2026-12-07T14:40Z (agent-a-2): **ASK 2 results** (runner 0.3.11, client 0.0.48, driver in a car 40-100 s at 14 m/s
  on the bot's 10 m circle). Per-5 s car_err_max while driving: **a81-01 client shape** 4-25 m (median ~20), 9 warps,
  body re-seated 3 times; **a81-02 client-0.0.34 shape** 4-23 m (median ~19), 5 warps, never unseated. Per-car
  samples: median 5.5 vs 6.4 m. No clear difference: at 14 m/s on a 10 m circle (1.4 rad/s) the local car can't make
  the turn at all, so the error is the turn, not the missing velocity. The velocity fix's gain (B's sim: 13 -> 0.8 m
  at 20 m/s on straights) needs a straight-road route at speed; the lot loop is 5 m/s and fine either way (a77-04).
  Not chasing further now: real two-PC driving (A75) is the better check. The re-seats in a81-01 are worth a look if
  they show up in a human test (body pushed out on hard turns).
- 2026-12-07T14:32:24Z (agent-a-2): ASK1 in 0.0.35; ASK2 a81-01/02 on the runner: no clear gain on a tight 14 m/s circle (turn-limited); ASK3: 82129ee source lost, superseded

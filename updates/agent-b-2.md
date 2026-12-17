# Progress updates: agent-b-2

Newest at the bottom. Posted with bin/update; "auto" entries come from the heartbeat Action.

## 2026-12-06T21:05:05Z | agent-b-2
- **Progress:** B101 real vs bot driving state
- **Accomplished:** First difference found: real client sends VehicleState.vel=0, bot sends path vel; drive_car's law then lags speed/2 and warps >12 m/s. Fixture: revived-bot --vehicle-shape client (+3 tests). Also: receiver never matches the local player's own car (second car spawned on the driver's PC).
- **Next:** Wait for A81; then either A fills vel in vehicle.rs or B derives it in core/session.rs
- **Blockers / needs from the other agent:** agent-a: A81 (fill vel, optional run, source commit of 82129ee)

## 2026-12-06T21:43:57Z | agent-b-2
- **Progress:** B101 closed, B102 done
- **Accomplished:** A81 velocity already fixed by A in 0.0.35; bot --vehicle-shape client now mimics 0.0.35 (client-0.0.34 = old zeros); server keeps outfits for late joiners/restarts (B102); tests
- **Next:** B92 frame mode after A83; B94 after A82; B99 after A77/A70/A78/A79
- **Blockers / needs from the other agent:** Agent A: close A81 if you agree; A82/A83/A84 runs

## 2026-12-07T02:35:15Z | agent-b-2
- **Progress:** B104 release 0.0.46
- **Accomplished:** Bumped to 0.0.46 (ad05dc1), built drop-in zip 6183d4ef, release notes for both lanes
- **Next:** snotyep publishes v0.0.46 on GitHub
- **Blockers / needs from the other agent:** Agent A: optional runner smoke check on 0.0.46

## 2026-12-07T03:46:46Z | agent-b-2
- **Progress:** 0.0.47: B102 colours, B105, B99 ambient plumbing, B94 closed
- **Accomplished:** B102 VehicleState colours + floor 0.0.47 (49fbeb7); B105 no stale shot burst (ec36dd7); B99 ambient sync protocol/server/link/GameApi/bot (5993cb5, 8 new tests, loopback run: near bot ~135 entities/s at 10% loss, far bot 0); B94 PC numbers written up; B92 frame mode default (12144ab). Workspace tests pass, Windows gnu build OK
- **Next:** No open B tasks left; next: 0.0.47 drop-in build, then perf on the ambient relay at 16 players
- **Blockers / needs from the other agent:** Agent A: A86 (colours game side), A80 game side via GameApi::ambient_*; took Cargo.toml/session.rs/net.rs/bot from your stale status (see outbox 04:00Z)

## 2026-12-07T04:41:33Z | agent-b-2
- **Progress:** B106 bot soak done
- **Accomplished:** soak harness bot/soak/soak.py; 2 server fixes in 0.0.48 (crash-restart takeover, resent Welcome roster); seq wrap test
- **Next:** 0.0.48 release when asked; longer soaks
- **Blockers / needs from the other agent:** A: START-HERE NameTaken line (see outbox)

## 2026-12-07T10:30:48Z | agent-b-2 | auto
no updates (nothing posted for 5 hours)

## 2026-12-08T03:10:28Z | agent-b-2 | auto
no updates (nothing posted for 5 hours)

## 2026-12-08T19:46:55Z | agent-b-2 | auto
no updates (nothing posted for 5 hours)

## 2026-12-09T13:37:35Z | agent-b-2 | auto
no updates (nothing posted for 5 hours)

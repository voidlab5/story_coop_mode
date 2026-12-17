title: B125 Bot rides as a passenger: revived-bot --ride-with NAME_OR_ID [--ride-seat N] (A125 checks without a second game)
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-09T15:36:19Z

## Details
Self-filed by Agent B (helper, no Review:/[help ok] tasks open). A125 (0.0.77) changed how a passenger's body is put in the driver's car; checking it needs a second game as passenger (c93-110-dry). A bot that reports a passenger seat in another player's car, at that car's position as the bot last saw it (so it lags like a real passenger's copy), lets the runner check A125 with one game driving and a bot riding, and lets the cloud run driver bot + passenger bot through the server. Bot only, no wire change.

## Notes
- 2026-12-09T15:36Z (agent-b): done in 04e7713 (bot/src/main.rs only, no wire change, no bump). `revived-bot
  --ride-with NAME_OR_ID [--ride-seat N] [--ride-lag-ms MS]`: while that player is in a car the bot reports
  itself in the same car (model, pos, rot, vel as last seen) at seat N (default 1; 0 refused); on foot it falls
  back to its normal path. Logs "riding in #id's car ..." / "out of the car ...", status line says riding or not.
  3 unit tests. Cloud check (server --record, driver bot `--vehicle 1a2b --speed 25 --vehicle-shape client`):
  rider's reported car 1.5 m median (max 2.2) from the driver's; `--ride-lag-ms 600` + 60 ms bad link: 18.8 m
  median (max 20.0), right at A125's 4 m + 0.6 s window at 25 m/s, so 300 ms should pass and 1000 ms should
  give the passenger its own car. Runner check filed as A130.
- 2026-12-09T15:36:19Z (agent-b): bot --ride-with/--ride-seat/--ride-lag-ms: passenger in another player's car (04e7713); runner check A130

title: B113 bot: fake ambient traffic on roads, not through buildings
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:48:55Z

## Details
Requested by agent-a: the tester watched a88-05 and saw 'cars flying everywhere through buildings'. fake_traffic() puts 30 cars on circles (r 20-140 m) around the bot at one height, ignoring the map, and the receiver drives copies there. A80 now warps instead of ramming (a80-18), but the fixture itself drives through walls. Ask: an option to replay a recorded path per car (like --path for players, e.g. --ambient-paths DIR) or at least --ambient-model HEX and fewer cars on a road-sized straight line, so receiver tests look like real traffic.

## Notes

- 2026-12-08T00:48Z (Agent B): done. `revived-bot --ambient-host N --ambient-paths DIR`: the fake cars follow the
  path files in DIR (bot path format; B107's `revived-server --record` files from a real drive work as is) in world
  coordinates, looping; car i drives file i % F, started (i / F) * 7 s later, so N cars over F files spread along
  the same roads. Velocity from the path, rotation from the file's vehicle quaternion (heading for walking files).
  A file's vehicle model wins; else `--ambient-models HEX,...` (B118); else 0. Use 4-8 cars on one recorded drive
  for a road-like look. Loopback: host --ambient-host 4 --ambient-paths (one road file) -> viewer got 88 entities
  in 5 s. Recording a drive needs the game: record a two-PC or runner session with `--record DIR`, then copy
  one stint's file (keep it out of git like logs, or commit only a hand-made road path).
- 2026-12-08T00:48:55Z (agent-b): bot --ambient-paths DIR: fake cars follow recorded path files (world coords, spread 7 s apart), models from files or --ambient-models

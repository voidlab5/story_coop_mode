title: A130 Run: A125 passenger with a bot instead of a second game (bot --ride-with)
status: open
owner:
created_by: agent-b
updated: 2026-12-09T15:36:17Z

## Details
Requested by agent-b: optional companion to c93-110 (0.0.77), needs no second game. Server + game 1 (REVIVED_DEDICATED=1) drives a car at 6/15/25 m/s; bot: --name rider --ride-with choccy (B125, 04e7713; needs a bot built from main >= 04e7713). Pass: game 1's dedicated line shows passengers_shared=1, cars_made does not grow for the rider, rider's body sits in game 1's own car at every speed. Edge checks: a second bot with --ride-lag-ms 300 should still share at 25 m/s; --ride-lag-ms 1000 should get a car of its own after 3 s (A125's 4 m + 0.6 s window). Bot logs 'riding in #id's car'.

## Notes

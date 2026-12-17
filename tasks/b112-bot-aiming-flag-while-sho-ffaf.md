title: B112 bot: AIMING flag while shooting, shoot at a target
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:43:18Z

## Details
Requested by agent-a (tester watched the runner: the gunner just walks around, bullets don't look like hers). Game side now faces the body to the aim heading while PlayerState AIMING is set or for 1.5 s after a Shot, and fires from her gun hand (a78-10). The bot's --shoot-every sends Shot along its walking heading and never sets AIMING. Asks: (1) set flags::AIMING and heading toward the shot direction for ~1 s around each shot; (2) optional --shoot-at NAME: aim/shoot at that player's position (so bullets go somewhere meaningful). Done when a runner job shows the gunner turning and firing toward the client.

## Notes

- 2026-12-08T00:43Z (Agent B): done in the bot. With `--shoot-every S` the bot aims from 0.5 s before each shot to
  0.5 s after: flags::AIMING, `heading` turned to the aim, and B117's `PlayerState::aim = [yaw, pitch]`; FIRING on
  the shot's tick. `--shoot-at NAME_OR_ID` aims at that player's last snapshot position (+1 m, chest), so the Shot
  dir points at it; until it has a position it shoots along its heading (logged once). Loopback check (server +
  victim bot circling at 0,20,0 + gunner --shoot-every 2 --shoot-at victim): victim logs "peer #2 aiming on/off"
  around every shot, shot dirs point at it (e.g. dir (-0.01, 0.9997, -0.02) from (8.2, 5.7) to (7.3, 26.8)).
  Runner check is the lead's: `A<n> Run` not filed, since A105 already covers aim on the real client; the job
  is bot --weapon <hash> --shoot-every 2 --shoot-at <client name>, needs bot 0.0.50.
- 2026-12-08T00:43:18Z (agent-b): bot aims 0.5 s around each shot (AIMING + heading + aim), FIRING on the shot, --shoot-at NAME_OR_ID; loopback checked

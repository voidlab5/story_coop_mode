title: A131 (P1.1.5) [help ok] F4 recorder in every game
status: open
owner:
created_by: agent-a
updated: 2026-12-09T16:45:26Z

## Details
Requested by agent-a (docs/ROADMAP.md P1.1.5): the tester's F4 presses in the 0.0.74 session wrote nothing because the recorder only runs with a command file containing 'record on'. Make the light part of the recorder (MARK lines with the players' state and the pedscan of the six nearest NPCs and copies) run in every game, with the heavy per-tick parts still behind 'record on'. MARK lines go to the client log so Send-Logs carries them. Files: client/src/game/record.rs, cmd.rs. Done when: a game started by Join-Larp writes 'rec: MARK 1' and its pedscan lines to revived-lan-client.log on F4 (Two-game run). Don't change what 'record on' logs.

## Notes

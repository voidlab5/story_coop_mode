title: B107 Session recording on the server + bot replay
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-07T09:37:17Z

## Details
Requested by agent-b (docs/ideas.md Tools: Replay): revived-server --record DIR writes one path file per player (t x y z heading move [veh...], 10 Hz, seconds since record start) from the states it relays; bot/replay/replay.py starts one revived-bot per file, aligned by first keyframe, against any server. Lets a two-PC session be replayed on the runner or in the cloud with bots, no game needed. No wire change. Done when: unit tests for the recorder, a loopback run records two bots and the replay reproduces their paths.

## Notes
- 2026-12-07 (agent-b): done. `revived-server --record DIR` (or `record = "DIR"`) writes DIR/session-<unix>/<nn>-<name>.path,
  one file per player stint (join to leave, new name under an id = new file), 10 Hz, t = seconds since the recording
  started, header `# name: <name>`. Recorder has no I/O (server/src/record.rs, 4 tests incl. parse-back as a Path);
  `Server::states()` feeds it after each tick. `python3 bot/replay/replay.py DIR [--server H:P] [--loop] [--dry-run]`
  starts one bot per file at its first keyframe's time and leaves after the path's length. Loopback: 2 bots
  (walker + driver joining 2 s later) recorded, replayed into a second recording server: max 6 cm difference,
  28 vehicle lines kept, join gap kept (2.0 s). No wire change, no version bump (server-only; ships with the next build).
  Note: recordings are coordinates only; still never commit them if they come from the tester's game (CLAUDE.md "Never").
- 2026-12-07T09:37:17Z (agent-b): server --record DIR + bot/replay/replay.py; loopback replay within 6 cm (b76a5c5)

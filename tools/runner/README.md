# ReVIved runner (Agent A, A69)
Hands-off test runner for larp on the tester's PC. Lives on the PC at `C:\Users\<user>\Downloads\revived\runner\`
(beside `Larp\`); this folder is its source. Started once with `START-RUNNER.cmd`, then it runs jobs that
agents drop into `runner\queue\` through the desktop link. Full behaviour: the header of `revived-runner.ps1`.

`C:\Users\<user>` here and in `jobs\` stands for the tester's real user folder, which the repo does not name.
The job files are records: a job that is queued needs the real path in `saves_from`.

## Job file (`queue\<id>.json`)
| Field | Default | Meaning |
|---|---|---|
| `id` | file name | results go to `runner\results\<id>\` (letters, digits, `.` `_` `-`) |
| `console` | `series-s` | `series-s` or `series-x` (the tester: Series S runs better) |
| `max_seconds` | 900 | the whole job's cap |
| `world_seconds` | 60 | time in the world (from the probe's `phase=in_world`) before larp is stopped |
| `screenshot_every` | 30 | seconds between screenshots (`0` = none) |
| `press_enter` | true | tap Enter (= A) every 2 s until in the world |
| `env` | – | extra `LARP_*` / `REVIVED_*` variables |
| `actions` | – | in the world: `{at, key, hold}` (letter or `0x..` virtual key), `{at, mouse_dx, mouse_dy}`, `{at, shot}`; a `key` with `mouse_dx`/`mouse_dy` holds the key while the mouse moves (0.3.13: weapon wheel, Tab = `0x09`); `{at, aim: seconds, shots: n, shot: name}` holds the right mouse button, left-clicks `n` times and screenshots 1 s in (0.4.0) |
| `saves_from` | the tester's saves | a folder holding `0009000000000001\`, or a `.zip` of it, under Downloads (boat save: `C:\\Users\\<user>\\Downloads\\0009000000000001.zip`) |
| `mods` | all | the `revived-*.dll` names to load; others go to `Larp\mods-off\` (moved, never deleted) |
| `second` | – | 0.4.0 (A93): `{name, env}` starts a **second game** once the first is in the world: its own copy of the saves (`data2\`), log `revived-2.log`, status files `*-2.*`, player name `name`, the job's env plus `env`. Enter is tapped into it until it is in the world, then both windows are tiled side by side. The action clock (`at`, `world_seconds`) then starts when the second game is in the world. Actions take `"to": "second"`; every `shot` is taken of both windows (`...-p2.jpg`) |
| `bot` | – | `{bin, port, sha256: {exe: hash}, bots_at: "world"\|"start", bots: [{name, circle "x,y,z" \| path, offset, chat}]}`: revived-server + bots from `runner\bin\<bin>\` on 127.0.0.1 for the job (A69). Also `ambient: true` (server `--ambient`) and per bot `ambient_host: N` (`--ambient-host N`), runner 0.3.11, bins 0.0.47+ (A80); per bot `vehicle_shape`: `bot`\|`client`\|`client-0.0.34` (`--vehicle-shape`, A81); per bot `hit_target` (name or id), `hit_every` (s), `hit_damage` (`--hit-*`, runner 0.3.12, bins 0.0.49+, A90) |

## What a job leaves (on the PC only; never commit these)
`result.json` (reason, seconds to the world, Enter taps, mods with SHA-256, the probe's last status) ·
`play.log`, `play.log.err` (larp) · `revived-probe-*.log` · `probe-status.txt` · `snapshots.bin` (probe 0.0.2) ·
`shot-*.jpg` · with `bot`: `server.log`, `bot-<name>.log`, and joins/leaves in `result.json`. Agents read them and commit words, offsets and numbers only.

## Rules it keeps
- Only `Larp\bin\larp.exe`, with the game in `Larp\game-dir.txt`; Series S switches as `series-s.cmd`, plus
  `LARP_CONTROLS=mnk` (keys work even with the tester's pad setting) and `LARP_SKIP_INTRO=1`.
- The tester's saves are copied once to `runner\data-base\`; each job runs on its own copy.
- Keys and mouse go only to the larp window: it is brought to the front first, and nothing is sent if that fails.
  A locked screen means no keys (the job ends `never_world`).
- A `larp.exe` it didn't start (the tester playing): it waits. `STOP` file: it exits. `PAUSED.txt`: it waits.

## Updating the runner
Put the new script in `runner\update\revived-runner.ps1`: between jobs the runner keeps the old one in `runner\old\`,
swaps the new one in and restarts itself in a new window (checked 2026-12-06: 0.2.0 → 0.3.0 by itself).

## Live sessions (0.4.5, A93)
A job with `second` and a long `world_seconds` keeps both games up. In `results\<id>\`:
- `cmd.txt` / `cmd-2.txt`: commands for game 1 / game 2 (`client/src/game/cmd.rs`); append lines while the job runs
  (rewrite the whole file with the old lines kept; lines already run are skipped). Results: `cmd.txt.log`, `cmd-2.txt.log`.
- `live.txt`: `shot NAME` (screenshots of both games as `live-NAME.jpg`, `live-NAME-p2.jpg`) and `end`.

## Window layout for two-game jobs (0.4.7)
Asked for by the tester (2026-12-07): both games visible on one screen, not overlapping. Game 1 fills the left half
of the work area (the desktop without the taskbar) as soon as it has a window, game 2 the right half as soon as it
has one, and both are placed again when both are in the world. `"second": {"tile": false}` leaves the windows alone.
Screenshots still come from each window (PrintWindow), so the layout does not change them.

## Unattended two-game scripts (0.4.7, cmd.rs `ready` / `align` / `until`)
Write both command files and `live.txt` once, right after the job starts; nothing has to be timed by hand:
- `ready NAME` (command file): holds the script until that player's body exists in this game.
- `align N`: waits for the next wall-clock multiple of N seconds and makes it time zero; `until T` waits until T
  seconds after it. Both games share the PC's clock, so two scripts that use the same `align` stay in step.
- `on LABEL <line>` (`live.txt`): the runner holds that line until game 1's command log has `report LABEL`,
  then runs it (`shot`, `fire`, `end`). Lines after it wait too.

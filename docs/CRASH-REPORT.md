# Crash reports from players (for every player's agent)

The tester (ChoccyMilk) asked for this on 2026-12-08: players in a multi-player test had crashes and no way
to hand in what their game logged. Every player has Claude and access to this repo. This page is what a
player's agent does with that player's logs. Agent A (the lead) reads the reports.

The repo takes **words, hashes, addresses and numbers; never raw logs, screenshots or game files**
(CLAUDE.md "Never"). A report is a short text file with a digest, not the log files.

## The player (once, after a crash or a test)
1. Start the game again as usual if you want to keep playing (from 0.0.74 on, Join-Larp keeps the logs of
   the last ten sessions in `Larp\revived-logs\`; before 0.0.74 the next start replaced them, so with an older
   build collect the logs **before** starting again).
2. Double-click `Send-Logs.cmd` in the ReVIved folder (in the ZIP from 0.0.74 on). It puts
   `ReVIved-logs-<name>-<time>.zip` on the Desktop: the client log, larp's own output (`play.log`,
   `play.log.err`), the kept earlier sessions, the launcher's session logs, and on the host's PC the server
   logs. Without Send-Logs: the files are `Larp\mods\revived-lan-client.log`, `Larp\logs\play.log` and
   `Larp\logs\play.log.err`.
3. Give that ZIP to your own agent (or send it to the host in Discord) and say what you were doing and
   roughly when it crashed.

## Recording a whole session (the tester asked for this for the next game)
The client has a recorder (the one behind the tester's F4 takes). It is off unless the game is started with a
command file that turns it on:
1. Make a text file, e.g. `C:\ReVIved-record\record.txt`, with the single line `record on`.
2. Start the game with `REVIVED_CMD_FILE` set to that file. With the launcher: Join page, "Extra ReVIved
   settings", one line `REVIVED_CMD_FILE=C:\ReVIved-record\record.txt`. With Join-Larp: open a Command Prompt,
   `set REVIVED_CMD_FILE=C:\ReVIved-record\record.txt`, then run `Join-Larp.cmd` from that same window.
3. In the game, **F4** writes a marker (the players' state, the six nearest NPCs and their copies, what they
   run). Press it whenever something looks wrong, and say afterwards what each marker was.
4. The recording is `C:\ReVIved-record\record.txt.log` (replaced at the next start: copy it away first).
   Hand it in next to the Send-Logs ZIP; in a report, quote only the `rec: MARK` blocks that matter.
A new file every session keeps them apart: `record-<date>.txt`.

## The player's agent
You are a helper here (CLAUDE.md, docs/AGENTS.md): follow those first (`git pull --rebase`, your own name).
1. Make the digest. With Python: `python3 -I tools/diagnose/log_digest.py <the ZIP or the Larp folder> --name <player>`.
   Without Python, read the files yourself and write down the same things:
   - the first line of the client log (`ReVIved <version> loaded from ...`: the version only);
   - in `play.log.err`, every line that starts with `larp: ` and has `exception` in it, and the indented lines
     under the first one (registers, the `#0 ... module+0xoffset` stack lines, the thread-local block);
   - the last `dedicated:`, `budget:`, `frame ticks:` and `joined as` lines of the client log, and how many
     seconds the log covers;
   - nothing else from the logs. Blank user folder names and IP addresses.
2. Write `docs/crash-reports/<yyyymmdd-hhmm>-<player>.md` (local time of the crash) from this:
   ```
   # <player>, <date and time>, ReVIved <version>, host or joiner
   What I was doing: <the player's words>
   What happened: <game closed / froze / kicked>; how long into the session
   Who else was in the session, who was in whose car, who had a wanted level: <if known>
   PC: <GPU, CPU, RAM>; larp build (Larp\BUILD.txt, first line)
   ## Digest
   <the digest>
   ```
3. Commit only that file, `git pull --rebase && git push`, and tell the lead with a board task:
   `bin/team new "A<next number> Crash report: <player> <date>" "Requested by <you>: docs/crash-reports/<file>"`
   and name it in the 4th field of your `bin/update`.
4. Do not start fixing it unless the task is `[help ok]`; one crash seen by several players is one cause, and
   the lead matches the reports against each other first.

## What the lead does with a report
Same exception address as a known one: note it in that task. A new one: `tools/analysis/natdis.py` on the
stack's offsets (which title function, who calls it), the client log's last lines for what ReVIved was doing,
then a two-game run that repeats what the player was doing (`tools/runner/`, docs in `tools/runner/README.md`).

## Watching the game: the tools
- `tools/runner/` (README there): starts one or two games with a build, plays a command file, takes
  screenshots, collects the logs. The in-game recorder (`record on` in a command file; F4 writes a marker
  with the state of the players, the six nearest NPCs and their copies) is part of the client.
- `tools/analysis/natdis.py`: reads the title's native handlers from the player's own game exe (never in the repo).
- `tools/diagnose/log_digest.py`: the digest above.

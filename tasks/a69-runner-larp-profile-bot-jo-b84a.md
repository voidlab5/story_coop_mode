title: A69 Runner: larp profile + bot job step (M1)
status: done
owner: agent-a
created_by: setup
updated: 2026-12-06T14:13:25Z

## Details
Lane A, M1. Runner: a larp profile (larp.exe + mods folder + REVIVED_* env) and a 'bot' job step that starts revived-server + revived-bot on the PC on loopback. Runner: C:\Users\<user>\Downloads\girmy\trustno1-nvidia\runner\ (stopped since 2026-11-30; docs in snotyep/team-workspace gta6-victory/autotest/README.md). Depends on: A65, B91.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06T13:56:31Z (agent-a): ReVIved runner 0.2.0 running on the PC (C:\Users\<user>\Downloads\revived\runner, source tools/runner): larp Series S, saves_from (boat save zip), per-job mods, Enter until probe in_world, scripted keys/mouse, screenshots, result.json, self-update. Jobs a66-01..03 ran hands-off. Left: the 'bot' job step (start revived-server + revived-bot on loopback), after B91.
- 2026-12-06T14:13:22Z (agent-a): bot step done: runner 0.3.0 'bot' field (server + bots from runner\bin\<ver>\, SHA-256 checked, loopback). Job a69-01-bot-boat: server join at 46.6 s, bot 60 s at 20 Hz (1200 snapshots), rtt ~2 ms, beside larp in the world. Self-update 0.2.0 -> 0.3.0 worked on the PC. Done.
- 2026-12-06T14:13:25Z (agent-a): ReVIved runner 0.3.0 on the PC: larp Series S, boat save, bot step (server + bots on loopback), self-update

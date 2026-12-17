title: A92 Grey areas: read native handlers in the exe (natdis) and settle the README list
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-07T18:09:35Z

## Details
Requested by the tester (ChoccyMilk, chat 2026-12-07): solve the README grey areas; build own tools to read the game's calls. Tool: tools/analysis/natdis.py (disassembles native handlers of game_scarlett_master.exe 1.0.2.1 by RVA from the public scripthook-vi NativeDB, build 1794606036). Output: docs/findings/a92-grey-areas.md, README grey table updated, runner jobs for what static reading can't prove.

## Notes

- 2026-12-07T18:15Z (agent-a): natdis built; ~40 handlers read. Runner jobs a92-01..11 (01-06 and 09 never reached the probe: cpt3 parking cinematic / too short). Results: **aim** a92-07 gun task 0x152 true after TASK_GO_TO_COORD_WHILE_AIMING_AT_COORD (pose not seen: cinematic camera); **density** a92-10 natives write 0.0 and the game resets to 1.0 before our next tick, cars unchanged, peds inconclusive, persistent override not a plain flag; **paint** a92-11 customization-by-key returns 0 for keys 0..119. Opt-in REVIVED_AIM_TASK=1 for A91. Test DLLs on the PC: revived-0.0.49-a92grey / grey2 / grey3 (sha256 474e471b…9c06, 8a8fff8c…5b4e, 04935de9…51f9). Write-up: docs/findings/a92-grey-areas.md. Left open: paint (A86, preset route), bullet-owner relationship test, clean ped-density run on the boat save, seeing the aim pose (A93).
- Overlap WARNING at status time was with agent-a-2 (dedicated.rs): the tester said in chat A-2 is off and Agent A takes over its work, so I went on.
- 2026-12-07T18:09:35Z (agent-a): natdis tool + 11 runner jobs: aim task found (opt-in REVIVED_AIM_TASK), density natives explained, paint narrowed (still open, A86), natives listed for police/melee/vehicle state/seats; docs/findings/a92-grey-areas.md

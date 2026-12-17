title: A112 NPC reader and activity sync: task lists, scenarios, phone, gait on the wire (code tag A109)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T02:25:13Z

## Details
Requested by the tester 2026-12-07: NPC copies don't mimic the host (groups, phones), bad desync. pedscan tool, PedAct in ped rot[0..1], scenario mimic, 10 Hz/60 per player. Paths: client/src/game/dedicated.rs cmd.rs, server/src/ambient.rs, docs/protocol.md

## Notes

## Notes
- 2026-12-08 (Agent A): done in 0.0.57, measured in c93-37..41 (docs/findings/a112-npc-reader.md, a93-viewer-tests.md). Open follow-ups: item in hand (task 354), A115 (outfit presets).

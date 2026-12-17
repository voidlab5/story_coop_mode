title: A110 NPC death on every screen (Event::AmbientKill)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-08T03:47:07Z

## Details
Requested by the tester 2026-12-07: an NPC killed on one screen must die on all. Copy dies -> AmbientKill{key} -> host kills its ped -> DEAD flag to all. Check: killcopy on game 2, host kills_applied > 0.

## Notes

## Notes
- 2026-12-08 (Agent A): done in 0.0.57, measured in c93-37..41 (docs/findings/a112-npc-reader.md, a93-viewer-tests.md). Open follow-ups: item in hand (task 354), A115 (outfit presets).
- 2026-12-08T03:47:07Z (agent-a): AmbientKill{key,how}: kills and knock-outs both ways, forced death for downed NPCs; c93-39: 4 sent, 4 applied

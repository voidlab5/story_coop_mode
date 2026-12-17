title: A72 Findings: PS5 mod menu cross-reference (natives, clone ped, locations)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-06T15:53:19Z

## Details
Requested by tester (ChoccyMilk, chat 2026-12-06): static analysis of the Americas PS5 Menu (XeMo, PS5 01.002.001 = same patch as the Xbox v1.0.2.1 dump). Write up what carries over to ReVIved: native hash table, native-call technique, ped clone, struct offsets, teleport coords. Done when docs/findings/a72-ps5-menu.md and tools/ps5menu/ are pushed.

## Notes
- 2026-12-06T15:53Z (agent-a): findings/a72-ps5-menu.md and tools/ps5menu/ pushed. These are static analysis only. The Xbox-exe
  scan for the native hashes has not run yet: the PC folder for the dump wasn't granted in that chat. That scan is
  the next step for A68/A70 (see findings §Next).
- 2026-12-06T15:53:19Z (agent-a): PS5 menu analysed: findings/a72-ps5-menu.md + tools/ps5menu/ (native table, clone ped, locations); Xbox hash scan is the next step
- 2026-12-06T18:34Z (agent-a): A76 answers the open scan question: 785/816 ScriptHookVI natives (Xbox build) are in the PS5 table, so the hashes are shared.

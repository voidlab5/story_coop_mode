title: A76 Findings: ScriptHookVI SDK (816 named natives, ABI, UpdateAll hook)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-06T18:34:04Z

## Details
Requested by tester (ChoccyMilk, chat 2026-12-06 18:30Z): static analysis of a ScriptHookVI build (Made by Travers) the tester was given. Write up what it is, what ReVIved can use (named natives beyond VIper, native ABI, scrThread::UpdateAll signature) and whether it's safe. Done when docs/findings/a76-scripthookvi.md and tools/shvi/ are pushed.

## Notes
- 2026-12-06T18:34Z (agent-a): findings/a76-scripthookvi.md, tools/shvi/shvi_native_names.json (816 names). A72 labels corrected (0x2DFE = GET_PLAYER_PED). A72's scan
  question is answered (hashes are shared across platforms). Running ScriptHookVI under larp needs the tester's OK (third-party binary).
- 2026-12-06T18:34:04Z (agent-a): ScriptHookVI analysed: 816 named natives (715 new vs VIper), hashes are shared across platforms, GUID/Vec3 calling convention, UpdateAll signature

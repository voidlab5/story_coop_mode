title: A107 Crash: null read at 0x50B42E7 while bodies are rebuilt (seen at load in c93-23 and 10 s after the host's death in c93-31)
status: open
owner:
created_by: agent-a
updated: 2026-12-08T01:26:12Z

## Details
Lead task. Both times the status line showed bodies just removed and created again (created=4/5, removed=2/3, dressed=0). The site reads through a null table pointer ([r14+8] + index*8). Suspect: dressing or arming a body that the world has not finished setting up. To do: find the function (natdis), then hold dress/arm until the body has been in the world for some frames.

## Notes

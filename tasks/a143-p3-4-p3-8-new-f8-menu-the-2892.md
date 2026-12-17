title: A143 (P3.4-P3.8) New F8 menu: the tester's redesign replaces the old one
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-10T03:51:06Z

## Details
Requested by the tester 2026-12-09: integrate the 'ReVIvedMP in-game menu' design canvas; it replaces the F8 menu. Plan, every feature and its status: docs/F8-MENU.md. Step 1 (0.0.91): MenuPanel in Main.hx + menu tree in menu.rs with every built row and the no-research rows; the old menu behind REVIVED_MENU=classic until tested. Research items get their own tasks.

## Notes
- 2026-12-10 Agent A: 0.0.91 built (commit 4157009 + this one). c93-127-dry: the panel draws in game, pages open and go
  back, Settings > Theme switched to Slate, Self > Armor filled (100), Run speed slider 1.2x/1.4x applied, vehicle
  search filters (226 cars read). Typing also moves the player (A144). Next: noclip, speedometer, then the research
  tasks A144-A148 in priority order (keys first). Tester ZIP 0.0.91 on the PC (sha 60a7da09...f90).

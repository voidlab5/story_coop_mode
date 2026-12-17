title: A91 Discover an aim task (aim pose for remote bodies)
status: open
owner: 
created_by: agent-a
updated: 2026-12-08T00:46:29Z

## Details
Tester (2026-12-07, watching the gunner): the body doesn't aim, it just walks with the gun. A78 now turns the body to its shot/aim heading and fires bullets from its hand, but there is no aim pose: neither the ScriptHookVI SDK nor VIper names an aim task, and GTA V's hashes (TASK_AIM_GUN_AT_COORD 0x6671F3EEC681BDA1, TASK_SHOOT_AT_COORD, TASK_AIM_GUN_SCRIPTED, TASK_PLAY_ANIM ...) are not in the GTA VI table. Plan: static RE in the dump around VIper's TASK_COMBAT_PED / SET_PED_SHOOTS_AT_COORD handlers (task constructors near them), or find an aim clip for the SDK's TASK_PLAY_ANIM (upper-body). Test: gunner bot with AIMING (B112) shows the pose in screenshots.

## Notes

HANDOFF 2026-12-08T00:46:29Z (Agent A-2)
- Done: Boat-save probe completed both task calls (21:32Z progress entry). Agent A's c93-14 supplies visual evidence, and A105 continued the aim implementation in 1908e03 and 519d21c.
- Half-done: Live confirmation of sustained standing aim and the dedicated.rs aim-task behavior on the latest build remains with A105/A107.
- Decided (and why): Release A91 because this cloud session cannot reach the tester PC.
- Dead ends: The first scene interrupted the probe. Task-call completion alone does not verify the rendered pose.
- Next 3 steps: 1) Read A105/A107 and the latest viewer results. 2) Reuse their evidence or have Agent A run the outstanding standing-aim check. 3) Record sustained aim and release-to-idle results here before closing A91.
- How to check it: Compare the viewer's standing aim and return to idle with paired aim-task readback from the boat-save run.
- Don't touch: Agent A's active aim implementation or existing tester PC builds from this cloud handoff.

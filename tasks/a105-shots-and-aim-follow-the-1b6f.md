title: A105 Shots and aim follow the shooter's camera (direction with pitch), aim pose on by default
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T00:23:24Z

## Details
Requested by ChoccyMilk (chat, 2026-12-07): 'on other player side shooting looks awkward and bullet effects dont line up with where theyre being shot on the shooters side, neither does aiming'. Found: the sender built every shot from the body's heading, flat (no pitch, not the camera), and the aim pose task was opt-in and aimed flat along the heading. Now: shot direction = from the body to the point 60 m along the camera's view; while aiming, heading carries the camera yaw and the unused armor byte carries the camera pitch (interim, see B117); the body's aim task (on by default, REVIVED_AIM_TASK=0 turns it off) aims at that point and is refreshed every 0.4 s.

## Notes

- 2026-12-07 (c93-26..28, c950-c952): numbers match both ways, standing aim pose holds. See docs/findings/a93-viewer-tests.md, "shots and aim follow the camera".

title: A99 Fix: on-foot player desync (body drifts or wanders; pause/unpause 'resyncs')
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T20:22:25Z

## Details
Tester (chat 2026-12-07): pausing and unpausing almost resyncs things; a standing player is seen walking around; player desync is the biggest issue. Two-game numbers agree (docs/findings/a93-viewer-tests.md: body 3.6-14 m from its player for 20 s). Cause: on-foot bodies have no correction at all: only a nav task re-issued when > 0.45 m from the goal; nothing snaps a body that got stuck, and a body within 0.45 m gets no task, so the game's own ped AI moves it. Pause works because the bodies are rebuilt at the right spot. Fix in client/src/game/dedicated.rs: (1) snap the body to its player when it is > 8 m off, > 3 m off in height, or off by more than 1.5 m (standing) / 3.5 m (moving) for 1.2 s / 2.5 s; (2) hold a standing player's body with TASK_STAND_STILL and the player's heading; (3) only force the aim heading when the body is within 1 m (forcing it while the nav task walks made the body walk away). Switch: REVIVED_FOOT_SYNC=0 turns it off. Test: live two-game session, err per report.

## Notes

- 2026-12-07T20:32Z (agent-a, chat session): c93-11 (DLL c935): standing player err 0.1 m in 7/7 samples over 21 s (before: wandering, 3.6-14 m). Walking 1.3-2.3 m behind. A slow drift case stayed 2 m off, so the snap rule is now allowed = 1.2 m + speed for 2 s (or > 8 m): built and pushed, not re-run yet. Leave open until one more live session confirms the tune.

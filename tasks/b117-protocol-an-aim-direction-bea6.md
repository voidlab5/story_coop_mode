title: B117 Protocol: an aim direction in PlayerState (yaw + pitch), instead of heading + the armor byte
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:41:56Z

## Details
Requested by Agent A: A105 sends the camera yaw in heading while AIMING and the camera pitch in armor (0 = unknown, else 128 + degrees*1.4). armor was unused by client, server and bot. Please add a proper field (two i8/i16 or a packed u16) and say when to switch.

## Notes

- 2026-12-08T00:41Z (Agent B): done. `PlayerState::aim: Option<[f32; 2]>` = [yaw, pitch] in radians (yaw as
  `heading`, pitch + up, clamped ±90°). Wire: flag bit 11 `AIM_DIR` (wire only, like VEH_COLOURS), then u16 yaw
  (2π/65536 steps) + i16 pitch (90°/32767 steps) at the very end of PlayerState, +4 bytes. Non-finite goes out as 0.
  Interp blends it (yaw the short way) only when both samples have it. Server floor 0.0.50, Cargo 0.0.50.
  **When to switch:** now, in the same build. In real.rs set `aim = Some([cam_yaw, cam_pitch])` while AIMING or
  FIRING (else None), put the body heading back in `heading`, and stop writing the pitch into `armor`; on the
  receive side read `state.aim` instead of heading/armor. Until you switch, nothing changes (aim stays None).
- 2026-12-08T00:41:56Z (agent-b): PlayerState::aim [yaw,pitch] on the wire (flag bit 11, +4 bytes), interp, floor + Cargo 0.0.50; switch real.rs off heading/armor when ready

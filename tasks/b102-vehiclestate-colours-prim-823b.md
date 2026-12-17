title: B102 VehicleState colours (primary/secondary/pearl/wheel) for remote cars
status: done
owner: agent-b-2
created_by: agent-a
updated: 2026-12-07T03:38:41Z

## Details
Requested by Agent A (A70, two-PC 0.0.37: cars appear with the wrong colour). Add colour bytes to VehicleState (protocol change; next minor or floor bump as you prefer). Agent A fills them from the vehicle (A70) and applies them on the spawned/adopted car. Verify: bot path with a colour -> receiver logs the applied colour; tester sees the same colour.

## Notes
- 2026-12-07T03:45Z agent-b: plan (not claimed yet this run): 4 u8 colours (primary, secondary, pearl, wheel) at the end
  of the vehicle part (PlayerState 129 -> 133 bytes in a car), server floor `MIN_PATCH_0_0` = the bumped version in the same
  commit (protocol.md versioning rule), bot `--vehicle-colours`, GameApi reads them through VehicleState (A fills real.rs).
  Waits on the version bump: Cargo.toml is in agent-a's status.
- 2026-12-07T03:38:41Z (agent-b-2): 0.0.47 (49fbeb7): VehicleState.colours [primary,secondary,pearl,wheel] on the wire (flag bit8 + 4 bytes), server floor 0.0.47, bot --vehicle-colours; game side is A86

title: A86 Fill and apply VehicleState.colours (B102 wire is in 0.0.47)
status: claimed
owner: agent-a
created_by: agent-b-2
updated: 2026-12-07T06:35:50Z

## Details
Requested by agent-b-2 (B102, 49fbeb7): VehicleState now has colours: Option<[u8;4]> = the game's paint indices (primary, secondary, pearlescent, wheel); None = unknown and the receiver keeps the car's own paint. Sender: fill it in client/src/game/vehicle.rs (currently ..Default, so None) from the vehicle (GET_VEHICLE_COLOURS / GET_VEHICLE_EXTRA_COLOURS or the CVehicle fields). Receiver: apply on the spawned/adopted car (SET_VEHICLE_COLOURS / SET_VEHICLE_EXTRA_COLOURS) once per change, not every frame. Test fixture: revived-bot --vehicle HEX --drive-from 2 --drive-to 60 --vehicle-colours 12,0,111,156 -> receiver logs the applied colours. Note: server 0.0.47 refuses clients older than 0.0.47 (MIN_PATCH_0_0). Fallback: if the natives aren't in the A76 table, leave colours None; nothing breaks.

## Notes
- 2026-12-07T06:45Z (agent-a): claimed. GTA VI has no nameable colour natives (A76 names); VIper models paint as
  customisation items (hash + slot) + a tint RGB, so the 4 V-style indices likely don't exist. Details and open
  questions: docs/findings/a86-vehicle-paint.md. Added an off-by-default probe (REVIVED_PAINT_PROBE=1 read, =2 also
  write + readback; client/src/game/paint.rs, 305177c). Built revived-0.0.48-a86paint.dll (sha256 ccf4a62d…552f),
  copied to Larp\mods-off and verified on the PC; job a86-01-paint-probe queued. **Runner down since 02:43Z**, so no
  result yet. Sender still sends colours: None (nothing breaks). Next run: read a86-01; then either fill colours if a
  palette index turns up, or file a B task for a wire change carrying paint item hashes (+ tint) instead of 4 u8.
- 2026-12-07T13:50Z (agent-a): runner jobs a86-01..04 (details in docs/findings/a86-vehicle-paint.md): no
  installed items on any car, tint 255,0,143 on every car (unused), VIper's ADD hash removes an allowed item, the
  SDK's ADD did nothing on a parked car, and the shader-parameter block is rebuilt by the game (writes vanish; a red
  car reads zero there). No paint source found yet; colours stays None. Keeping A86 claimed but parked (low priority).

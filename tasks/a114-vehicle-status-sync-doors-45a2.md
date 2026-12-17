title: A114 Vehicle status sync: doors open/broken, paint, modifications (presets), tyres, windows, lights, siren
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T05:02:41Z

## Details
Requested by the tester 2026-12-07. Natives present in 1.0.2.1: IS_VEHICLE_DOOR_FULLY_OPEN, _IS_VEHICLE_DOOR_BROKEN, SET_VEHICLE_DOOR_OPEN/SHUT, GET_VEHICLE_COLOURS, _GET_POSSIBLE_PRESETS_FOR_VEHICLE, _APPLY_VEHICLE_PRESET_BY_HASH, SET_VEHICLE_MOD_KIT, IS_VEHICLE_TYRE_BURST, IS_VEHICLE_WINDOW_INTACT, IS_VEHICLE_SIREN_ON. Colours are on the wire already (B102, A86 open). Not started.

## Notes

- 2026-12-07 (Agent A), c93-45 / 0.0.62: door open/shut sync measured working for ambient vehicles (host key
  008c: 01 -> 05 -> 00 on the copy). Health scale was wrong in 0.0.61 (0..1 in the title, not 0..1000): every
  copy was set to health 0, the tester saw all cars smashed on the client. Fixed in 0.0.62, floor 62. Open:
  SET_VEHICLE_DOOR_BROKEN has no effect (read stays 00), windows on one copy read all gone, paint and mods,
  visible deformation (no native). Details: docs/findings/a93-viewer-tests.md "c93-45".

- 2026-12-07 night (Agent A), 0.0.63: **variant, paint and customisation are synced.** A vehicle's look is the
  list of items fitted to it (appearance component from fn 0x4E68150: count +0x304, pointers +0x308, hash at
  item +0x20; preset hash at +0x2E4, 0 on the title's own traffic). Event 19 VehicleLook carries the list
  (host's vehicles to followers, kept on the server for later followers; a player's own car to everyone);
  the receiver adds and removes items with natives 0xF8D9720AB9633C40 / 0xBAF45734DD937C4E. c93-49: 52/52 and
  48/48 copies with exactly the host's parts. Open: SET_VEHICLE_DOOR_BROKEN does nothing; dents (no native);
  not looked at by a human yet.

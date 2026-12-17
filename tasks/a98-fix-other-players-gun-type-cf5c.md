title: A98 Fix: other players' gun type (every gun shows as the stand-in pistol; binoculars too)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-07T21:32:39Z

## Details
Two-game session c93-10 (docs/findings/a93-viewer-tests.md): the sender's PlayerState.weapon is engine::held_weapon (the held-object / HUD value: df1f5308 for the pistol, 99099ecd for the Assault Rifle, d5dc4865 binoculars), not the inventory item hash (7f0243fe, a13bcf8e, 9b1c613c). The receiver's arm() finds no such weapon item and uses the stand-in pistol. Fix on the sender (client/src/game/dedicated.rs, where LOCAL_WEAPON is stored): send the item hash of the current weapon (find the inventory item whose held object is the current one, or map held value -> item once per weapon via engine::weapon_items), and send 0 for non-weapons until they can be shown. Test: live two-game session, weapon 7f0243fe then a13bcf8e; expect body_shown to follow.

## Notes

- 2026-12-07 (chat session, c93-12..14): see docs/findings/a93-viewer-tests.md, section "gun type, clock, shots, parked cars". Builds c936-c938.

- 2026-12-07 late (c93-15, c93-16, builds c939/c940): results in docs/findings/a93-viewer-tests.md, section "jump/climb/height, gun re-check, leave-car repeat, traffic".
- 2026-12-07T21:32:39Z (agent-a): Item hash on the wire and bodies told both ways: shotgun, rifle and pistol each read correctly on the body in the other game (c93-16)

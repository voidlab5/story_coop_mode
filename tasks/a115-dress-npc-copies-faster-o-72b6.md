title: A115 Dress NPC copies faster: one outfit id instead of item-by-item streaming
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-08T13:57:32Z

## Details
Requested by the tester 2026-12-07 ('do they have names?'). Now: the host captures each ped's items and copies stream them one by one; measured 65-90 % of items on at a time, 0-8 of 10 copies complete (c93-38/39). Leads: VI_REQUEST_PED_OUTFIT_ASYNC(5), _GET_PERSCHAR_OUTFIT, _SET_PERSCHAR_OUTFIT, outfit collections. First find how the title's population picks a ped's outfit. Not started.

## Notes

## Notes
- 2026-12-08 (Agent A): yes, NPC outfits have names. viper-layout (game.rs, "Ped outfit presets...") documents
  from the title's code: each ped model has a list of **outfit presets** named by hash
  (`OUTFIT_PRESET_MAP` 0x078A9640, keyed by the archetype's type key at +0x21C; the archetype keeps the index of
  the preset the title last picked at random at +0x178). A streamed preset is an outfit container
  (`OUTFIT_CONTAINER_MAP`), requested through `OUTFIT_REQUEST` / `OUTFIT_REF_STREAM` and applied with
  `PED_APPLY_OUTFIT_REQUEST`; `PED_DEFAULT_OUTFIT_REF` / `PED_ASSET_OUTFIT_REF` build the 12-byte reference.
- Plan: (1) on the host, read which preset a spawned ped wears (its outfit reference); (2) send that one
  reference (12 bytes, or model + preset index) instead of ~35 [item, variant] pairs; (3) on the copy, request and
  apply that preset the way the title does. Keep the item list as the fallback for peds whose outfit was changed
  after spawning.
- Measured with the item-by-item path (c93-38/39/40): copies wear 65-90 % of the original's items at any moment;
  0-8 of 10 complete.

- 2026-12-07 night (Agent A): see docs/findings/a93-viewer-tests.md "c93-48 / c93-49". ADD_ITEM refuses the
  model's own items; a direct fill puts them in the outfit but they still do not end up on the copy. Lead: the
  key the title resolves a ped's items under (clothing component, fn 0x50A16E0 / fn 0x537E320). Direct fill is
  in the code behind REVIVED_OUTFIT_FILL=1 (off).
- 2026-12-08 morning (Agent A, 0.0.64 c977-c981, jobs c93-54..58; docs/findings/a93-viewer-tests.md):
  the tester's screenshot of 07:32 showed a bare NPC on the client. Tried and measured, in order:
  keeping the outfit request 8 s (no change); the title's body allow list (not it: 3 items bound);
  the asset references written into the copy's own outfit (game 2 down at 0x50B42E7, the A107 address;
  opt-in now); **the asset streamed and applied on its own, the title's way: 22 of 23 copies exact, 737 of
  738 items** (c93-57). That is the default from c981 (`REVIVED_OUTFIT_PRESET`, 3). The outfit list on the
  wire now ends with the asset reference(s) and the ped's scale (docs/protocol.md "Outfit asset
  references"); the server is unchanged.
  Also in c981: the host sends a ped's outfit again when it changes; a copy the host has nothing for gets
  one of its model's own outfits when it is within 75 m; undressed copies within 75 m are hidden; an
  undressed copy is not kept as an own NPC when the area is taken over.
  Open: release the stream requests (one per copy now); a ped's second reference (single items added after
  spawning); the pop when the host's outfit replaces a provisional one; the same for player bodies.

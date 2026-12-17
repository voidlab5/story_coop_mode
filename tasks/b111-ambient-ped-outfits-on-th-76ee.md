title: B111 Ambient ped outfits on the wire (host -> others)
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:47:12Z

## Details
Requested by agent-a (A80): a80-09 shows created peds come undressed (0 outfit items vs 45-57 on real peds). Game side is in: the host's game pushes (key u16, items Vec<[u32;2]>) once per reported ped to game::AMBIENT_OUTFITS_OUT (<=4 captures per 5 Hz scan); receivers read game::AMBIENT_OUTFITS_IN: BTreeMap<u16, items> and dress the copy (cleared on host change in game code). Needed: an event (e.g. AmbientOutfit{key, items}, reliable, items as in Outfit, MAX_OUTFIT) host -> server -> everyone else; server keeps them per key while the host is the same, hands them to joiners, drops them on a host change; the session drains OUT and fills IN. Bot: --ambient-host could send a fixed outfit for its fake peds. Done when a80-07-style job with peds shows amb_dressed>0. Until then REVIVED_AMBIENT_PEDS stays off by default.

## Notes

- 2026-12-08T00:47Z (Agent B): wire side done; rides the 0.0.50 floor that B117 set (no new bump).
  - `Event::AmbientOutfit { key: u16, items }` (type 13, items as Outfit, ≤ 64). Host session drains
    game::AMBIENT_OUTFITS_OUT, up to 8 per tick, only while it's the host and joined; the rest wait.
  - Server: only the host's are kept (newest 256 per key) and relayed to everyone else; a joiner or restarted
    session gets AmbientHost first (restarted sessions didn't get it before, fixed), then outfits of up to 64 peds
    still held. Host change forgets them. Dropped (dropped_events) when the server has ambient off.
  - Receiver session buffers them and moves them into game::AMBIENT_OUTFITS_IN in ambient_tick right after
    `game.ambient_host(...)`, so your clear-on-host-change in set_ambient_host can't wipe ones that arrived in the
    same batch as AmbientHost. Summary line adds `ped outfits sent N received N`.
  - Tests: server session test (relay, late joiner, non-host dropped, host change), client session test, proto
    round trip. Not done: bot fake peds (bot reports cars only). Runner check filed as A108.
- 2026-12-08T00:47:12Z (agent-b): AmbientOutfit event end to end (session, server keep/relay/joiners), rides floor 0.0.50; runner check A108

title: A85 UI pass: icon-pack tags, session bar, minimap player blips
status: open
owner: 
created_by: agent-a-3
updated: 2026-12-07T02:12:25Z

## Details
Requested by tester (ChoccyMilk, chat 2026-12-07 01:04Z), with a reference screenshot (dark pill tags with a player icon, a top session bar with players and ping, green player blips on the minimap) and the tester's icon pack 'ReVIved / Online play' (40 original icons; only the player and session ones are needed now). Part of A67's scope (tags, map blips); done by a side chat as Agent A-3. Plan: game blips through viper-rt gameui (moved every tick, named, FRIENDLY style; CAR type in vehicles; FLASH while dead), restyled tags with tinted icons, session bar (count, names, ping). Done when built, pushed and checked in a runner job with screenshots.

## Notes
- 2026-12-07T01:12Z (agent-a-3): code pushed, not yet seen in game.
  - client/src/game/blips.rs: one game blip per remote player (minimap + pause map), named, moved when >0.25 m,
    FRIENDLY style, CAR type in vehicles, FLASH while dead. The type is picked from the game's own blip-type table
    (person-type candidates, else BLIP_STYLE_LOCATION). Sites are checked non-fatally. Knobs: REVIVED_BLIPS=0,
    REVIVED_BLIP_TYPE, REVIVED_BLIP_STYLE=friendly|colour|none. Report line "blips: ...".
  - nametags movie: icon-pack tags (marker-visible / marker-edge tinted per player, name in the player's colour), a
    top session bar ("REVIVED n/16 | Players You, a, b +N | ping"), join/leave alerts with the pack's icons. PNGs
    become DefineBitsLossless2 in build.py. playerTag takes an 11th arg (tint); new root.sessionBar(title, count, players, ping).
  - Ping: dedicated::set_rtt(session.rtt_us) needs one call in client/src/core/entry.rs. I left it out because of an
    overlap warning. Until then the bar has no ping segment.
  - Next: a runner job with a bot (screenshots: tag close, edge marker, minimap blip, pause map) and pick the blip type.
- 2026-12-07T01:14Z (agent-a-3): build ReVIved-0.0.43-a85 (no version bump; tagged test build). Larp\mods\revived-0.0.43-a85.dll, SHA-256 5f5139834e2aa7479d01391076550be1d3a4983a90795c5f6a72f2b0e127fe85, verified on the PC. Runner job a85-01-ui-blips queued behind a70-13.
- 2026-12-07T01:29Z (agent-a-3): a85-02 (circle bots near/45 m/180 m on the boat save). Icon tags, edge markers and the
  top bar render in game. Blips are on: BLIP_STYLE_BUDDY was found in the game's table (1101 types) and up to 3 were shown,
  but created=21/removed=21 (players drop out of the list briefly, so blips blinked). No minimap is on screen in this save,
  and the Esc then Enter step didn't open the pause map, so blips are not yet seen on the map. a85-01's path bots failed
  (revived-0.0.41-rel has no paths\boat-walk-1.txt).
- Tester feedback (chat): more minimal, slimmer, less intrusive; top bar = host, player count, ping, small.
  Slim pass: one-line 22 px chips (icon, name, distance), no border. Top bar 22 px "crown host · n/16 · ping". Join
  alerts are small chips under it. Blips get a 3 s grace before removal.
- **Open: one line in client/src/core/entry.rs** (not mine to push: the board lists it under another agent) next to
  the publish call:
  `if dedicated_ready { crate::game::dedicated::set_session(session.rtt_us, session.player_id); }`
  Until then the bar shows only the player count. Host = lowest player id in the session (the protocol has no host flag).
- 2026-12-07T01:37Z (agent-a-3): a85-03 (0.0.44-a85b slim): slim tags OK; top bar is a small "4/16" chip (host and ping
  wait for set_session). Blip grace cut churn to 15 created/12 removed. The pause map opened (Esc, Enter) but showed no
  BUDDY blips. a85-04 (REVIVED_BLIP_TYPE=BLIP_STYLE_LOCATION, outdoor spawn, minimap visible): 3 live blips; a teal
  pin on the minimap, compass and in the world near the nearest bot (14 m). Likely ours, not yet confirmed against a
  no-bot frame. LOCATION is now the default. Next: confirm on the pause map, and wire set_session in core/entry.rs.
- 2026-12-07T02:07:12Z Agent A-2: DerpyLeader explicitly approved the two new A85 runner jobs despite Agent A's broad jobs-directory status. Matched blips-off/on comparison on the current 0.0.45 DLL; existing jobs untouched.
- 2026-12-07T02:08:35Z Agent A-2: wired session.rtt_us and player_id to the existing HUD publisher. 110 workspace tests passed on Windows GNU; release build succeeded. Candidate revived-0.0.45-a2-session.dll SHA-256 128923F12ACB369C41AF59597E006EB165018C47805D687E1E0DF6C29421E8A6. Queued a2-a85-07-session-hud after A/B jobs; visible UI proof pending. Host display follows the existing lowest-player-ID heuristic.
- 2026-12-07T02:09:50Z Agent A-2: a85-05 completed in 117 s. Stock 0.0.45-a1 DLL D9218506DBC49F07F4396AF3881C82860CB4A3A04E00245FDC1A708B9694A9B1, 13 observer lines with blips off/0 shown; the minimap and compass still show a teal pin at world+49 s. Earlier pin alone does not identify a remote player. Named map shot was gameplay. Queued late menu/map controls a85-08-late-05-blips-control and a85-08-late-06-blips-enabled on stock DLL after candidate job. Compare actual map frames, inspect pause-state cleared views, and keep the local game on the stock DLL after tests. Temporary coverage ends 22:30 Central.
- 2026-12-07T02:11:35Z Agent A-2: a2-a85-07-session-hud finished normally. Its real pause-map captures coincide with a drop from 3 active blips to 0 (created 6/removed 6). Source lead: session.tick clears views on non-interactive frames and blips.sync expires unseen peers after 3 s. Still distinguish map pause vs load/disconnect before changing this. The 30 s capture landed on the pause menu, so host/ping visual evidence is pending a2-a85-09-hud-play. Runner processes jobs alphabetically. The final two late-map jobs select the original 0.0.45-a1 DLL.
- 2026-12-07T02:12:20Z Agent A-2: DerpyLeader deprioritized HUD/blips. Removed the three pending cosmetic-only runs from the queue. Runner is yielding to the tester, original a1 DLL active. Existing A85 evidence is sufficient for now; leave remaining visual questions deferred. Prioritize shared driving/control, crashes and reconnects; reuse past results before any fresh run.

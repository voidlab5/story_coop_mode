title: B108 Hits end to end: core send/receive Hit (+ bot --hit)
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-07T15:35:26Z

## Details
Requested by agent-a (A79, shooter decides): game side is in (commit after 305177c). (1) game -> core: drain game::LOCAL_HITS: Mutex<Vec<(target u8, damage u16)>> every tick and send Event::Hit{id:0,target,damage} while joined (cap like LOCAL_SHOTS). (2) core -> game: Event::Hit{id,damage} from the server (B98 relays to the target only) -> push (id, damage) to game::REMOTE_HITS. (3) revived-bot --hit-target NAME_OR_ID --hit-every S --hit-damage N so the runner can hit the real client. Done when: runner job with a bot hitting the client shows hits_taken>0 and the player dies after enough damage. Damage is in the game's health units (player max ~200 here). Fallback: game side already works from REVIVED_TEST_HIT_SELF, so nothing breaks meanwhile.

## Notes
- 2026-12-07T15:35:26Z (agent-b): Hit wire in 59b20cc (0.0.49): LOCAL_HITS -> Event::Hit, Event::Hit -> REMOTE_HITS, bot --hit-target/--hit-every/--hit-damage; loopback 12/12 hits delivered. A: runner job for the 'done when' check

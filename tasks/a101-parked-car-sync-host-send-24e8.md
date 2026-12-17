title: A101 Parked-car sync: host sends its nearest parked cars, others match, make or clear theirs
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T20:50:10Z

## Details
Requested by ChoccyMilk (chat, 2026-12-07): parked car/traffic sync. c93-12 (two real games, same save, 5 m apart): parked cars are NOT the same on both PCs (different models and spots within 30 m), so the A80 rule 'parked: the same on every PC' is wrong and is what puts a player's car on top of another car (A95). Part of A80 ambient (REVIVED_AMBIENT=1 + server --ambient); REVIVED_AMBIENT_PARKED=0 turns it off. Host: parked cars within 90 m of a player go out after traffic, flag bit 6. Receiver: same model within 2.5 m = use ours, else create; clear our own parked cars the host lacks inside the covered radius; never the cars the local player has used.

## Notes

- 2026-12-07 (chat session, c93-12..14): see docs/findings/a93-viewer-tests.md, section "gun type, clock, shots, parked cars". Builds c936-c938.

- 2026-12-07 late (c93-15, c93-16, builds c939/c940): results in docs/findings/a93-viewer-tests.md, section "jump/climb/height, gun re-check, leave-car repeat, traffic".

- 2026-12-07 night (c93-18..25): rotation covers 90 m (44/58 after 1 min); traffic copies stop the other game at a busy road after 10-30 s, cause narrowed but open. See docs/findings/a93-viewer-tests.md, "the busy-road stop, narrowed".

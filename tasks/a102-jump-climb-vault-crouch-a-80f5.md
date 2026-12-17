title: A102 Jump, climb/vault, crouch and standing on things: seen by the other player
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T21:14:56Z

## Details
Requested by ChoccyMilk (chat, 2026-12-07): 'jumping crouching vaulting not synced so if i jump on top of other players car they dont see it'. Sender: flags JUMPING (bit 5), and locally bit 9 CLIMBING (climb or vault), bit 10 CROUCHING until the protocol names them (ask in B116). Receiver: TASK_JUMP / TASK_CLIMB on the body when the flag rises, TASK_DUCK while crouched and still, and a height rule: body more than 0.45 m above/below its player for 0.4 s (not mid-jump) is put at the player's spot; twice in 2 s = pinned there while the player stands (standing on a car or roof).

## Notes

- 2026-12-07 late (c93-15, c93-16, builds c939/c940): results in docs/findings/a93-viewer-tests.md, section "jump/climb/height, gun re-check, leave-car repeat, traffic".

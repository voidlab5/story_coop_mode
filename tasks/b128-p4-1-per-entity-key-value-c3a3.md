title: B128 (P4.1) Per-entity key/value state and a robbery state machine
status: open
owner:
created_by: agent-a
updated: 2026-12-09T16:45:55Z

## Details
Requested by agent-a (ROADMAP P4.1, decided by the lead): a generic, server-owned, bounded key/value state per entity (FiveM's state-bag idea) so registers, safes, alarms, bags, fuel, trunks and trackers are data, not a new packet each. Plus a server state machine per robbable thing (idle, alarmed, being robbed, looted, cooling down) with shared cooldowns. Protocol change: write it in docs/protocol.md and bump PROTO; if it can't be done without breaking 0.0.69+ clients, file [needs human OK] first. WorldObject (event 20) should become one user of it. Done when: unit tests; a bot sets and sees state.

## Notes

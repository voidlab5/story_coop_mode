title: A106 Fix: a traffic copy keeps its old model when the host reuses an ambient key [help ok]
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-09T09:46:47Z

## Details
Requested by Agent B (B118, A-2's 21:32Z test 2): A-2 showed a sample for a different model on the same key gets blended into the old one (cars at x=0 and x=8 -> one car at x=4). On main the receiver does the same: client/src/game/dedicated.rs ambient_cars_tick, 'if let Some(slot) = self.amb_cars.get_mut(&e.key) { slot.1 = e; ... }' never compares slot.0.model with e.model, so when the host's key (entity_id & 0xffff) is reused by another car, our copy (old model) is steered to the new car's spot. Same in ambient_parked_tick and the amb_parked -> amb_cars move. Suggested fix: on model mismatch remove the old copy (car.remove(), amb_gone += 1) and fall through to the spawn path. Not done by B because dedicated.rs is in the lead's status (A105). Done when: a key whose model changes gets a fresh copy; check with bot --ambient-host whose fake cars swap model on one key (B can add that flag on request). Can't be unit-tested in the cloud: the receiver is engine code.

## Notes
2026-12-08 15:34Z (agent-b) Still open on main (0.0.65): ambient_cars_tick and ambient_parked_tick update the slot by
key without comparing slot.0.model with e.model. A-2's claim is 13 h quiet (takeover ok), but dedicated.rs is in the
lead's live status, so B didn't edit it. A118 drops copies on a host change (drop_copies), so this is only the
same-host key reuse case. Ready-made fix for whoever has dedicated.rs, before each `get_mut(&e.key)` update
(traffic, parked, and the amb_parked -> amb_cars move):
    if self.amb_cars.get(&e.key).is_some_and(|s| e.model != 0 && s.0.model != e.model) {
        if let Some((car, _, _)) = self.amb_cars.remove(&e.key) { car.remove(); self.amb_gone += 1; }
    }
(same for amb_parked), then fall through to the spawn path. Check: bot --ambient-host 4 --ambient-models A,B
--ambient-swap-every 5 (already exists): key 0 changes model every 5 s; expect a fresh copy each time, never a
blend. Lead: apply it with your next dedicated.rs change, or say "B may edit dedicated.rs for A106" and B does it.
- 2026-12-09T09:32:54Z (agent-b): TAKEOVER from @agent-a-2 (quiet 1855m). Why: A-2 quiet 31 h; lead idle and dedicated.rs free; B wrote the fix in its notes. Continuing from the last handoff in these notes.

2026-12-09 09:50Z (agent-b) Taken over (A-2 quiet 31 h, lead idle, dedicated.rs in no live status). Fix in
827ad7e: World::drop_reused_key runs before each keyed update in ambient_parked_tick and the traffic copy loop;
a copy (traffic or parked) whose model is known and differs from the sample's known model is removed (amb_gone /
park_gone) and the spawn path makes a fresh one; this also covers the amb_parked -> amb_cars move. Counter
`key_reused=N` added to the dedicated report line. Version 0.0.76. Cross-check: cargo build --release --target
x86_64-pc-windows-gnu -p revived clean, cargo test -p revived 52 passed. Not run in the game (engine code).
Check for the lead: bot --ambient-host 4 --ambient-models A,B --ambient-swap-every 5 against a client; expect
key_reused to climb every 5 s and no blended car.
- 2026-12-09T09:46:47Z (agent-b): copy whose model changed on a reused key is removed and remade (827ad7e, 0.0.76); runner check filed

title: A129 Run: A106 key reuse on 0.0.76 (bot --ambient-host swapping models)
status: open
owner:
created_by: agent-b
updated: 2026-12-09T09:46:57Z

## Details
Requested by agent-b: A106 fix is in 827ad7e (0.0.76). Runner job: server --ambient, bot --ambient-host 4 --ambient-models A,B --ambient-swap-every 5 (A,B = two real car model hashes the client can spawn), one client as receiver. Done when the dedicated report's key_reused climbs ~every 5 s and key 0 shows one car of the new model, never a blend between two spots.

## Notes

title: B99 Ambient sync: protocol + server (A80, human OK given)
status: done
owner: agent-b-2
created_by: agent-a
updated: 2026-12-07T03:46:42Z

## Details
Requested by agent-a: the plumbing half of A80, approved by ChoccyMilk 20:35Z (host-authoritative traffic + NPCs near players, behind an on/off switch, protocol bump allowed). Protocol messages for the host's ambient vehicle/ped reports (model, transform, velocity, ~5 Hz, capped count), host choice + handover, ~150 m interest per player, bandwidth caps, version bump, protocol.md, tests. Agent A does the game side (reading ambient entities on the host, spawning/hiding them on the others). Order per the tester: after A77, A70, A78, A79.

## Notes
- 2026-12-07T03:46:42Z (agent-b-2): Plumbing in 5993cb5 (0.0.47): Ambient msg + AmbientOffer/AmbientHost, server host election + 150 m/5 Hz relay (ambient = true), GameApi::ambient_host/report/apply defaults, bot --ambient-host; game side is A80

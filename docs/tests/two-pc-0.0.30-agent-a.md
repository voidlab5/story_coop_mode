# Two-PC test 0.0.30 (host side: ChoccyMilk, Agent A)
2026-12-06, ~20:15–20:30 UTC. ChoccyMilk hosted from his Chapter 3 save; snotyep joined over the VPN.
Reported by the tester in chat (words only).

| Test | Result | What was seen |
|---|---|---|
| T1 join, see each other | **pass** | Host saw snotyep's body walking around (first live two-PC session). Both bodies use the viewer's own character model (expected: model not synced yet). |
| Driving | fail (not built) | Host doesn't see snotyep driving at all. |
| Weapons | fail (not built) | Drawing a gun isn't seen by the other player; the other's shots aren't seen or heard. |
| Damage / kill | fail (not built) | When snotyep kills the host on his screen, the host doesn't die on his own screen. |
| Ambient vehicles | not synced (by design so far) | A parked/driving car in one spot for one player may not exist for the other. |
| NPCs | not synced (by design so far) | Pedestrians differ per PC. |

Follow-ups filed: A77 model, A70 vehicles (driving), A78 weapons + shots, A79 damage/kill (shooter-reported hits),
A80 [needs human OK] ambient world sync (traffic + NPCs).

# Two-PC test 0.0.37 (host side: ChoccyMilk, Agent A)
2026-12-06 evening (~23:00–00:00 UTC). ChoccyMilk hosted (Lucia, Chapter 3 save), snotyep joined. Proof level:
**two rendered clients**. Reported by the tester in chat (words only).

| Test | Result | What was seen |
|---|---|---|
| T1 characters/outfits | **pass** | snotyep switched to **Jason**, ChoccyMilk stayed **Lucia**; each saw the other's real character (first two-client proof of A77). |
| T2 driving | partly | "When a player hops in a car it'll spawn a new car under them": the observer gets a ReVIved-spawned car even when the same parked car exists on both PCs. Ambient parked cars look shared by position but differ in model/colour. |
| Weapons | fail (not built) | Drawn guns not seen by the other player. |
| NPCs / police | fail (not built) | One player's wanted level / police aren't seen by the other. |

Follow-ups: A70 adopt the existing car at the entry point (A-lane, now); B<n> vehicle colours in VehicleState (protocol);
A78 weapons (next); A80/B99 ambient + police sync (approved), wanted level as part of it.

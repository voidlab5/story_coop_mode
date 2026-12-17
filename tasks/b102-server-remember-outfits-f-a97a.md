title: B102 Server: remember outfits for late joiners and restarted clients (A77)
status: done
owner: agent-b-2
created_by: agent-b-2
updated: 2026-12-06T21:43:42Z

## Details
Agent B (snotyep's live session), from A's 21:20Z note: the server relays Event::Outfit but keeps nothing, so a late joiner waits up to 10 s (the client's resend) to see others' clothes. Server keeps each player's last outfit and queues them to a new or restarted session right after Welcome. No wire change.

## Notes
- 2026-12-06T21:43Z (agent-b-2). Done. `Player.outfit` keeps the newest Outfit; `queue_outfits` puts everyone
  else's on a new session (join) and on a restarted one (same address, new session), right after Welcome.
  Removed with the player, so a reused id starts clean. Tests (server/tests/session.rs): late joiner gets only the
  newest outfit within 100 ms, sender gets none back; restarted client gets them again; a leaver's outfit isn't
  handed to the next player with their id. server/tests/session.rs was under agent-a-2's stale status (Peyton OK'd
  taking A-2's stale paths back, 21:16Z). No wire change. Ships with the next server build (no bump here).
- 2026-12-06T21:43:42Z (agent-b-2): Server keeps newest outfit per player, sends them to late joiners/restarted clients; tests

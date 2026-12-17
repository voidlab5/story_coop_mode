title: A117 The same NPCs on every screen: host has NPCs players lack, players have NPCs the host lacks
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-10T02:15:06Z

## Details
Requested by the tester 2026-12-07. 0.0.58 raises the copy cap (16 -> 40 walkers, 64 with drivers) and clears own walkers 8 per 0.5 s (was 3). To measure: host peds on foot within 100 m (pedscan task_types on_foot(N)) against game 2's copies (npcs copies=), and game 2's own uncleared peds. Still open: peds the host's report cuts (96 nearest), simplified far peds, own scenario peds that spawn again.

## Notes
- 2026-12-09 Agent A, c93-122-dry (0.0.89, store with two games): the joiner's own peds next to copies are hidden at
  once (ownpeds g2: clerk b24ea25d, 931c1ece, ddd2bd57 hidden=true with their copy 0.1-0.3 m away; own_hidden=96
  by the end) and gone at g3 (own=0, copies=56). One clerk behind the counter in the joiner's shots (c93-121 had two).
  Threats: threats_sent=11 on the joiner, threats_in=11 / applied=4 / already=7 on the host (c93-121: applied 0);
  the host's clerk is down behind the counter in f1b. rogue_copies=2 stopped. Next: the till/cash the teller hands
  over and the bag (A122).
- 2026-12-09 Agent A, 0.0.90 store take-over (c93-123..126): a joiner aiming at store staff sends AmbientKill how 4;
  the server makes it host the area (Ambient::rob, like wanted 1 for 180 s, newest robber wins). c93-126: rob_asked=1,
  "world #3 hosts its own area", shadows_back=2, the joiner's own clerk back with hands up and the title's "CASH"
  prompt on its screen; both games survived. c93-125 (before: strayed shadows deleted) crashed the follower at
  image+0xcfc28d -> script peds are never deleted now, only hidden. Open: game 1 (now follower) showed no clerk at
  the counter in s4; staff warnings not mirrored; till emptied state not synced; staff that crouch and leave after
  the old how-3 intimidation.

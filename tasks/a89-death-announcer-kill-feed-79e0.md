title: A89 Death announcer (kill feed)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-07T15:51:14Z

## Details
Tester asked (live, 2026-12-07): announce when a player dies. On-screen banner (the join-alert slot): '<name> died', 'You killed <name>' (our hit landed in the last 3 s, A79 shooter-decides), '<name> killed you' / 'You died'. REVIVED_DEATH_ALERTS=0 turns it off.

## Notes

## Notes
- 2026-12-07T15:55Z (agent-a): a89-01 (DLL deathfeed sha256 da415f2e…02d3): messages in order "You died", "You killed
  jason", "You killed bot2", "You died". (bot2 counts as ours because the test hook moves on to the next live body
  while jason is dead.) **Tester watched it: "death announcement looks good".**
- 2026-12-07T15:51:14Z (agent-a): Death announcer in the alert banner: <name> died / You killed <name> / <name> killed you / You died (tester OK)

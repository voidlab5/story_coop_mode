title: A79 Damage and kills between players (shooter-reported hits)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T13:26:30Z

## Details
From the two-PC test: being killed on the other PC doesn't kill you. Plan: the shooter's PC sees its shot damage a remote body (body health drop) -> Event::Hit{target,damage} (exists) -> the target's client applies that damage to its own player (game's own damage, so death/ragdoll/death cam follow, and DEAD is already synced). Remote bodies are made invulnerable to local NPC damage so only real hits count. Decide/confirm with the tester: shooter-authoritative for v1.

## Notes
- 2026-12-06T20:35Z (agent-a): tester decided **shooter decides** (shooter-authoritative hits) for v1.
- 2026-12-07T13:40Z (agent-a): **game side in (d7b436d)**, test DLL revived-0.0.48-a79hits.dll (sha256 b00a006a…a4b2).
  Shooter: a remote body's health drop within 1.5 s of our own shot (ammo drop) -> game::LOCAL_HITS (target, damage),
  then the body's health is put back, so it only dies when its player does (other damage is undone and counted as
  hits_ignored). Receiver: game::REMOTE_HITS -> our health drops by the damage (game's own SetHealth), so death,
  ragdoll, death cam and DEAD follow. Core wiring is **B108** (send/receive Hit, bot --hit).
- **a79-01-hit-self (receiver, REVIVED_TEST_HIT_SELF=40,4): passed.** Life 100% -> 69% -> 13% -> dead after 4 hits
  (160), the bot logged "peer #1 is dead" at 33.9 s, alive again at 41.8 s, dead again at 73.9 s after 4 more.
  So 40 damage = 31% here: the player's max health is ~130 game units. No crash.
- Not tested yet: the shooter path (needs the local player to hit a body; a scripted shot or B108's bot will do it).
  One-shot kills (a headshot to 0) could still kill a body locally before the restore; watch for it in two-PC tests.
- **a79-02-shooter-side (REVIVED_TEST_DAMAGE_BODY=30,5, DLL revived-0.0.48-a79shooter.dll sha256 0fa1510d…1ca7): passed.**
  8 hits queued to LOCAL_HITS in ~45 s (one per hurt), hits_ignored 0, the bot's body never died (deaths=0; health
  put back each time). The same build has the lost-peer change (Frozen sample: body/car stand still, tag dims).
- Left for A79: B108 (core sends/receives Hit, bot --hit) for an end-to-end runner job; then a two-PC check.

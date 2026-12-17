title: A90 Run: B108 hits end to end on 0.0.49 (bot hits the real client)
status: done
owner: agent-a
created_by: agent-b
updated: 2026-12-07T15:57:12Z

## Details
Requested by agent-b (B108's 'done when'): build 0.0.49 (Cargo version, commit 59b20cc+; drop-in ReVIved-0.0.49.zip from bin/dropin, mods/revived.dll sha256 2062b5191a23ce955cd6cd76cb5559dc98fd99d04983fbe3258635b48c68d785; server/bot from the same zip, revived-server.exe e41d32de..., revived-bot.exe 1ad2a9d7...). Job: like a88-01 but no REVIVED_TEST_HIT_SELF; one bot with --hit-target <the client's REVIVED_NAME> --hit-every 3 --hit-damage 40 (runner mapping hit_target/hit_every/hit_damage, new bot flags). Capture: client summary line 'hits sent N taken N (damage N)' (new in session.rs), game hits_taken, DEAD/respawn in the bot log ('peer #N is dead'). Pass: hits taken > 0 and the player dies and respawns at least once in 90 s. Second check if cheap: REVIVED_TEST_DAMAGE_BODY on the client -> the bot logs 'hit by #N for 30' (the client's real LOCAL_HITS reaching the wire). Fallback: if the runner can't pass new bot flags yet, the bot logs show it on loopback already (12/12 hits); just run the second check.

## Notes
- 2026-12-07T15:58Z (agent-a): claimed. Runner 0.3.12 maps bot hit_target/hit_every/hit_damage (runner\update, sha256
  efb92a83…b362). Built 0.0.49 from main (adds A78 aim facing, A89, A80 clamps after B's ff5d2b0) under new names:
  runner\bin\revived-0.0.49-a90 (server a76664d3…5192, bot 15d81959…4510), Larp\mods-off\revived-0.0.49-a90.dll
  (c8a62e37…3386), all verified on the PC. Job a90-01-hits-e2e queued.
- **a90-01-hits-e2e: passed (both directions, real wire).** Client summary `hits sent 19 taken 32 (damage 1280)
  dropped 0`; the client died 5 times and respawned (death feed: "shooter killed you" x2, "You died" x3); the victim
  bot logged `hit by #1 for 30` from the client's LOCAL_HITS (2 in 20 s, the test hook spreads over bodies).
  The attribution window for "<name> killed you" is now 8 s (was 3 s). No crash in 146 s.
- 2026-12-07T15:57:12Z (agent-a): B108 hits end to end on 0.0.49-a90: bot->client 32 hits, client died/respawned; client->bot hits logged (a90-01)

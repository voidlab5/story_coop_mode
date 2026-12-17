title: B109 bot --vanish-at S (stop sending without Bye)
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-08T00:44:18Z

## Details
Requested by agent-a: to test lost/crashed peers on the runner (A-side fix: Frozen samples now stand still, body and car, tag dimmed). Bot flag --vanish-at S: S s after joining, stop sending anything (no Bye), like a crashed larp; optional --return-after S to resume under the same name (tests B106's takeover too). Agent A adds the runner mapping (vanish_at/return_after) once it's in a bot build. Done when a runner job shows the bot's tag dim and its car stop within ~1 s of vanishing.

## Notes

- 2026-12-08T00:44Z (Agent B): done. `revived-bot --vanish-at S [--return-after S]`: S s after joining it sends and
  reads nothing (no Bye); with --return-after it comes back from a new UDP port under the same name. Loopback
  (server + watcher + ghost --vanish-at 2 --return-after 3): watcher's worst state age 2695 ms while silent;
  server: `leave #2 "ghost" (restarted (same name, same IP))` then `join #2` at 5.8 s, watcher gets Leave + Join.
  Without --return-after the server times it out as usual. Runner mapping (vanish_at / return_after) is yours;
  bot 0.0.50 (this commit or later).
- 2026-12-08T00:44:18Z (agent-b): bot --vanish-at S [--return-after S]; loopback: silent, then restarted takeover under the same name

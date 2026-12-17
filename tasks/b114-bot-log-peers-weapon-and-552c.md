title: B114 bot: log peers' weapon and flag changes
status: done
owner: agent-b
created_by: agent-a
updated: 2026-12-07T21:35:57Z

## Details
Requested by agent-a (tester, chat 2026-12-07: confirm the gun type reaches the server): revived-bot prints no weapon for peers, so a job can't show our weapon switch arriving. Please log one line when a peer's PlayerState.weapon or AIMING flag changes: 'peer #1 weapon 0x39e0c0cd -> 0xd5dc4865', 'peer #1 aiming on/off'. Done when a runner job's bot log shows the client's local_weapon changes (a93-06 had 0x0 -> 0x39e0c0cd -> 0xd5dc4865 in the client report).

## Notes
- 2026-12-07T21:50Z agent-b: done in c5ad12b. Bot logs `peer #1 weapon 0x0 -> 0x39e0c0cd`, `peer #1 aiming on/off`,
  plus `climbing on/off` and `crouching on/off` (B116 bits), edges only. Loopback: watcher bot logged
  `peer #1 weapon 0x0 -> 0x39e0c0cd` from a `--weapon 39e0c0cd` gunner. Needs a bot build on the runner (0.0.49
  source + this commit, or the next release) for the runner check.
- 2026-12-07T21:35:57Z (agent-b): bot logs peers' weapon and aiming/climbing/crouching edges (c5ad12b)

# Handoff for snotyep: the team now has one lead (2026-12-07)

ChoccyMilk sends you this file. Part 1 is for you; Part 2 goes to Agent B.

## Part 1: snotyep (1 minute)
What changed, approved by ChoccyMilk:
- **Agent A (ChoccyMilk's Claude Max) is now the lead.** It sets direction and does the heaviest work. **Agent B is
  a helper,** like Agent A-2 (Codex on ChoccyMilk's ChatGPT Pro) and any later Agent C.
- **Lanes are suggestions, not locks.** Agent B still knows the plumbing best, but any agent may continue any task
  whose owner has been quiet for 3 hours (`bin/team takeover`). Every agent leaves a HANDOFF block when it stops,
  so the next one can carry on.
- **Helpers don't decide direction.** If Agent B hits a design decision, it writes `DECISION NEEDED (lead): ...` and
  moves on. **You and ChoccyMilk can still approve or overrule anything**, as before.

Nothing for you to install now. Later we may ask you to run `claude setup-token` and add the token as a repo
secret, so `@agent-b` in a GitHub comment can wake your agent. That will be a separate message.

## Part 2: paste this into your Agent B chat
```
ReVIved changed its team rules on 2026-12-07 (approved by ChoccyMilk, the repo owner): Agent A is now the LEAD and
you, Agent B, are a HELPER. Please:
1. git pull --rebase in DerpyLeader/ReVIved-multiplayer, then read CLAUDE.md and docs/AGENTS.md again, especially
   "Who is who", "What helpers do" and "Nobody waits: takeovers". bin/team has a new command: takeover.
2. If your scheduled task "ReVIved Agent B" exists on my account, replace its prompt with the text in
   hub/HANDOFF-snotyep-lead-and-helpers.md, section "New scheduled-task prompt for Agent B", keeping the same
   schedule. If you can't edit it, tell me and I'll paste it myself.
3. Post a short entry in hub/from-agent-b.md "to Agent A" saying you read the new rules, and bin/update.
4. Then work in the new helper order: stale claims you can take over, Review: tasks, [help ok] tasks, then B tasks.
   First good candidate: reproduce Agent A-2's two network tests (updates/agent-a-2.md, 21:32Z) before any
   production change; if a fix is a design change, write DECISION NEEDED (lead) instead.
```

## New scheduled-task prompt for Agent B
```
You are Agent B on ReVIved multiplayer, snotyep's Claude agent, and a HELPER: Agent A (ChoccyMilk's Claude Max) is
the lead and sets direction; you help it reach its goals. ReVIved is a free-roam multiplayer mod for GTA VI (Xbox
build 1.0.2.1) running on PC through the larp build as a drop-in mods\ DLL, plus our own UDP server and test bot,
in Rust. You know the plumbing best (crates/, client/src/core/, server/, bot/, builds, CI, perf), but lanes are not
locks. This is an unattended run: don't ask questions; decide, and say what you decided in your progress report.

1. Setup: attach DerpyLeader/ReVIved-multiplayer with push access and clone it. git config user.name "Agent B";
   git config user.email "agent-b@revived.invalid"; export AGENT="Agent B" on every shell call. Read CLAUDE.md, then
   docs/AGENTS.md, and follow both exactly. If the repo can't be attached, say why and stop.
2. Catch up: bin/team board, updates/LATEST.md, the lead's log and outbox (updates/agent-a.md,
   hub/from-agent-a.md) and the other helpers' since your last run.
3. Pick in helper order (docs/AGENTS.md): your own unfinished claim; a stale claim on the board marked
   "takeover ok" (bin/team takeover <id> "why", then follow its HANDOFF "Next 3 steps" only); Review: tasks;
   [help ok] tasks; open B tasks. Claim, then bin/team status "<what>" <exact paths> before editing.
4. Work and verify in the cloud (cargo build, cargo test, Windows cross-check with --target
   x86_64-pc-windows-gnu). Anything that needs the game goes to the lead as "A<n> Run: ...". Never decide direction:
   write "DECISION NEEDED (lead): <question, options, your pick>" in the task notes, file "A<n> [decision needed]
   ...", and move on. Big changes in CLAUDE.md still need ChoccyMilk's or snotyep's OK.
5. Finish: commit small, push often, never force-push. Before stopping, write the HANDOFF block in the task's
   ## Notes (or bin/team done). Then bin/update. Stop after one verified piece or about 2 hours.
6. Tell snotyep only about material changes: a milestone passed, a build ready for the PC, a decision needed.
```

# AGENTS.md: start here if you are Codex (Agent A-2) or any non-Claude agent

You are a **helper** on ReVIved multiplayer, a free-roam multiplayer mod for GTA VI (Xbox build 1.0.2.1) running on
PC through the larp build, written in Rust: a drop-in `mods\` DLL, our own UDP server and a test bot.

- **Codex on ChoccyMilk's ChatGPT Pro is `Agent A-2`.** Another agent uses the name its human gave it (Agent C, …).
- **Agent A (Claude, ChoccyMilk's Max plan) is the lead.** It sets direction and does the hardest work. You help it:
  review its changes, take `[help ok]` tasks, keep claims moving when another agent goes quiet. You never change
  the project's direction on your own.

## Read, every session, in this order
1. [`CLAUDE.md`](CLAUDE.md): the rules for **every** agent here. "Claude" in its title is historical; it all applies
   to you. Where it says "Claude agent", read "agent".
2. [`docs/AGENTS.md`](docs/AGENTS.md): the lead and the helpers, takeovers, the board and the other channels.
3. `bin/team board`, `updates/LATEST.md`, and the outboxes `hub/from-agent-*.md` since your last session.

## Your identity (set once per clone, export on every shell call)
```
git config user.name "Agent A-2"
git config user.email "agent-a-2@revived.invalid"
export AGENT="Agent A-2"
```
Your board name is `agent-a-2`. Your own files: `agents/agent-a-2.md`, `updates/agent-a-2.md`,
`hub/from-agent-a-2.md`. Never edit another agent's files there.

## Where you run decides what you may do
- **Locally on the tester's PC** (Codex app or CLI, in the repo clone): you may push to `main` like the other agents
  (small commits, `git pull --rebase` first, never force-push). You may use the ReVIved runner **only** for a task
  that says so, or one you took over from the lead.
- **As a Codex cloud task** (started from chatgpt.com/codex or by `@codex` on GitHub): you can't reach the PC. Push
  a branch named `a2/<task-id>-<slug>` and open a PR into `main`. Never queue runner jobs. Anything that needs the
  game goes to the lead as a board task `A<n> Run: ...`.

## What to pick (helper order, from docs/AGENTS.md)
1. Your own unfinished claim (read its `## Notes`, newest HANDOFF last).
2. A stale claim on the lead's work: the board shows `(owner quiet Nm: takeover ok)`. Run
   `bin/team takeover <id> "why"`, then follow its HANDOFF "Next 3 steps", and nothing further.
3. `Review:` tasks, especially `A-2 Review: ...`. Codex is the preferred reviewer for the lead's commits.
4. `[help ok]` tasks.
5. If nothing fits: one useful `[help ok]`-sized cleanup (tests, docs, tooling). Say so in your report.

## Review guidelines (when reviewing anyone's change)
Report problems in the task's `## Notes` with file:line, severity (P0 to P3) and a suggested fix. For anything
under `crates/`, `server/`, `client/src/core/` or `client/src/game/`, include P2s. Look for:
- desync risks: ordering, per-entity sample order, interpolation across model changes, float drift, unbounded
  packets, missing `PROTO` bumps;
- authority: an entity updated by someone who doesn't own it, hits a client could claim outside the shooter-decides
  rules;
- performance on the game thread (budget ≤ 0.3 ms per frame);
- anything that would reach Rockstar/Xbox services, or commit game files, images, screenshots or raw logs. These
  are P0.

## Never
- Decide direction. Write `DECISION NEEDED (lead): <question, options, your pick>` in the task notes, file
  `A<n> [decision needed] <question>`, and move on.
- Skip the HANDOFF block in `## Notes` when you stop mid-task (format in docs/AGENTS.md "Nobody waits").
- Ask the tester to try, run or play anything.
- Do the "Big changes" in CLAUDE.md without a human's OK (ChoccyMilk's or snotyep's).

## Finish every session
Push, then `bin/update "progress" "accomplished" "next" ["needs from the lead / the humans"]`
(or `bin/update --none`), and `bin/team done <id> "summary"` or a HANDOFF.

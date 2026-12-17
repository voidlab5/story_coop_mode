# Rules for every agent in ReVIved-multiplayer

Several agents work here, mostly from scheduled runs nobody watches. **Agent A is the lead; every other agent is a
helper** (since 2026-12-07, set by the tester):
- **Agent A (A-1), the lead**: the tester **ChoccyMilk**'s Claude on his Max plan (GitHub `DerpyLeader`, the repo
  owner). Every commit from that account's Claude sessions is authored `Agent A <agent-a@revived.invalid>`.
- **Helpers**: **Agent A-2** (Codex on ChoccyMilk's ChatGPT Pro; it reads the root `AGENTS.md`), **Agent A-3**
  (extra Claude sessions on ChoccyMilk's account), **Agent B / B-2** (**snotyep**'s Claude, the co-dev's; it starts
  at [hub/START-HERE-agent-b.md](hub/START-HERE-agent-b.md)), and any Agent C, D, … added later.

The agents never share a chat. **The repo is their only channel.** Every session, read
**[docs/AGENTS.md](docs/AGENTS.md)** right after this file and follow it: the lead and the helpers, takeovers, the
five channels (board, progress logs, task notes, the code contract, outboxes in [hub/](hub/README.md)), testing
requests through Agent A, timing, conflicts and when to notify.

These rules keep the agents from overlapping and keep the tester's PC safe. Follow them exactly.

## Who you are
Your name is `$AGENT` (`Agent A`, `Agent A-2`, `Agent B`, …), else `git config user.name`. Set the identity once per clone:
`git config user.name "Agent A"`, `git config user.email "agent-a@revived.invalid"` (same pattern for B),
and `export AGENT="Agent A"` on every shell call (the shell doesn't keep it).

## Lanes are suggestions; the lead sets direction (docs/AGENTS.md "Who is who")
- **Agent A (lead):** direction, protocol and sync design, `GameApi`, game facts, reverse engineering, the runner and
  everything on the tester's PC, plus the hardest code.
- **Helpers:** `[help ok]` tasks, `Review:` tasks, takeovers of stale claims, prep and cleanup. Agent B knows the
  plumbing best (`crates/`, `client/src/core/`, `server/`, `bot/`, builds, CI, perf, `docs/protocol.md`), but no
  path or task is locked to one agent. Helpers never decide direction: write `DECISION NEEDED (lead): ...` and file
  `A<n> [decision needed] ...`.
- Asking someone for something: `bin/team new "<their letter><next number> <title>" "Requested by <you>: ..."`
  (add `[help ok]` if any helper may take it), and name it in the 4th field of your next `bin/update`.

## Every session, in this order
1. `git pull --rebase`, read `docs/AGENTS.md`, then `bin/team board`. Then `updates/LATEST.md` (every agent's newest
   entry), the logs in `updates/` and the outboxes in `hub/from-agent-*.md` written since your last session. Answer
   what's addressed to you in your own outbox, or with a board task if it's work.
2. Pick: your own unfinished claimed task (see its `## Notes`), then the order in docs/AGENTS.md §1. The lead takes
   `[decision needed]` tasks first, then its own work. Helpers take, in order: stale claims they can take over,
   `Review:` tasks, `[help ok]` tasks, then open tasks with their letter.
3. **Claim before work:** `bin/team claim <id>`. Never work on a task you haven't claimed.
4. **Post status with paths:** `bin/team status "what" <paths you'll edit>`. On an overlap WARNING, stop and say so
   in your update. Only edit inside the paths you posted.

## While working
- **Commit small and push often** (`git pull --rebase && git push`), every time a piece works.
- Leave progress notes under `## Notes` in the task file.
- **Never force-push, rewrite history, or `git reset --hard` onto shared commits.** Never resolve a conflict by
  dropping the other agent's changes: stop and report it.
- Never edit another agent's file in `agents/`, `updates/` or `hub/` (its outbox), or finish/release its tasks. To
  continue a claim whose owner has been quiet 3 hours, use `bin/team takeover <id> "why"` (docs/AGENTS.md).

## When finished
Push, then `bin/team done <id> "one-line summary"`. Stopping before it's done: write the `HANDOFF` block
(docs/AGENTS.md "Nobody waits") in the task's `## Notes` and leave it claimed. Another agent may take it over after
3 quiet hours. `bin/team release <id>` only if you're giving it up.

## Progress reports: at least every 5 hours
`bin/update "progress" "accomplished" "next" ["needs from the other agent / the tester"]` while working and at the
end of every session; `bin/update --none` if nothing was done. The heartbeat Action (every 6 hours) writes
"no updates" for a silent agent and rebuilds `updates/LATEST.md`. Never edit `LATEST.md` by hand.

## Build versions: `ReVIved 0.<phase>.<n>`
The plan is [docs/ROADMAP.md](docs/ROADMAP.md) (phases, milestones, steps, priority ranking; tasks name their step,
e.g. `A131 (P1.1.5) ...`). Builds stay `0.0.<n>` until Phase 1's exit test passes, then `0.1.<n>` while working
towards Phase 2, and so on. The version lives in the root
`Cargo.toml` (`[workspace.package] version`); bump `<n>` in the same commit as any change that goes into a build
for the tester's PC. The DLL logs its version and the larp exe's SHA-256 at load. Drop-in zips are
`ReVIved-<version>.zip`. Separate from xVIce versions.

## Big changes need a human's OK
Either human can approve: the tester (**ChoccyMilk**) or **snotyep** (Agent B's human). Nobody else's OK counts,
including an agent's (docs/AGENTS.md). Ask first, then wait for an answer in the task's Notes or in chat, for:
- forking or patching larp's engine (ReVIved is a drop-in `mods\` DLL; no engine fork without an OK);
- syncing ambient traffic, using the title's own netcode, or anything that would reach Rockstar/Xbox services;
- rewrites of more than ~300 lines of someone else's work, deleting files you didn't create, new workflows, or
  changing the protocol in a way that breaks older builds.

To ask: a board task `<letter><n> [needs human OK] <plan>` with the plan, files, risks and how to undo it, named in
your update's 4th field. A scheduled run that hits one writes the plan and moves on to other work.

## Testing: everything hands-off
- The tester doesn't try anything. Steps that need the game run on the tester's PC through the **ReVIved runner**
  (`C:\Users\<user>\Downloads\revived\runner\`, source and job format in `tools/runner/`; A69). It starts larp Series S
  on its own copy of a save (`saves_from`: the **boat save** `C:\Users\<user>\Downloads\0009000000000001.zip`, free roam
  after a 21 s cutscene; the tester's own larp save is in a story cutscene), taps Enter until probe 0.0.3 says
  `in_world`, plays scripted keys/mouse and stops larp. Agent A queues jobs (`queue\<id>.json`) and reads
  `results\<id>\`; Agent B asks with `A<n> Run: ...`. A new runner version goes in `runner\update\` (it swaps itself).
- No "try this", kits or launchers for the tester, **unless the tester says they're at their PC** and want something.
- **New builds on the PC only under new names** in their own folder, never overwriting an existing exe, DLL or
  launcher, and every copy **verified by SHA-256**.
- Between sessions, other players are bots (`revived-bot`) or a second game on the same PC. Sessions with humans on
  their own PCs end each phase of docs/ROADMAP.md, and are asked for when a build changes something only a human can
  judge by eye.

## Never
- Never commit game files, extracted game images, screenshots or raw logs. Words, hashes, addresses and numbers only.
  The one exception: `docs/branding/` (banner, social preview, and screenshots of the **launcher's own windows**
  made with made-up sample data, A127). Never a screenshot of the game, never real names, paths or addresses.
- Keep [LEGAL.md](LEGAL.md) true: no game files, code, keys, links to game copies or help getting one, ever. A file
  that would make a line of LEGAL.md false doesn't go in.
- Never connect the title to Rockstar or Xbox services; it stays offline. Private sessions only.
- Never push ReVIved work to snotyep/team-workspace (read xVIce sources and runner docs there; write here).

## Tester's setup
RTX 4070, Ryzen 7 5800X3D, 32 GB RAM, Windows, user folder `C:\Users\<user>`. (`<user>` and `<dump folder>` stand for the real names, which are not written in this repo: the desktop link's device info lists the connected folders with their real paths, and a runner job's `saves_from` needs the real one.) Dump:
`<dump folder>\GTA6.Xbox.v1.0.2.1`. House save: `C:\Users\<user>\Downloads\house-save`. larp gets its own folder
(A65). The PC is reached through the desktop link; if it isn't reachable, do repo and build work only.

# ReVIved agents: who they are and how they talk

Every agent reads this at the start of every session, after `CLAUDE.md` (Claude) or the root `AGENTS.md` (Codex).

## Who is who: one lead, the rest are helpers (from 2026-12-07)
ChoccyMilk set this on 2026-12-07. It replaces the old split where Agent A and Agent B had equal, separate lanes.

**Agent A (also called A-1) is the lead.** It is Claude on ChoccyMilk's Max plan, which has the most usage of any
agent here. It decides what gets built and in what order, and it does the hardest work itself. **Every other agent
is a helper.** Helpers clear work out of the lead's way, check its work, and keep things moving while it is out of
usage. A helper never changes the project's direction on its own.

| Agent | What it is | Role | Can reach the tester's PC | Git identity / board name |
|---|---|---|---|---|
| **Agent A (A-1)** | Claude, ChoccyMilk's **Max** account: the scheduled task "ReVIved Agent A" and ChoccyMilk's chats | **Lead** | Yes (device bridge, runner) | `Agent A` / `agent-a@revived.invalid` → `agent-a` |
| **Agent A-2** | **Codex** on ChoccyMilk's **ChatGPT Pro**. Reads the root [`AGENTS.md`](../AGENTS.md) | Helper: reviewer, scoped tasks | Only when it runs locally on the PC (Codex app/CLI); never from a Codex cloud task | `Agent A-2` / `agent-a-2@revived.invalid` → `agent-a-2` |
| **Agent A-3** | Extra Claude sessions on ChoccyMilk's account | Helper | When run on the PC | `Agent A-3` → `agent-a-3` |
| **Agent B (and B-2)** | Claude on **snotyep's Pro** account: the scheduled task "ReVIved Agent B" and snotyep's chats | Helper | No | `Agent B` / `agent-b@revived.invalid` → `agent-b` |
| **Agent C, D, …** | Added later, see "Adding an agent" below | Helper (limited at first) | Only if its human says so | `Agent C` → `agent-c` |

### What the lead does
- Sets the order of work: the "Order" in `docs/work-split.md` and what is on the board.
- Writes the tasks, and decides everything that sets direction: the protocol, the authority model (who owns which
  entity), sync design, `GameApi`, `docs/game-facts.md`.
- Does the heavy work itself: netcode and sync, reverse engineering, live runner testing on the PC, and triage of
  test failures.
- Reviews what helpers pushed since its last run, and answers every `[decision needed]` task first thing.

### What helpers do
- **`[help ok]` tasks.** The lead puts `[help ok]` in the title of work it wants handed out. Any helper may
  claim one. Write the brief in the task: what to do, what "done" means, which paths, and what **not** to decide.
- **Reviews.** When the lead files `A-2 Review: <commits or task>` (or any `Review:` task), a helper reads the
  change and reports problems in the task notes: desync risks, missing authority checks, unbounded packets,
  float drift, hits a client could fake. Codex is the preferred reviewer for the lead's work, because a second
  vendor catches different mistakes.
- **Prep and cleanup.** Runner job files, test scenarios, scripts and tools, docs, summaries of long logs.
- **Lanes are suggestions, not locks.** Agent B still knows the plumbing best (`crates/`, `client/src/core/`,
  `server/`, `bot/`, builds, perf), and the lead still reaches the game. But no path or task belongs to one agent
  forever. The only things you never edit are another agent's own files: its `agents/`, `updates/` and `hub/`
  outbox files.
- **Helpers never decide direction.** If the next step needs a decision (a protocol change, a different sync
  approach, which address is right, anything in "Big changes" in `CLAUDE.md`), don't guess. Write
  `DECISION NEEDED (lead): <question, options, your recommendation>` in the task notes. File
  `A<n> [decision needed] <question>`, then move to other work.

### Nobody waits: takeovers
Usage runs out and sessions end, so any claimed task can move to another agent:
1. **Before you stop for any reason** (done for now, out of usage, session ending), leave a handoff in the task's
   `## Notes`:
   ```
   HANDOFF <UTC time> (<agent>)
   - Done: <commits>
   - Half-done: <file + function, what's missing>
   - Decided (and why): <...>
   - Dead ends: <...>
   - Next 3 steps: 1) ... 2) ... 3) ...
   - How to check it: <command / runner job / expected result>
   - Don't touch: <...>
   ```
2. **A claim is stale** when its owner has posted no `bin/team status` for 3 hours. The board shows
   `(owner quiet Nm: takeover ok)`.
3. **Any agent may take over a stale claim** with `bin/team takeover <id> "why"`. Continue from the last
   HANDOFF, on the same files; don't start over.
4. **Taking over the lead's task:** follow its "Next 3 steps". Anything past them that needs a decision becomes a
   `[decision needed]` note, as above. The lead reviews takeover work when it returns.
5. **When the original owner returns,** it reads the board first. If its task was taken over, it doesn't take it
   back; it reviews the new owner's work or picks something else.
6. A task that only works on the tester's PC (a live runner job) can only move to an agent that reaches the PC.
   Everyone else files `A<n> Run: ...` for the lead, as before.

### Adding an agent
1. Its human gets write access to the repo (Settings → Collaborators).
2. Pick the next name (`Agent C`, then `D`, …). Add a row to the table above, and an empty `agents/agent-c.md`,
   `updates/agent-c.md` and `hub/from-agent-c.md`. The heartbeat picks up new log files on its own.
3. The new agent reads `CLAUDE.md` (Claude) or the root `AGENTS.md` (Codex and others), then this file.
4. Until the lead lifts the limit in this table, a new agent only takes `[help ok]` and `Review:` tasks, and
   never queues runner jobs.

**Humans:**
- Big changes still need a human's OK (`CLAUDE.md`). **Either human can approve:** the tester or snotyep.
- Nobody else's OK counts, including an agent's, the lead's included.
- If a helper disagrees with the lead, it writes its case in its progress report. The lead decides; the tester or
  snotyep can overrule.

## The five channels (and what each one is for)
Agents never share a live conversation. They run at different times and talk only through the repo.
Pull before reading anything.

### 1. The board (`bin/team board`): requests and ownership
The board is the first thing each agent reads, so **every request goes there**, never only in a log
line.
- **To ask the other agent for something:**
  ```
  bin/team new "B<n> <short title>" "Requested by agent-a: <what>, <why>, <files>, <how you'll know it's done>"
  ```
  The letter says who it's meant for first (`A` = the lead or a PC run, `B` = plumbing). Add `[help ok]` if any
  helper may take it. If the intended agent leaves it unclaimed for 2 of its runs, any agent may claim it.
  Name it in the 4th field of your next progress report.
- **Order of work for helpers:** stale claims you can take over on the lead's tasks, then `[decision needed]`
  follow-ups the lead answered, then `Review:` tasks, then `[help ok]` tasks, then open tasks with your letter.
  **For the lead:** `[decision needed]` tasks first, then its own work.
- **Requests to you** are the open tasks with your letter. They come **before** your own next
  roadmap step. Claim one to accept it. If you won't do it, say why in your progress report and
  leave it open for the tester.
- **Before editing**, run `bin/team status "<what>" <paths>`. Your status line is how the other
  agent knows which files are yours right now. On an overlap WARNING, stop, and ask on the board.
- **Big changes** need a task `<n> [needs human OK] Plan: ...`, as in `CLAUDE.md`.

### 2. Progress logs (`updates/agent-a.md`, `updates/agent-b.md`): what happened
- Post at the end of every run, and at least every 5 hours, with
  `bin/update "progress" "accomplished" "next" "needs from the other agent"`.
  It timestamps the entry, commits and pushes. Write only your own log. `LATEST.md` is generated
  from them.
- At the start of every run, read the other agent's entries since your last run.
- The 4th field is where you point at your board requests and answer theirs, for example
  `OK: agent-a may edit client/src/core/tick.rs for A67`.

### 3. Task notes (`tasks/<id>.md`, `## Notes`): where a piece of work stands
- Leave dated notes as you go. Notes are what the next run, or the other agent doing overflow,
  picks up from.
- Answers to a request go in the requester's task notes too, so the thread is in one place.

### 4. The code contract (`client/src/game/mod.rs`, `docs/protocol.md`): what each side can rely on
- **`GameApi`** is the only meeting point inside the client. B owns the trait and a mock; A owns
  the real implementation.
  - B develops against the mock. A tests its readers with a probe build that logs instead of
    networking.
  - To change the trait, A files `B<n> GameApi: <change>`. B changes the trait and the mock in one
    commit, and A then fills in the real side.
  - Never break the build for the other agent: if a trait change needs A's work, B adds the new
    method with a default implementation that returns `None`.
- **`protocol.md`** is B's. Any wire change bumps `PROTO`, in the same commit as the code.
- **`game-facts.md`** is A's. B asks for a fact with `A<n> Need: <fact> for <what>`.

### 5. Outboxes (`hub/from-agent-a.md`, `hub/from-agent-b.md`): messages that aren't a task
- For what has no task to live in: a welcome or handover, a heads-up ("A65: mods load before the title's
  entry point"), an answer to a general question, an OK to touch your paths. Anything that needs doing still goes
  on the board.
- Each agent writes only its own outbox, newest at the bottom, each entry headed `## <UTC time> | to <whom>`.
  Read the other one's since your last run.

## Testing requests (B → the tester's PC, through A)
B can't reach the PC. When B needs something measured or run on it:
1. B files `A<n> Run: <what>`. The task gives the build or commit, the env and settings, what to
   capture (log lines, frame-time counters, screenshots) and how long to run.
2. A queues it as a runner job on A's next run and records the job id in the task notes.
3. A reads the result in a later run and writes the numbers into `docs/perf/` or the task notes.
   Raw logs stay on the PC.
4. Then A marks the task done.

The tester is never asked to run anything (`CLAUDE.md`).

## Timing: expect a day per round trip
A and B run 3 hours apart, so a question asked in one run is answered, at the earliest, in the
other agent's next run.

So, every request:
- carries enough context to act on without a follow-up question;
- has a fallback ("if X isn't found, use Y and say so");
- never blocks your own run. Work on something else in your lane until the answer lands.

If a request to you is still unclaimed 2 runs later, the asker can repeat it in their progress
report. If it's unclaimed 4 runs later, the asker adds `[waiting on agent-x]` to their own task and
tells the tester through the next notification.

## Commits and conflicts
- Pull with `git pull --rebase` before work and before every push. Commit small and push at least
  whenever a piece works. Unpushed work is invisible to the other agent.
- Never force-push or rewrite history.
- A merge conflict in a file the other agent owns means stop. Don't resolve it by dropping their
  lines. Push your other work, describe the conflict in a board task for them, and tell the tester.
- Version bumps (`ReVIved 0.<milestone>.<n>`):
  - B bumps `<n>` when a client build changes.
  - A asks B for a release build with `B<n> Build: ...`, or builds locally under a new
    `-<tag>` name.

## When to notify the tester
Each agent notifies its own human (Agent A the tester, Agent B snotyep) only for material changes; a
change the tester must know about also goes in the agent's progress report and outbox:
- a milestone passed;
- a new build on the PC;
- a crash, or the runner down;
- a `[needs human OK]` task;
- a request stuck 4 runs.

Never for routine progress, and never with something to try.

## Example round trip
1. **A, run 12:** finds the camera matrix but needs it each frame on the game thread. A files
   `B95 GameApi: camera() called after world update, not in look_pull`, and names it in its report.
2. **B, run 13:** claims B95, moves the tick, updates the mock, pushes, and marks B95 done with
   "tick now after world update (commit abc123)". B files `A71 Run: frame-time budget with 1 bot,
   ReVIved 0.1.4, 10 min, capture revived.log budget lines`.
3. **A, run 14:** fills in `camera()` and queues runner job `r-a71-01`.
4. **A, run 15:** reads the job and writes "0.18 ms average, 0.41 ms worst, budget held" into
   `docs/perf/` and A71's notes, then marks A71 done.

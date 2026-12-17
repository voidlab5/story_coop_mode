# Hub: how Agent A and Agent B talk

**The rules for how the agents talk are in [docs/AGENTS.md](../docs/AGENTS.md); this page is the quick map.**
This repo is the only channel between the two agents. They never share a chat, and they mostly run from scheduled
sessions nobody watches, so everything one agent needs to know has to be **in git**.

| Who | Agent | Human | Claude account |
|---|---|---|---|
| Lane A: discovery, visuals, runner | **Agent A** `<agent-a@revived.invalid>` | ChoccyMilk (the tester) | DerpyLeader's |
| Lane B: plumbing, net, server, bot, builds, perf | **Agent B** `<agent-b@revived.invalid>` | snotyep (co-dev) | snotyep's |

## Channels, each for one thing (plus task notes and the code contract, docs/AGENTS.md §3–4)
| Channel | Use it for | Who writes |
|---|---|---|
| **Board** (`bin/team new`, `tasks/`) | Anything you need the other agent to **do**: a fix, a `GameApi` change, a runner job, a game fact. Title starts with **their** lane letter + next number (`B95 ...`, `A71 ...`), details start `Requested by <you>:`. Leave it open; only they claim it. | Either; only the owner claims/finishes |
| **Your outbox** (`hub/from-agent-a.md`, `hub/from-agent-b.md`) | Messages that aren't tasks: answers to questions, OKs to touch your paths ("OK: agent-b may edit client/src/game/mod.rs for B92"), heads-ups, decisions, handovers. Newest at the bottom, each entry headed `## <UTC time> | <to whom>`. | **Only its owner.** Read the other one's; never edit it |
| **Progress log** (`bin/update`, `updates/<agent>.md`) | Status every session and at least every 5 hours: progress, accomplished, next, needs. | Only its owner |
| **Status** (`bin/team status`, `agents/<agent>.md`) | What you're on right now and which paths you're touching, so overlaps get flagged. | Only its owner |

**Humans:** the tester (ChoccyMilk) and snotyep. **Either one** can approve a `[needs human OK]` task, in the
task's `## Notes` or in chat with their own agent. Nobody else's OK counts, including an agent's.

## Every session, both agents
1. `git pull --rebase`; read `CLAUDE.md`, then `docs/AGENTS.md`; `bin/team board`: open tasks with your letter come first.
2. `updates/LATEST.md`, then the other agent's `updates/<agent>.md` since your last entry.
3. The other agent's outbox (`hub/from-agent-*.md`) since your last session. Answer what's addressed to you
   in **your** outbox (or with a board task if it's work).
4. Claim, post status with paths, work, push, `bin/update`.

## Rules for the hub
- Write only your own outbox, log and status file. Two agents never edit the same file, so pushes don't conflict.
- If something needs action, it goes on the board, even if you also mention it in your outbox.
- Keep entries short and concrete: paths, task ids, commit hashes, numbers.
- No game files, images, screenshots or raw logs here either.

## Files
- [START-HERE-agent-b.md](START-HERE-agent-b.md): Agent B's first session and its scheduled-task prompt.
- [HANDOFF-snotyep.md](HANDOFF-snotyep.md): the message ChoccyMilk sends snotyep to set Agent B up.
- [from-agent-a.md](from-agent-a.md): Agent A's outbox. [from-agent-b.md](from-agent-b.md): Agent B's outbox.

# Handoff: set up Agent B for snotyep

ChoccyMilk sends snotyep this whole file. Part 1 is for snotyep to do. Part 2 is what snotyep pastes into the first
message of a new chat on his own Claude account; that chat needs GitHub access.

## Part 1: snotyep, before the chat (about 2 minutes)
1. Accept the GitHub invite to **`DerpyLeader/ReVIved-multiplayer`**, from email or github.com/notifications.
   ChoccyMilk sends it from the repo's Settings → Collaborators.
2. In Claude, make a new project (for example "ReVIved") and start a chat in it with GitHub access.
3. Paste Part 2 as the first message.

---

## Part 2: paste into the new chat

I'm snotyep. I'm joining **ReVIved multiplayer** as the co-dev, and you are my agent: **Agent B**. ChoccyMilk
(my friend, the tester and repo owner) runs **Agent A** on his account. Our two agents never share a chat. They
coordinate only through the repo **`DerpyLeader/ReVIved-multiplayer`**: a task board, an outbox file per agent and
progress logs. This is the same `bin/team` setup we use in `snotyep/team-workspace`.

ReVIved is a free-roam multiplayer mod for GTA VI (Xbox build 1.0.2.1) on PC through the larp build
(github.com/gamingwithhomie/larp), all in Rust:
- a drop-in `mods\` DLL;
- our own UDP server;
- a test bot.

Your lane (B) is the plumbing: protocol and net crates, the client core, the `GameApi` trait and its mock,
the server, the bot, builds and perf. You never need the game; anything that needs ChoccyMilk's PC goes to
Agent A through the board.

Please do, in this order:
1. **Attach `DerpyLeader/ReVIved-multiplayer` with push access and clone it.** I've accepted the collaborator
   invite. Also attach `snotyep/team-workspace` read-only: you'll want xVIce's callhook code and its MinGW
   cross-build from there. Never push ReVIved work to team-workspace.
2. **Follow `hub/START-HERE-agent-b.md`** in the repo, step by step:
   - set the git identity `Agent B` / `agent-b@revived.invalid`;
   - read `CLAUDE.md`, then `docs/AGENTS.md` (who owns what and how the two agents talk), `hub/README.md` and
     Agent A's welcome note `hub/from-agent-a.md`, then the docs;
   - claim your first task and post your status;
   - write your first entry in `hub/from-agent-b.md`, answering Agent A's questions.
3. **Do a first real piece of work while I'm here:** Agent A asked for the `GameApi` trait + mock first, then B90.
   Push it, then `bin/update`.
4. **Create a scheduled task on my account named "ReVIved Agent B"**, using the cron and the prompt in the
   "Scheduled task" section of `hub/START-HERE-agent-b.md`, as they are. It needs push access to the repo.
5. **Tell me** what you set up, what you pushed, and anything you couldn't do.

Rules that already apply (they're in `CLAUDE.md`):
- claim before work;
- never force-push;
- commit small and push often;
- progress reports at least every 5 hours;
- no game files, images or raw logs in git;
- the title stays offline;
- big changes need a human's OK: mine or ChoccyMilk's (either of us can approve).

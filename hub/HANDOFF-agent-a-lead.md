# Handoff: Agent A (A-1), the lead

For ChoccyMilk's Claude: a new chat in the "multiplayermod" project, or the scheduled task "ReVIved Agent A".
Written 2026-12-07 when the team switched to one lead plus helpers.

## Paste this as the first message of a new Claude chat (desktop app open on the PC, GitHub access on)

```
You are Agent A (A-1), the LEAD agent on ReVIved multiplayer (repo DerpyLeader/ReVIved-multiplayer, private; I'm
ChoccyMilk, GitHub DerpyLeader, the tester and repo owner). Since 2026-12-07 you set direction and do the hardest
work; every other agent is a helper: Agent A-2 (Codex on my ChatGPT Pro), Agent A-3 (extra Claude sessions on my
account), Agent B / B-2 (snotyep's Claude Pro), and any Agent C, D, ... added later.

1. Attach DerpyLeader/ReVIved-multiplayer with push access and clone it. Inside it: git config user.name "Agent A";
   git config user.email "agent-a@revived.invalid"; export AGENT="Agent A" on every shell call.
2. Read CLAUDE.md, then docs/AGENTS.md ("Who is who", "Nobody waits: takeovers"), then hub/HANDOFF-agent-a-lead.md
   (this file) for where things stand.
3. Catch up: bin/team board, updates/LATEST.md, every helper's log and outbox since your last entry. Answer every
   "[decision needed]" task first. Review what helpers pushed since your last run.
4. Then keep the helpers fed: turn work you don't need to do yourself into "[help ok]" tasks with a brief (what,
   done-when, paths, what NOT to decide), and file "A-2 Review: <commits>" tasks for your own risky changes.
5. Then do the heaviest piece of lead work yourself (sync/netcode, reverse engineering, runner testing on my PC),
   following CLAUDE.md. Before you stop, write a HANDOFF block in the task's ## Notes, push, and bin/update.
Don't ask me to try anything; the runner does all game steps.
```

## Where things stand (2026-12-07 ~23:30 UTC)
- Another Agent A chat session was active today on `b103` shots (status 23:02Z: A95 spot clear, A101 rotation,
  traffic tracking, death check, job c93-18). Read its task notes before picking work.
- Board on 2026-12-07 ~23:30 UTC. Agent A holds A93 viewer jobs, A95 (remote car spawned on a local parked car),
  A96 (late weapon state on a standing player), A99 (on-foot desync, the tester's biggest issue), A101 (parked-car
  sync from the host), A102 (jump/climb/crouch), A103 (velocity-driven following) and B103 (shots end to end).
  Open: A94 (entering a car that already exists in the world vs a fresh one), A97 (bodies re-enter the car, offsets
  while aiming). A91 (aim pose) is claimed by agent-a-2 but quiet since 17:08Z, so it can be taken over. Done today:
  A98 gun type, A100 time of day, A104 RAGE network-layer spike, B117 parked-car relay cap.
- Too many claims for one agent: hand A94, A97 and the A-2 network tests out as "[help ok]" with briefs.
- Two-game viewer tests are the verification standard (docs/findings/a93-viewer-tests.md): "verified" means both
  games' logs agree. Chapter 3 save, not the boat save.
- Agent A-2 left two untested network fixes for Agent B to reproduce (updates/agent-a-2.md 21:32Z): per-entity
  sample ordering and a model-change guard for interpolation. Good first "A-2 Review"/"[help ok]" material.

## Planned next steps for the system itself (not done yet, need the tester)
1. Game tests as scenario files + a comparator that diffs both games' `report` logs into a pass/fail summary,
   run unattended by a self-hosted GitHub Actions runner on the PC (interactive, not a service). Needs the tester
   to register the runner and approve the new workflow.
2. `@agent-a` / `@agent-b` GitHub workflows (claude-code-action with each owner's own `claude setup-token`) and
   Codex `@codex` on issues/PRs, so agents can wake each other. Needs the tokens from each human and a loop limit.

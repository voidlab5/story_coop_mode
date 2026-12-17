# Handoff: start ReVIved multiplayer as its own project

> **Note (2026-12-06):** this is the handoff the repo was set up from. One part changed: Agent B is **snotyep's** agent, run from snotyep's own Claude account, not a second agent on the tester's. See `docs/AGENTS.md` and `hub/`.

Paste everything below the line into the first message of a new chat in a new claude.ai project.
That chat needs GitHub access.

---

I'm starting **ReVIved multiplayer** as its own project, separate from my GTA VI translation-layer
project (xVIce, in the repo `snotyep/team-workspace`). Set it up from this handoff.

## What ReVIved is
ReVIved is a free-roam multiplayer mod for GTA VI (Xbox build 1.0.2.1). It runs on PC through the
**larp** build (github.com/gamingwithhomie/larp, GPL-3.0-or-later, a fork of Marvisak's VIctory),
using larp's built-in `mods\` DLL loader.

There are three parts, all in Rust:
- `revived.dll` (client mod, dropped into `Larp\mods\`);
- `revived-server` (UDP relay and session owner);
- `revived-bot` (fake player replaying a path, for testing on one PC).

Private sessions only. ReVIved never connects the title to Rockstar or Xbox services, and the title
stays offline. No game files, extracted game images or raw logs ever go in a repo.

The full plan is already written. In `snotyep/team-workspace` it's at `gta6-victory/revived/`:
- `README.md`;
- `blueprint.md` (architecture, tiers ghosts → puppets → vehicles, sync model, milestones M0–M5);
- `work-split.md` (Agent A / Agent B lanes, the `GameApi` contract between them, first tasks
  A65–A70 and B90–B94, testing);
- `protocol.md` (wire protocol v0);
- `game-facts.md` (known 1.0.2.1 addresses);
- `ideas.md`;
- `AGENTS.md` (who Agent A and Agent B are, what each owns, and how they talk: board requests,
  progress logs, task notes, the code contract, testing requests through Agent A, timing,
  conflicts).

Read those first. They're the source of truth. `AGENTS.md` goes into the new repo as
`docs/AGENTS.md`. Both scheduled prompts must tell their agent to read it every run, after
`CLAUDE.md`, and to follow it.

## My setup
- **PC:** RTX 4070, Ryzen 7 5800X3D, 32 GB RAM, Windows, user folder `C:\Users\<user>`.
- **Game dump:** `<dump folder>\GTA6.Xbox.v1.0.2.1`. The house save is under
  `C:\Users\<user>\Downloads\house-save`.
- **Existing hands-off test runner** (from the xVIce project):
  `C:\Users\<user>\Downloads\girmy\trustno1-nvidia\`. It is documented in
  `gta6-victory/autotest/README.md` in team-workspace. It has been stopped since 2026-11-30 and
  needs a larp profile (task A69).
- **larp:** not installed on my PC yet (task A65 installs it in its own folder).
- **GitHub login:** DerpyLeader.

## Please do, in this order
1. **Create the private repo** `ReVIved-multiplayer` under my account. Attach it and
   `snotyep/team-workspace`: read the xVIce sources and runner docs from team-workspace, but don't
   push there for ReVIved.
2. **Move the plan with its history.** Clone team-workspace, then run
   `git subtree split --prefix=gta6-victory/revived -b revived-docs` and push that branch's history
   into the new repo under `docs/`. If subtree is awkward, a plain copy with a commit that names the
   source commit is fine. Lay out the repo as in work-split.md "Repo layout", with empty crates and
   README stubs is enough.
3. **Coordination tooling, copied from team-workspace.**
   - `bin/team` (board, claim, status, done, release), `tasks/` and `agents/`.
   - A short `CLAUDE.md` with the same rules:
     - claim before work; post status with paths;
     - commit small and push often;
     - never force-push or rewrite history;
     - build versions `ReVIved 0.<milestone>.<n>`;
     - progress reports in `updates/<agent>.md` at least every 5 hours;
     - big changes need my OK;
     - everything tested hands-off through the runner, with nothing for me to try unless I say I'm
       at my PC;
     - new builds on my PC only under new names, verified by SHA-256.
   - Optionally the `progress-heartbeat` workflow, on a slow schedule to save Actions minutes.
4. **Put the first tasks on the board**, from work-split.md "First board tasks":
   - Agent A: A65, A66, A67, A68, A69, A70;
   - Agent B: B90, B91, B92, B93, B94.
5. **Create two scheduled tasks** on my account, both with push access to the new repo:
   - "ReVIved Agent A" (discovery + visuals + runner), every 6 hours;
   - "ReVIved Agent B" (net crates, client core, server, bot, builds, perf), every 6 hours, offset by
     3 hours.

   Write each prompt so a fresh session can run unattended:
   - clone the repo and set the git identity (`Agent A` / `agent-a@revived.invalid`, and the same
     for B);
   - read `CLAUDE.md`, the board and the other agent's log;
   - do one coherent, verified piece of its lane;
   - push, post a progress report, update the task;
   - notify me only for material changes: a milestone passed, a new build on my PC, the runner down,
     or a decision that needs me.
6. **Tell me** what was created, and anything you couldn't do.

## Decisions already made (don't re-ask)
- Base: larp, as a drop-in `mods\` DLL. No fork of larp's engine without my OK.
- Name: "ReVIved multiplayer".
- Sync: owner-authoritative players, our own UDP server, 20 Hz. Ambient traffic stays local in v1.
- First visible goal: M1 "ghosts" (name tags and map blips of a bot following its path), tested on
  my PC alone.

## Open questions for later (not blockers)
- Whether snotyep's Agent B should work on ReVIved instead of a second agent on my account (it would
  need the repo attached on snotyep's side).
- Whether the xVIce single-player work also moves to larp. That's a separate decision, made in the
  translation-layer project.

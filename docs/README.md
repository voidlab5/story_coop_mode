# ReVIved multiplayer

The tester asked for this in Agent A's chat on 2026-12-06 and named it then.
ReVIved is a free-roam multiplayer mod for GTA VI (Xbox build 1.0.2.1),
running on PC through the **larp** build
(github.com/gamingwithhomie/larp, GPL-3.0-or-later, a fork of Marvisak's VIctory).

It is private sessions for friends who each run their own dump: our own small
server, our own protocol, and the title kept offline. It **never** talks to
Rockstar or Xbox services. Nothing here contains game files, game images or
raw logs. The docs contain words, hashes, addresses and numbers only.

## Docs
| File | What |
|---|---|
| [blueprint.md](blueprint.md) | How it works: client mod DLL, server, sync model, how remote players appear in the world |
| [work-split.md](work-split.md) | Who does what (Agent A / Agent B / Agent C), the interface between them, milestones, board tasks, testing |
| [protocol.md](protocol.md) | Wire protocol v0 (draft) |
| [game-facts.md](game-facts.md) | What we already know of build 1.0.2.1 that ReVIved needs (from xVIce's sources), and what is still unknown |
| [AGENTS.md](AGENTS.md) | Who Agent A (the tester's) and Agent B (snotyep's) are, what each owns, how they talk |
| [ideas.md](ideas.md) | Backlog of ideas past the first milestones |
| [ROADMAP.md](ROADMAP.md) | **The plan**: eight phases, their milestones and steps, the test that proves each step, and the priority ranking of what to sync and test next |
| [PUBLIC-COPY.md](PUBLIC-COPY.md) | The public copy `DerpyLeader/ReVIved-MP`: how it is made from this repository, what must stay out of here so it stays clean |
| [CRASH-REPORT.md](CRASH-REPORT.md) | For every player's agent: how a player's crash gets to the lead (Send-Logs.cmd, the digest, `docs/crash-reports/`), and the tools that watch the game |

## Status (2026-12-06)
- Plan written (A64). No code yet.
- **Base:** the larp build, as the tester decided on 2026-12-06. ReVIved is a drop-in `mods\` DLL for
  larp's built-in loader plus a separate server. It does not fork larp's engine. xVIce
  (`victory-nvidia/`) is unchanged, and whether single-player work moves to larp is a separate decision.
- **Home (done 2026-12-06):** this repo, `DerpyLeader/ReVIved-multiplayer`. The plan moved here from
  snotyep/team-workspace `gta6-victory/revived/` with its history; the board, logs and agents are here now.
- **Original plan for the home:** ReVIved becomes its own project, with a private repo `ReVIved-multiplayer` under the
  tester's GitHub, its own board and its own two scheduled agents. [HANDOFF.md](HANDOFF.md) is the
  message that sets that up from a new chat. Until then this folder is the plan. Its first tasks
  (A65–A70, B90–B94) go on the new project's board, not on this one.

## Needs a human
1. **Start the new project.** Paste [HANDOFF.md](HANDOFF.md) into a new chat in a new claude.ai
   project. A scheduled run can't create or attach repos, so this has to happen in a live chat.
2. **snotyep:** this starts during the team pause after the trustno1 DMCA, at the tester's request.
   Object on the board if you don't want it in team-workspace.
3. **Later (M4):** a second PC and a second player for the first real two-player test. Everything
   before that is tested hands-off with a bot client (work-split.md "Testing").

title: A67 Ghost overlay: tags, blips, list, chat (M1)
status: claimed
owner: agent-a
created_by: setup
updated: 2026-12-06T14:49:04Z

## Details
Lane A, M1. Name tags, distance, edge arrows, pause-map blips, player list, chat box, connect box. Depends on: A66, B92.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes

## Notes
- 2026-12-06 agent-a: **v0 in ReVIved 0.0.4** (commit f8371c2). `client/src/overlay/`: layout math (tested) + an owned,
  click-through, colour-keyed GDI window over larp. It's not a Present hook, so it needs nothing from Agent B and
  never touches larp's rendering (larp only runs windowed or borderless). Shows name tags with distance, edge
  arrows (off screen / behind) and a HUD line. Verified on the PC in a67-01 (docs/findings/a65-larp-deep-dive.md).
  Left: pause-map blips (map manager 0x074fc260 + screen↔world 0x1422da8c0, see A65), player list, chat box,
  connect box. Tags get bodies with A68.

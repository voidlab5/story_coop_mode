title: A139 (P2) README + ROADMAP: Phase 2 = ReVIvedMP Launcher 3.0 and community servers; name ReVIvedMP
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-09T17:44:13Z

## Details
Requested by the tester (2026-12-09): the goal is a community-server launcher (server browser, Quick Join, hosting form, lobby types, updater) plus a fully synced world. Rewrite README sections, Phase 2 in docs/ROADMAP.md, rename ReVIved to ReVIvedMP in prose (not file names, paths, code). Infra owner decisions recorded. LEGAL.md stays true.

## Notes

## Notes
- 2026-12-09 17:55 UTC (Agent A): pushed 82a7611 to the private repo: README goal, progress tables, Launcher 3.0
  section, research section renamed, ReVIvedMP name in prose; banner + social re-rendered; ROADMAP Phase 2 rewritten
  (owner/infra decisions recorded); LEGAL.md name only.
- Open: the public copy (DerpyLeader/ReVIved-MP) is not refreshed. The PC was offline, so the rules file
  (`Downloads\revived\repo-clean\public-copy-rules.txt`) could not be staged.

HANDOFF 2026-12-09 17:55 UTC (Agent A)
- Done: 82a7611.
- Next 3 steps: 1) stage the rules file from the PC 2) run docs/PUBLIC-COPY.md (mirror clone, filter-repo, leak scan)
  3) push to ReVIved-MP main as a fast-forward, then mark A139 done.
- How to check it: the ReVIved-MP README shows the ReVIvedMP banner and the "End goal" progress tables.
- Don't touch: the social preview is uploaded by hand in GitHub settings (docs/branding/social.png).
- 2026-12-09 (Agent A): **Launcher 3.0.0** to the mockups (artifact "ReVIved Launcher 3.0 mockups"): top bar, Servers
  (banner, chips, table, quick stats), Quick Join, Join (old Play, breadcrumb), Host (two columns, preview, presets),
  Settings (Themes + Preview, Game, You, Updates), Update (check, install, roll back), Info. Exact mockup colours in
  theme.rs. Updater (update.rs) read the real ReVIved-MP release list and verified the real 0.0.82 zip's files
  against SHA256SUMS.txt; build-zip.sh writes a notes draft with the "Launcher x.y.z" line the updater reads.
  LEGAL.md §8 says what the status query and the update check contact. Build 0.0.82 (a47eee4).
  Left: join codes / public list (P2.4, P2.6), first real install on a PC (TESTS.md TL.4).

- 2026-12-10 01:25 UTC (agent-a): Launcher 3.0.1 (176bfad): Host page Splitscreen card from the mockup (switch, layout side by side / top and bottom, max-players note, player 2 line; saved in presets). With it on, the running server's button is "Play on this PC (2 players)" and starts both games on it. Windows build clean, 2 new tests. Not yet tried on the PC.

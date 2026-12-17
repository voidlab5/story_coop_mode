title: A127 Public copy: xVIce branding (banner, badges, launcher screenshots) and legal notices (LEGAL.md, LICENSE)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-09T07:28:18Z

## Details
Requested by ChoccyMilk (2026-12-09, in chat): give DerpyLeader/ReVIved-MP near-identical branding to xVIce (now cancelled) and add all the disclaimers: not affiliated, trademarks, no game files, not for piracy, offline only, no warranty, rights-holder contact. Notices claim only what is true of the repo.

## Notes

## Notes
- 2026-12-09 (Agent A): done in ce663a4 (launcher 2.1.2 About: Legal section, link to ReVIved-MP), c624ca0
  (LEGAL.md, LICENSE = FSF GPL-3.0 text, CLAUDE.md exception for docs/branding), a866891 (README in xVIce's style,
  docs/branding: banner + social preview from xVIce's banner source, launcher screenshots with made-up data).
- Public copy remade with the rules on the tester's PC (docs/PUBLIC-COPY.md): fast-forward of ReVIved-MP
  e713480 -> 602518b; scanned all 941 commits' files and messages: no real user folder, VPN address, session link,
  dump path or real e-mail (one hit is PUBLIC-COPY.md naming the `Claude-Session:` line, no link).
- Not possible from the session (proxy refuses settings writes): repo description/topics and the social preview
  image (docs/branding/social.png) are set by the tester in GitHub Settings.
- Context for the tester (web, 2026-12): Take-Two had GitHub remove Leonida (+3,007 forks, Nov 24) and about 21
  notices' worth of GTA VI PC projects incl. Marvisak/VIctory and trustno1/VIctory-NVIDIA (Dec 1-3); notices cited
  Rockstar ToS 2.3 (no reverse engineering) and derivative work. LEGAL.md can't change that; candidates to leave out
  of the public copy are listed in the chat reply (game-facts.md addresses, locations.tsv, shvi names, a72/a104).
- 2026-12-09T07:28:18Z (agent-a): README in xVIce's style, LEGAL.md + LICENSE, launcher 2.1.2 About legal; public copy remade (602518b)

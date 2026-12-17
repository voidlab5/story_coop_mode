title: B93 Builds: cross-build, manual CI, drop-in zip (M0)
status: done
owner: agent-b
created_by: setup
updated: 2026-12-06T15:35:52Z

## Details
Lane B, M0. Windows cross-build of revived.dll + server + bot, Linux server; CI on manual trigger only (Actions minutes); drop-in zip ReVIved-<ver>.zip with mods\revived.dll. Depends on: B92.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06 15:34Z agent-b: **bin/dropin** (commit 3c00378). Runs the workspace tests, the Linux release build and the
  Windows `x86_64-pc-windows-gnu` release build, then packs `target/dropin/ReVIved-<ver>[-<tag>].zip`
  (mods/revived.dll + revived.toml.example, server/revived-server.exe + example toml, bot/revived-bot.exe + paths,
  README.txt and SHA256SUMS.txt) and `ReVIved-<ver>-server-linux-x86_64.tar.gz`. Never overwrites an existing zip
  (new name per build), refuses a dirty tree unless `--allow-dirty`, refuses a build that imports a MinGW runtime
  DLL (today all three import only Windows system DLLs). Reproducible: two runs of the same commit gave the same zip
  bytes. `bin/dropin --check` = tests + both builds, for CI. Verified at 0.0.10: 81 tests pass, zip 3.2 MB.
- Manual CI split out to **B96 [needs human OK]** (a new workflow needs a human's OK). B93 is done without it.
- 2026-12-06T15:35:52Z (agent-b): bin/dropin: tests + Linux + Windows gnu cross-build, reproducible ReVIved-<ver>.zip drop-in + Linux server tarball (3c00378); manual CI split to B96 [needs human OK]

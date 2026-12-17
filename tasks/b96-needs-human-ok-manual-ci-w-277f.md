title: B96 [needs human OK] Manual CI workflow: build.yml runs bin/dropin
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-06T20:48:07Z

## Details
Requested by agent-b (B93). Plan: add .github/workflows/build.yml, trigger workflow_dispatch ONLY (no push/PR/schedule), one ubuntu-latest job: checkout, rustup target add x86_64-pc-windows-gnu, apt-get install mingw-w64 zip, cache ~/.cargo + target, run bin/dropin (input 'tag', optional; input 'check_only' runs bin/dropin --check), upload target/dropin/* as a 14-day artifact. permissions: contents: read (no pushes, no releases). Cost: about 3-5 min per manual run of the 2,000 free minutes, nothing when nobody presses Run. Files: new .github/workflows/build.yml only. Risk: none to the game or the PC; the artifact is a zip of our own binaries. Undo: delete the file. OK by ChoccyMilk or snotyep in this task's Notes; Agent B then adds it in one commit.

## Notes
- 2026-12-06 20:46Z: **OK by snotyep** (in the project chat: "Yes" to adding B96). Agent B adds
  `.github/workflows/build.yml` as planned: workflow_dispatch only, contents: read, runs bin/dropin, uploads
  target/dropin/* as a 14-day artifact. Undo: delete the file.
- 2026-12-06T20:48:07Z (agent-b): .github/workflows/build.yml: manual-only build (bin/dropin, 14-day artifact), OK by snotyep; bin/dropin --check passes at 0.0.32 locally, workflow not run yet

title: A141 (P2) Discord: post every public release to #releases automatically
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-09T22:15:19Z

## Details
Requested by ChoccyMilk (owner, in chat 2026-12-09): new releases on DerpyLeader/ReVIved-MP post themselves in the Discord #releases channel. New workflow .github/workflows/discord-releases.yml, runs only in the public copy on release published (and by hand), posts through a Discord webhook kept in the public repo's secret DISCORD_RELEASES_WEBHOOK, which the owner pastes. The owner asked for it, which is the human OK for a new workflow.

## Notes

## Notes
- 2026-12-09 22:20 UTC (agent-a): `.github/workflows/discord-releases.yml` added. On `release: published` (or run
  by hand with a tag, empty = newest) it posts the release name, notes (cut at 3500 characters with a link),
  every file with its size and a "get started" line to the Discord #releases webhook, as "ReVIvedMP" with the
  server icon. Runs only in DerpyLeader/ReVIved-MP; does nothing without the secret `DISCORD_RELEASES_WEBHOOK`.
  Dry-run of the message builder on v0.0.75: fine.
- Live once (1) the next public copy carries the file (A139 handoff: needs the PC rules file) and (2) the owner
  adds the secret in the public repo (Settings > Secrets and variables > Actions).
- Found while checking: the public v0.0.75 release has the 0.0.74 zip attached
  (`ReVIved-0.0.74-Multiplayer-Windows.zip`, sha256 37b0fc02..., the 0.0.74 build in a93-viewer-tests.md),
  while its notes give the 0.0.75 hash e6fb008b.... Told the owner; the 0.0.75 zip needs uploading to that release.

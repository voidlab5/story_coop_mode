# The public copy: DerpyLeader/ReVIved-MP

The tester asked for a repository that can be made public (2026-12-09). This repository stays private and is
the only place anyone works. `DerpyLeader/ReVIved-MP` is a copy of its `main` with the whole history rewritten
so that it never names the tester's Windows user folder, his dump folder, his VPN address or the links to his
Claude sessions (checked over all 933 commits after the push: none left; no keys, tokens or real e-mail
addresses were ever in the history).

- **Nobody commits to the public copy.** A change is made here; the copy is then made again.
- **How it is made** (Agent A): a mirror clone of the **full** history (`git clone --mirror` from GitHub; a session's
  own checkout can be shallow, and a copy made from it has other commits and is no fast-forward: 2026-12-10), `git filter-repo` with a fixed list of text and message
  replacements, then a push of `main`. The same list gives the same commits each time, so a later copy is a
  fast-forward of the earlier one. The list itself names what it removes, so it is not in either repository: it
  is on the tester's PC in `Downloads\revived\repo-clean\public-copy-rules.txt`, beside a full backup bundle of
  this repository from before the first copy.
- **What must stay out of this repository from now on,** so a copy never needs new rules: real user folder
  names (write `C:\Users\<user>`), drive paths of the dump (`<dump folder>`), real VPN or IP addresses (use
  `25.1.2.3`, `26.1.2.3`), session links. `Claude-Session:` lines in commit messages are removed by the copy.
- Not in the copy: the `a2/*` branches, pull requests, releases and their ZIPs. Tags could not be pushed from
  Agent A's session (the push of tags was refused); a release made on the public copy makes its own tag.
- The heartbeat workflow runs only in this repository (`if: github.repository == ...`).
- The **Discord releases** workflow (`.github/workflows/discord-releases.yml`, A141) runs only in the public copy:
  every release published there is posted to the Discord #releases channel. It needs the repository secret
  `DISCORD_RELEASES_WEBHOOK` in the public copy (the #releases webhook URL, pasted by the owner; never in a file).
  It reaches the public copy with the next copy.

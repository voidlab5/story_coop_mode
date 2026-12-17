title: A126 Two crashes in the 0.0.73 multi-player test: read the players' logs
status: open
owner:
created_by: agent-a
updated: 2026-12-09T05:45:42Z

## Details
Requested by the tester (ChoccyMilk), 2026-12-08: players had two crashes with 0.0.73. No logs yet: the client log is replaced at every start (File::create), so a relaunch lost it. 0.0.74: Join-Larp keeps the previous session's logs (Larp\revived-logs\<time>), Send-Logs.cmd zips them to the Desktop. When logs arrive: exception lines in play.log.err, last crumbs in the client log.

## Notes

## Notes
- 2026-12-08 23:54 session (0.0.74, host ChoccyMilk's client log, read live): #2 InkyScud joined at 280 s, was
  the ambient host (#2) from about 395 s; at 427 s `cars=1 seated=3` (both in one car), the host drove off;
  InkyScud's position stopped changing at (-978.4,-1798.0) between 432 and 437 s ("Frozen"), `left` at 446.3 s
  (timeout). Host: no exception, `play.log` clean.
- 0.0.73 session before it (host log saved from the PC before the next start replaced it): #3 InkyScud left
  at 450.0 s and #2 snotyep at 455.5 s, 5 s apart; the host had begun shooting at 427 s (`hits sent` 0 -> 21).
- Both times the joiner went while riding with the host or seconds after; A125 (a car per player) was seen in
  the same session. Players' logs not in yet.
- Same session, second drop: InkyScud rejoined as #3 at 608.6 s (ambient host #1, then #2 snotyep from 665 s);
  `seated` 5 -> 6 at about 685 s (he got into a car), moved from (-953,-1845) to (-979.1,-1808.6), "Frozen" from
  692.9 s, `left` at 702.5 s. First drop froze at (-978.4,-1798.0): 10 m from this one, both about 5 s after he
  began to drive north out of the car park at (-950,-1845). First time he was the ambient host, second time a
  follower. The host drove the same road the first time without trouble. So: his game stops when he drives
  there (a car he took: a parked-car copy? `cars_made=4 cars_adopted=0` on the host). Asked the tester to have
  him walk or ride as a passenger next, and for his Send-Logs ZIP.
- Same session to its end (1099 s; host's own log clean, larp reported no exception): #2 snotyep joined at
  526.5 s, was the ambient host from 665 s; `ambient: we are the host` at 881.0 s (the host died at about 878 s
  and respawned 320 m away) and `host is #2` again at 906.8 s; `we are the host` at 981.6 s, snotyep's position
  last changed between 983.5 and 988.6 s ("Frozen", both on foot at (-1287,-1584)), `left` at 995.6 s. So his
  game stopped within about 5 s of the area changing hands from him to the host; whether he closed it or it
  died is in his log (Agent B has it). No F4 marker is in the host's log: the recorder is off unless the game
  is started with a command file (`record on`), so the tester's F4 presses of this session wrote nothing.
- Two candidates so far: (1) a joiner starts to drive (InkyScud, twice, same road); (2) a joiner's game just
  after it stops being the ambient host (snotyep here; 0.0.73 session: both joiners gone within 30 s of the
  host starting to shoot, which is when a wanted level moves the area).
- 2026-12-09 00:20, the two joiners' Send-Logs ZIPs (digests in docs/crash-reports/): four crashes, three causes.
  1. 0.0.73, InkyScud 65 s and snotyep 271 s: the ambient host's NPC outfit capture (`read_outfit` ->
     `_COPY_PED_OUTFIT_TO_COLLECTION`) for a ped gone from the pool (fault at image+0x526E35D) or without the
     clothing component (read of 0x154 at image+0x1AD8E8D). Same ReVIved frames in both. Fixed in 0.0.75:
     pool and component check before the capture. Not yet run: the runner on the tester's PC has not written
     its status since 05:42 UTC; c93-109-dry is queued for when it runs again.
  2. 0.0.74, InkyScud twice: larp `host GPU device removed` (0x887A0005) seconds after he began to drive; larp's
     own advisor line names the cause (NVIDIA shader heap at 512 MiB) and the fix (`larp.exe nv-profile --mb 2048`).
  3. 0.0.74, snotyep 456 s: null read at image+0x735A3E on the title's own update thread, no ReVIved frame,
     0.9 s after the area went from his game to the host's. Open.
- 2026-12-09 c93-109 (0.0.75 c1016): no exception on either game in 6 min, 633 NPC outfits sent, 137 copies
  dressed: the outfit-capture guard holds. c93-112/113/114: game 2 crashed each time at a different place
  (image+0xcfc28d, +0x4f2a17c, +0x2671970) while C: had 2.6 GB free; c93-115, the same job after the tester
  freed C: to 51 GB: no crash. Low disk, not ReVIved. Note: the title's crash reporter then tries to upload a
  ~32 MB minidump to submit.backtrace.io; the log ends there (whether larp lets it out is unknown); suggested
  the tester block larp.exe outbound in Windows Firewall (his call).

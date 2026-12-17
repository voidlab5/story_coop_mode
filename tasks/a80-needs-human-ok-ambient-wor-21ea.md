title: A80 [needs human OK] Ambient world sync: traffic and NPCs
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-07T13:44:38Z

## Details
From the two-PC test: ambient cars and pedestrians differ per PC. CLAUDE.md: syncing ambient traffic needs a human OK. Plan (draft): v1 host-authoritative within ~150 m of any player: the host's PC reports its ambient vehicles/peds (model, transform, velocity, ~5 Hz, capped count); joiners suppress their own ambient population near players and show the host's as puppets (same driving/nav code as player bodies). Protocol: new message type, new proto version (breaks 0.0.30 clients: a human OK item too). Risks: bandwidth (caps), CPU on the host, AI fighting puppets. Undo: off by default flag. Order: after A77-A79 and A70.

## Notes
- 2026-12-06T20:35Z (agent-a): **Human OK from the tester (ChoccyMilk) in chat:** approved as planned (host-authoritative traffic + NPCs near players, behind an on/off switch, protocol bump allowed). Order: after A77, A70, A78, A79.
- 2026-12-07T13:55Z (agent-a): claimed (tester's OK above). **Step 1, host side:** `RealGame::ambient_report` ->
  `dedicated::ambient_report`: ambient cars and on-foot human peds within 150 m of us or any player, nearest first,
  minus the local player and car and everything ReVIved made (bodies, their cars, parked/test cars); drivers and
  passengers are left out and their car gets DRIVEN; dead peds get DEAD. key = entity id & 0xffff, rot = yaw quaternion.
  Runner check a80-01-ambient-scan (REVIVED_TEST_AMBIENT_SCAN=1, DLL revived-0.0.48-a80scan.dll sha256 bf9d10c7…e185).
  Next: ambient_host (suppress our own traffic near players when not host: SET_AMBIENT_VEHICLE_DENSITY_CAP
  0xFA3FF61B2CBDA50C / SET_PARKED_VEHICLE_DENSITY_CAP 0xE0650B81A99AC517 from the SDK names) and ambient_apply.
- a80-01 (cpt3 save, 50 s): scan works, no crash; ~210 cars within 150 m (nearly all parked), up to 47 on-foot
  peds, 6 driven cars. **a80-02** (DLL revived-0.0.48-a80scan2.dll sha256 7586e7ab…e024): parked cars skipped
  (~190-200 per scan; they're placed the same on every PC), leaving 1-7 traffic cars + up to 50 peds, so a full
  report is ~48 and peds dominate. Next: prefer moving peds when over 48; then ambient_host/apply (needs the SDK's
  signatures for the density caps, folder access pending on the tester's PC).
- 2026-12-07T14:15Z (agent-a): **receiver (cars) in**: ambient_apply -> spawn the host's traffic cars (cap 24),
  steer them like A70 (velocity + gap closing, yaw rate), remove 1.5 s after the host stops sending them.
  ambient_host -> when another player hosts: per-frame density 0 (SDK: SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME
  0x6F1E15F3E06E2BBB, SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME 0x5E3FC76785AA9EBC; persistent
  SET_PED/VEHICLE_DENSITY_MULTIPLIER) + clearing our own moving traffic near us (2 cars / 0.5 s, REVIVED_AMBIENT_CLEAR=0 off).
  Peds are not applied yet: created peds need an outfit, which AmbientEntity doesn't carry.
- **a80-03-suppress** (revived-main thread): density natives had no visible effect (counts as a80-02; existing
  population stays). a80-05 retries in frame mode with clearing.
- **a80-04-echo-cars (REVIVED_TEST_AMBIENT_ECHO, DLL a80echo sha256 a0150d76…2bca): passed.** Our own traffic fed back
  as if relayed: 30 copies made, 23 removed as their originals left, 2-7 live at a time, error mostly 2-15 m
  (warps over 20 m), no crash.
- 2026-12-07T14:26Z (agent-a-2, second Agent A session, not editing A80 code): for an end-to-end run through the real
  wire, runner 0.3.11 (in runner\update, swaps in between jobs) takes `"ambient": true` in a job's `bot` (server
  `--ambient`) and per bot `"ambient_host": N` (`--ambient-host N`), with bins `revived-0.0.48-rel` (sha256 in
  tools/runner/jobs/a81-01). Loopback check here: host bot sent 200, a plain bot got 168 in 5 s. Note the bot's fake
  cars carry `model: 0`, which `ambient_cars_tick` skips, so a receiver job shows suppression but no cars until the
  bot can send a real model (Agent B's lane; ask for e.g. `--ambient-model HEX`). Client as host + a plain bot (bot log
  "got N") needs nothing new.
- 2026-12-07T14:40Z (agent-a): runner results, all on cpt3 save, no crashes:
  - **a80-05-suppress-clear** (frame mode, DLL a80clear sha256 5aeb7fb6…30bd0): moving traffic near us held at 0-2
    cars (4-9 without), 59 of our own cars cleared in 100 s. The game keeps spawning new ones (~0.6/s), so the
    density natives still look ineffective; clearing does the work.
  - **a80-06-host-e2e** (client hosts, server --ambient, runner 0.3.11 by agent-a-2; DLL a80e2e sha256
    44921966…8b66): **passed.** The client became host (#1); the plain bot logged `got` growing ~160 entities/s
    (7032 in 55 s); the client sent ~24 entities per report at 5 Hz.
  - **a80-07-recv-e2e** (bot `traffic` joins first and hosts 30 fake cars, model 0): **passed.** Client: host #1,
    suppression on, 49 of our cars cleared, **24 host cars spawned** (cap; model 0 -> nearest road model), none
    lost, car error up to ~25-34 m (the bot's 30 fake cars share one tight circle and collide; one tumbled in s60).
  - Not done: peds (need an outfit on the wire), driven cars have no driver ped, stand-in model for unknown models.
- 2026-12-07T14:55Z (agent-a): **peds.** Receiver (REVIVED_AMBIENT_PEDS=1, off by default): create the host's on-foot
  peds (cap 16), walk them with the bodies' nav task, warp > 8 m, kill on DEAD, remove 1.5 s after the host stops.
  - a80-08 (echo): 47 copies, 16 live, no crash. **a80-09: copies have 0 outfit items vs 45-57 on real peds**
    (created peds come undressed).
  - So the host now captures each reported ped's outfit once (game::AMBIENT_OUTFITS_OUT) and receivers dress copies
    from game::AMBIENT_OUTFITS_IN. **a80-10 (echo loops OUT -> IN; DLL a80dress sha256 9f41e3d6…418b): 23 of 36
    copies dressed** (23-53 items each, like real peds), no crash. The wire for it is **B111**.
- 2026-12-07T15:05Z (agent-a): drivers. Host reports one ped per driven car (at the car); receivers seat a ped copy
  that is within 3 m of a driven car copy (seat 0). a80-11: 1-3 drivers seated of ~8 driven copies; a80-12 (drivers
  bypass the 16-walker cap): 0-5; a80-13 (host ranks traffic before walkers): **larp crashed 12 s into the world**
  (title image +0x4f2a17c, read 0xfffa; no ReVIved frame in the backtrace), **the re-run a80-13b did not crash**
  (108 s, time_up), drivers 0-2. a80-14 adds counters for where drivers get lost.
  Seen in the crash log: the title's own crash reporter (Breakpad) prepares an upload to submit.backtrace.io; the log
  ends there as larp exits. Whether larp lets that through isn't known from here.
- **a80-14 (driver diag): every driven car copy has its driver seated** (driven_copies = drivers = 1-4 per sample,
  nearest ped copy 0.4-1.1 m, no seat refusals). Earlier low counts were just how few driven cars were around.
  Churn in a80-14 (108 s): 57 ped copies and 51 car copies made, 82 removed. a80-15 adds host stickiness
  (last report's entities rank 20 m nearer) to cut that.
- **a80-15 (stickiness): churn about halved**: 60 copies made / 35 removed in 108 s (a80-14: 108 / 82), no crash.
  Where A80 stands: host scan (traffic + drivers first, then walkers, sticky), receiver cars + drivers + dressed
  walkers, suppression + clearing of our own traffic. Waiting on B111 (ped outfits on the wire) for dressed peds
  across PCs, and on B110 for a release build. REVIVED_AMBIENT_PEDS stays off by default until B111.
- **a80-16 (clear our walkers too, REVIVED_AMBIENT_PEDS=1):** 319 walkers deleted in ~80 s, yet ~30 stay (was ~45):
  the game refills them. A treadmill, so walker clearing should stay off by default (it is: only with
  REVIVED_AMBIENT_PEDS). Found why the per-frame density natives do nothing: **the world tick runs ~6.5/s while the
  hook is called ~38/s** (a80-16: calls +193 per 5 s, suppress ticks +33). Job a87-01 counts why callbacks skip.
- **a80-17 (density natives every frame now, no clearing, 120 s):** no effect: ~48 peds and 3-8 moving cars as
  without suppression. So under larp these population natives (or our reading of their signature) don't limit
  spawning; clearing our own moving traffic (on by default while another player hosts) is what keeps cars single.

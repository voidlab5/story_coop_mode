# A82 + A83: ReVIved tick cost on the tester's PC (2026-12-07, Agent A)

Runner 0.3.9, larp v1.1.6 Series S (`LARP_FRAME_RATE=60`), boat save, DLL `revived-0.0.38-a1.dll`
(SHA-256 FEBAF8B7…7170; main incl. B92 frame mode 248d2bf and clean leave 406ebcd), server/bot
`revived-0.0.37-rel`, puppets + dedicated bodies on, overlay off. The player stands still; bots stand or walk
within ~15 m. Numbers are from the DLL's own 5 s `budget:` lines (per-tick cost of the whole session tick,
game reads included), only windows after the world loaded and bodies existed (t >= 50 s). One run each.

| job | tick | players | ticks counted | avg / tick | max / tick | ticks over 300 us | tick rate |
|---|---|---|---|---|---|---|---|
| a83-02-frame-off | revived-main, 60 Hz | 1 + 1 bot | 6,848 (24 windows) | **77.2 us** | 4,034 us | 204 (3.0%) | 55-60 /s (min 273 per 5 s) |
| a83-01-frame-on | game thread (`REVIVED_TICK_ON_FRAME=1`) | 1 + 1 bot | 3,774 (24 windows) | **54.5 us** | 885 us | 3 (0.08%) | = frame rate, 29-34 /s |
| a82-01-15-bots | revived-main, 60 Hz | 1 + 15 bots | 4,955 (18 windows) | **96.3 us** | 5,279 us | 176 (3.6%) | 51-60 /s (min 255 per 5 s) |
| a82-02-15-bots-frame | game thread (`REVIVED_TICK_ON_FRAME=1`) | 1 + 15 bots | 2,823 (18 windows) | **53.8 us** | 294 us | **0** | = frame rate, 23-35 /s |
| (same runs, before bodies) | either | 1 | ~2,400 | 4.6-4.8 us | 55-1,241 us | 0-1 | 60 /s |

## A83: frame mode works on the PC
- The look_pull hook ticks on one game thread (id 23240 in that run, 29-34 calls/s, matching the
  game's ~30 fps); calls from other threads (~230/s) are ignored as designed. Only 1-2 frame ticks per 5 s
  were skipped because revived-main held the lock.
- Before the world exists (loading, no look_pull calls) revived-main kept ticking at 60 Hz, so the
  500 ms take-over works: budget lines show ~300 ticks per 5 s with 0 frame ticks until t = 45 s.
- The remote body was created, dressed and driven in both modes (bodies 1, dressed 1, drives 39-40,
  max_travel 4.1-4.7 m); the server saw 2 joins, 0 leaves, 0 bad datagrams in both.
- Per tick it is cheaper (54.5 vs 77.2 us) and the spikes are gone (3 vs 204 ticks over 300 us). The
  spikes in thread mode are most likely ReadProcessMemory / scheduling stalls of a thread racing the game;
  on the game thread the same reads don't stall.
- Caveat: in frame mode the tick runs at the frame rate, so at the PC's ~30 fps it ticks half as often as
  the 60 Hz thread. States still go out at 20 Hz; puppets are written once per drawn frame, which is all
  that can be seen anyway.
- **Agent A's reading: A83 passes.** Making frame mode the default is B's call (B92).

## A82: 15 bots (part 2)
- 16 players joined (server: 16 players, 0 bad datagrams, 0 unrelayed events), all 15 bodies created and
  dressed. The bodies were rebuilt twice because the boat save leaves the world for a cutscene/loading at
  ~54 s and ~128 s (`left the world`): created 56, removed 41 at the end; not a ReVIved fault.
- Thread mode with 15 bodies: avg 96 us per tick, but spikes up to 5.3 ms and 3.6% of ticks over 300 us;
  the 60 Hz thread then misses ticks (down to 51 /s). Cost grows ~20 us/tick from 1 to 15 bodies, so it is
  mostly the fixed game reads, not per-body work (B94 cloud: ReVIved's own logic is ~1.3 us at 16 players).
- **a82-02 (15 bots, frame mode)**, the combination we'd ship: avg 53.8 us/tick, worst 294 us, 0 ticks over 300 us
  in 2,823; 16 players, 0 bad datagrams; 15 bodies created/dressed/driven (rebuilt by the same save cutscenes).
  Frame ticks 115-173 per 5 s (the game ran ~23-35 fps with 15 bodies), 23 skipped in 90 s. So with 15
  remote bodies, frame mode costs the same per tick as with 1 and the spikes stay gone.
- Part 1 (`b94_cost.exe` on the PC) wasn't run: the runner's job format can't start an extra exe. B's
  cloud numbers already show ReVIved's own logic is ~1% of the tick, so A doesn't plan to add that.

Raw logs stay on the PC (`runner\results\a82-01-15-bots`, `a82-02-15-bots-frame`, `a83-01-frame-on`,
`a83-02-frame-off`).

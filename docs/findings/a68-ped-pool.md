# A68: the ped pool, for puppets (Agent A, 2026-12-06)

Runner job a68-01-ped-pool: boat save, probe 0.0.4, 70 s in the world, no input. The pool was walked read-only
every 5 s. Numbers only.

## The pool (`[0x0abb6918]`; larp's fallback is `[0x0abbe7d8]`)
| Header field | Value seen | Meaning |
|---|---|---|
| +0x00 u64 | 0x100030000 | storage: peds are `storage + slot × elem` (fixed low addresses this run) |
| +0x08 u32 | 0x100 | element size |
| +0x0c u32 | 0x258 (600) | capacity (the probe read 4096 flags because the flag array runs on; 600 is the real size) |
| +0x10 u32 | 1 → 0x34 → 0x92 | count of live peds (rises as the world streams in) |
| +0x28 u64 | flags array | u32 per slot, occupied when `flag & mask == mask` (larp) |
| +0x30 u32 | 0x0001ffff | the occupied mask / index mask |

## What's in it
- The pool goes from 4 occupied slots at the first dump (43.6 s) to 56 at 48.6 s and 150 at 64.6 s, then 122–133.
- **The player is slot 1:** the ped at 0x100030100 is the same as `[LOCAL_PLAYER]`, type byte 3.
- The nearest other ped is 8.0 m from the player. 12 peds are within 37 m, some on the water (z ≈ −1) and some on
  higher decks (z ≈ 19–25).
- **Model info `[ped+0x20]` is shared by peds of the same model:** slots 41/42 and slots 5/6 have the same
  pointer. Its first 0x20 bytes hold 2 pointers and a constant, but no hash. The model hash is further in
  (to find, for `PlayerState.model`).

## For puppets (A68 plan)
1. Pick the nearest ambient ped that isn't the player, isn't in a vehicle, and is within ~50 m.
2. "Borrow" it: pin it so it isn't removed, stop its AI, drive its transform. **This is the first time
   ReVIved would write to game memory**, so it starts behind an off-by-default switch, in its own probe/test
   DLL, through the runner.
3. Alternative: find ped creation (the blueprint's second step) and make our own.

## Borrow test 1: writing the ped's transform (runner job a68-02, 2026-12-06 15:07 UTC, ReVIved 0.0.5)
`REVIVED_PUPPETS=1`: the client borrowed the nearest ambient ped. Every tick (60 Hz) it wrote the bot's position and heading into
ped+0x40..0x7f (rows + packed position) through WriteProcessMemory, after checking how far the ped was from the last write.
- **The game is fine with it:** 3,873 writes, 0 failed, no crash, 100 s in the world.
- **It doesn't stick:** after settling, 50–55% of writes found the ped put back, on average 9.0 m (max 11.8 m) from
  where we put it. larp ran at ~30 fps, so the game rewrote the rows on **every one of its frames**, from where it
  really keeps the ped. It's the same as xVIce found for the player: ped+0x70 is a copy. No borrowed body was seen
  under the bot's tag in the screenshots.
- Twice the borrowed ped was removed by the game (slot freed) and another was taken. The third pick was slot 0, which
  needs a look: slot 1 is the player, so slot 0 may be special.
- **Next (a68-03):** find the real copy. `REVIVED_TRACE_PEDS=1` (read-only, `client/src/game/trace.rs`, ported from
  xVIce's teleport discovery) traces walking ambient peds through their pool record, ECS components and two pointer
  levels, and logs the triples that move with them.

## Where a ped's position really lives (runner job a68-03, 2026-12-06 15:14 UTC, ReVIved 0.0.6, read-only)
The ped trace followed 6 ambient peds as they walked by themselves (46 peds within 60 m). It mapped each ped's pool record,
its ECS components (12–18 per ped) and two pointer levels (1,600–2,500 objects). It kept the f32 triples that moved exactly
as the ped did on every 0.7 s step. On 4 peds it got 4 steps:
| Copy (path from the ped) | Peds |
|---|---|
| `ped+0x70` (the packed position) | 6/6 |
| `[[comp6+0x1d8]+0x3d0]+0x30` | 6/6 |
| `[[ped+0xd8]+0xb0]+0x80` | 5/6 |
| `[[comp6+0x30]+0xa0]+0x30`, `+0xd0` | 3/4 full traces |
| `[[comp6+0x30]+0xa0]+0xc0` | 2/4 |
| `[comp21+0x38]+0x210` | 3/4 full traces |
| `[[comp6+0x4b8]+0x270]+0x170`, `[[comp5+0x160]+0x8]+0x30` | 1 each |
`[comp6+0x30]+0xa0` looks like a 4×4 matrix with its position row at +0x30, inside component 6: likely the physics
body the game copies into ped+0x70 every frame. One ped with 0 components (slot 14) had no copies at all.
**Borrow test 2 (a68-04, 0.0.7):** shifts these copies by the same amount as the ped before each write (as xVIce's
teleport does), skips slot 0, and records the local player's walk (`REVIVED_RECORD_PATH`) so the bot can replay a
path that follows the ground.

## Borrow test 2 (runner job a68-04, 2026-12-06 15:20 UTC, ReVIved 0.0.7)
The copies were shifted with the ped, but resolving them **on every write** cost ~70 ms a tick (budget NOT held). Our
tick runs on its own thread, so this didn't slow the game, but it cut writes to ~14 a second. Results:
- Put-backs fell to **24–29%** from 75 to 100 s in the world (with 70 ms between writes; test 1 was ~50% at 60 Hz, i.e.
  every game frame). So the copies matter. Later the "missing copies" count rose (pointer chains stopped resolving), and
  put-backs climbed back to ~60%.
- No crash, 0 failed writes, 5,565 copy writes.
- **Path recorded:** 599 points, 36 m of walking on the deck, z 5.9–8.0. It's now `bot/paths/boat-walk-1.txt`, so the bot
  follows the ground instead of floating round a 10 m circle (the tester noticed, 15:10 UTC).
- **a68-05 (0.0.8):** copy addresses cached, re-resolved every 500 ms; cost per drive and missing copies are now logged.
  The bot replays the recorded walk.

## Borrow test 3 (runner job a68-05, 2026-12-06 15:22 UTC, ReVIved 0.0.8)
- **Cost per drive:** resolving the copies (cached, every 500 ms) 16 µs; the ped's own rows 12–18 µs; **the copy writes
  ~65,000 µs**. `WriteProcessMemory` takes ~13 ms per write on the pages holding the physics copies, against a few µs on
  the ped's record. The likely cause is larp watching those pages (not confirmed). So only ~15 drives a second happened.
- **Put-backs 92–96%,** avg ~20 m: with 65 ms between writes, the game always wins.
- `[comp21+0x38]+0x210` was unresolvable most of the time; `[[comp6+0x1d8]+0x3d0]+0x30` was missing once.
- **The tester saw it (15:21 UTC):** a ped next to the player "glitching frame by frame". That's the borrowed ped being
  pulled between our position and the game's. It's the first visible effect of a puppet write.
- **a68-06 (0.0.9):** copy writes use a plain store after a `VirtualQuery` check (committed plain read-write pages only,
  otherwise skipped), so all copies can keep up at 60 Hz.

## Borrow test 4 (runner job a68-06, 2026-12-06 15:28 UTC, ReVIved 0.0.9) and where this leaves borrowing
- The plain store (`write_fast`, VirtualQuery: committed PAGE_READWRITE) was taken for every copy (5,260 written, none
  refused). Even so, the copies **still cost ~69 ms per drive**: so it's not WriteProcessMemory. Something makes
  every touch of those pages from our thread slow (a guess, not checked: larp watching or migrating them).
  Put-backs 99%, avg 8.6 m.
- **The tester saw it (15:26 UTC):** the borrowed ped (sometimes an animal: the pool holds animals too) shows at the
  puppet's spot for 1–3 frames out of ~100, and is "super glitchy".
- **Conclusion: driving a borrowed ped by writing memory from our own thread doesn't work.** Our writes do reach the
  picture now and then, so the data is right. What's wrong is the timing and who wins the frame.
- **Next, in order:**
  1. **Game-thread tick (B92 remainder):** a callhook on a once-per-frame title function. Writes then land between the
     game's update and its render on every frame, instead of racing it from outside. Needs the per-frame site (A66).
  2. **Ped creation (A68 step 3):** find the title's create-ped function and call it on the game thread with the
     player's model. The tester asked for exactly this (15:27 UTC: "grab the jason model maybe and just have two jasons").
     Changing a borrowed ped's model in memory won't work: a model change needs the game to load and rebuild the ped.
  3. Until then, skip non-human pool entries when borrowing (animals).
- `REVIVED_PUPPETS` stays off by default; nothing changes for a normal drop-in.

## Borrow test 5: writes from inside the game's frame (runner job a68-07, 2026-12-06 15:51 UTC, ReVIved 0.0.11)
`REVIVED_PUPPETS=1` + `REVIVED_GAME_THREAD=1`: the tick publishes the target; the `look_pull` hook (title worker threads,
~once a frame) applies it.
- **Put-backs fell to ~11%** (397 of 3,591 checks by 140 s, avg 7.9 m), from 95–99% when writing from our own thread.
- One apply that included the traced copies took 37 ms, so the safety switch turned copies off. The 89% that stuck
  came from the ped's own rows + packed position alone, written in the frame. The copies are slow to touch from anywhere,
  and aren't needed for most of the effect.
- 2,690 applies, 0 skipped busy. Tick budget held (avg 0.1 ms).
- **Next:** find what the remaining ~11% are (a once-a-second physics sync? AI?). Try writing at a later point in the frame,
  or only when the ped has moved off target. Clear the ped's AI so it stops walking off. Skip animals when picking.
  Then the title's create-ped with the player model ("two Jasons").

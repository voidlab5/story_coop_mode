# A72: what the Americas PS5 Menu tells us (Agent A, 2026-12-06)

The tester found a PS5 GTA VI mod menu: "Americas PS5 Menu" by XeMo, dated 2026-11-27. The copy is at
`C:\Users\<user>\Downloads\Americas PS5 Menu 2026-11-27`. This is static analysis only; nothing in the folder was run.
- `GTA6Menu.prx` is a fake-signed PS5 SELF with a plaintext x86-64 ELF inside it, built with clang/FreeBSD.
- `GTA6MenuLoader.elf` is its injector.
- `kstuff.elf` is a PS5 kernel exploit. It is not relevant here and was not opened.

**It targets the same patch as our dump.** The menu requires PS5 **01.002.001** and checks the eboot size, `0xE7C8000`,
turning every feature off on a mismatch. Our dump is Xbox **v1.0.2.1**, the same patch.

Data extracted to `tools/ps5menu/` (numbers and names only):
- `ps5_native_table_01.002.001.json`: the full native table, as `[hash, ps5_eboot_offset]` pairs.
- `ps5menu_locations.json`: 1,112 named teleport spots with coordinates.
- `scan_xbox_natives.py`: checks the Xbox exe for the same native hashes.

## 1. Doesn't carry over: hard-coded eboot offsets
Every engine-internal feature calls `eboot + constant`. Examples:
- clone ped: `+0x53a8d20`
- a "cheat table" of function pointers: `+0x9ece1d0`
- the script-thread array: count at `+0xe546310`, pointer at `+0xe546318`

The Xbox exe is built by a different compiler, so these addresses mean nothing there. They are useful only as a list
of **what exists** in the engine.

## 2. Probably carries over: the full native table (6,472 natives)
At rodata `0x2c860` the menu has a sorted array of 0x1948 entries, `{u64 hash, u32 eboot_offset, u32 pad}`. It
binary-searches this array to call natives by hash.
- The 41 GTA V–style names in the binary (`CREATE_VEHICLE`, `REQUEST_MODEL`, …) are unresolved stubs. Everything
  that actually works goes by hash.
- **0x2DFE46C8D8A0DAA1.** The menu's log line calls it `PLAYER_PED_ID`. A76 (ScriptHookVI SDK) names it
  **`GET_PLAYER_PED(player index)`** (the same result for player 0) and gives `PLAYER_PED_ID` as `0x6471F11FF69D8A77`.
- Used by the menu, named by A76:

  | Hash | A76 name | Where the menu uses it |
  |---|---|---|
  | `0x3BD903475A3C78C9` | SET_ENTITY_INVINCIBLE | god mode `(ped, int)` |
  | `0xEE3A097B6582F6EB` | TASK_WARP_PED_INTO_VEHICLE | warp-into-vehicle flow |
  | `0x2142081B5B71B7FE` | (not in A76) | "no vehicle" check |
  | `0x562E51A9867EED7D` | SET_VEHICLE_FIXED | vehicle repair |
  | `0x6C660BB25792A0F9`, `0x91D0AAF83DCF226A` | GET_ENTITY_COORDS, GET_ENTITY_HEADING | vehicle speed and heading test |

**Why it matters for A68 and A70.** In RAGE, native hashes are normally the same on every platform for a given patch.
If that holds here, finding the Xbox registration site gives us a native invoker. With it, we can:
- set coordinates through the game's own `SET_ENTITY_COORDS` path. That path is respected, unlike the raw writes
  that A68 borrow tests 1–4 lost.
- create vehicles and seat peds.

**Answered by A76 (2026-12-06):** 785 of the 816 natives that ScriptHookVI names for the Xbox build are in this
PS5 table, so the hashes are shared across platforms. The scan below is optional now. It is still useful for finding
the registration site. Run it on the tester's PC:
`python -I tools/ps5menu/scan_xbox_natives.py "<dump exe>" tools/ps5menu/ps5_native_table_01.002.001.json`
- Thousands of distinct hits mean the native set is the same, and the densest 1 MB region is where registration lives.
- A handful of hits mean the hashes are per-platform, and this section is moot.

## 3. Carries over as a technique: calling natives from outside a script
The menu's invoker shows how to call natives when the current thread isn't a script thread.
- **Call context:** `{.., return buffer @+0x10, args @+0x110 (8 bytes each), argc @+0x130}`, called as
  `handler(&ctx)`.
- **Borrowing a script thread:** if the thread-local "current script thread" is null, the menu walks the game's
  script-thread array (`{id, thread*}`, 16-byte stride). It skips threads whose state byte `thread+0x34c` is 7,
  sets the one it picks as current for the call, and clears it afterwards.
- **Which thread calls:** all native calls run on the game's frame. The menu drives them from a VideoOut flip/submit
  hook, its "FrameDriver". This matches A68 borrow test 5: writes from the look_pull frame hook cut put-backs from
  95–99% to ~11%. A native queue drained in that same hook is the natural next step.

## 4. Spawning peds: clone the player ("two Jasons")
- The menu has **no `CREATE_PED`**. Its only ped spawns, "Spawn clone of me" and "Ped cannon", call the engine's
  clone function directly with `(player_ped, 1, 0, 0, 0x21, …)`, which returns an entity handle.
- This is the "title's create-ped with the player model" that A68 planned. On Xbox it needs to be found:
  - through the native table, since the clone-ped native's handler is that function's wrapper; or
  - by looking for a function called with those constants.
- **Vehicles (A70):** the menu requests the model, polls until it has loaded (logging "timed out" on failure),
  creates the vehicle, then optionally seats the ped.

## 5. Cross-checks with our findings
The clone code reads the player ped at **forward +0x50/+0x54** and **position +0x70/+0x74/+0x78**. That is exactly
A66's layout, so the ped struct matches across PS5 and Xbox.

That makes the menu's other offsets worth trying on Xbox before reversing them ourselves. They are from its log
strings and are unverified on Xbox:
- `ped+0x7c` and `ped+0x7e`: int16s, scaled and added to the position when spawning the clone offset from the player.
- life-state transitions for god-mode revive.
- inventory `+0x10` and `+0x70`, and item-pool head.

## 6. Test data: 1,112 named locations
`tools/ps5menu/ps5menu_locations.json` gives `{name, x, y, z}` for banks, shops, safehouses, interiors, police and fire
stations and so on. For example, "Vice Civic Center" is at −915.0, 90.0, 2.9. These are world coordinates from the
same patch. Use them for runner teleport and screenshot tests, and as spawn points for the bot.

## Not useful
- The memory scanner/poker: a generic cheat-engine clone.
- Money, inventory and item-give code: single-player cheats.
- The overlay and fonts (`ui_assets.bin`, "XUIA" format): PS5 VideoOut-specific.
- NpManager calls: PSN online-state checks only. The menu does no networking of its own.

## Next
1. ~~Run the scan~~ Not needed now: A76 shows the hashes match. The scan only helps to find the registration site.
2. If the hashes match, find the Xbox native registration and write a native invoker in `client/src/game/`, drained
   in the look_pull hook. Try `SET_ENTITY_COORDS` on a borrowed ped (A68) and the clone native ("two Jasons").
3. If they don't match, use the "what exists" list in §1 and §4 to guide the hunt for the clone and create functions.

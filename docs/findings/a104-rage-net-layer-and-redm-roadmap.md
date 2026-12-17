# A104: is RAGE's network-object layer in this build? And the RedM-derived roadmap

Source of the questions: the project doc "How RedM Works Under the Hood, and What ReVIved Multiplayer Can Borrow
From It" (ranks 1-8). This file answers its "decisive open question" for our build and maps its ranks to tasks.

## The network-object layer: not usable in GTA6.Xbox.v1.0.2.1 (exe PE ts 1794606036)

Checked 2026-12-07 with `tools/analysis/natdis.py` and plain string search on the plaintext image.
- **No names.** Zero hits for CNetObjPed, CNetObjVehicle, CNetObjPlayer, netSyncTree, CPedSyncTree, netBlender,
  netObjectMgr, CNetworkObjectMgr, netGameEvent, WEAPON_DAMAGE_EVENT, REQUEST_CONTROL_EVENT, GIVE_CONTROL_EVENT,
  GAME_CLOCK_EVENT, DataNode, rlSession, snSession. (A master build has few strings, so this alone proves little.)
- **The NETWORK script namespace is 80 natives** (GTA V has several hundred), and the entity ones are empty:
  NETWORK_GET_ENTITY_IS_NETWORKED (0x4C14A70) writes 0 and returns without reading its argument;
  NETWORK_REQUEST_CONTROL_OF_NETWORK_ID (0x4C152B0) does nothing; NETWORK_HAS_CONTROL_OF_NETWORK_ID,
  SET_NETWORK_ID_EXISTS_ON_ALL_MACHINES, NETWORK_UNREGISTER_NETWORKED_ENTITY and
  _NETWORK_GET_PLAYER_OWNER_OF_NETWORK_ID have the same shape (18 of the 80 call no game code at all).
- **The player ones are single-player constants:** NETWORK_IS_PLAYER_ACTIVE -> fn 0x6382F0 = `player == 0`;
  NETWORK_IS_PLAYER_INDEX_VALID -> fn 0x4C1DD70 = `index < 32`.
- Not checked: whether dead network code still sits in the image without any script entry. Nothing points to it.

**Decision:** rank 8 (drive the game's own clones and blenders, as Cfx does) is closed for this build. ReVIved
keeps its own sync: bodies, cars and ambient copies made and steered by the mod. Re-check on any newer dump.

## The doc's ranks against ReVIved today

| Rank | Idea | State here | Next |
|---|---|---|---|
| 1 | Timestamped latest-wins snapshots, interpolation, velocity drive with bounded correction, forced idle | Snapshots and interpolation: core (Agent B). Forced idle and snap: A99 (verified standing). Height: A102 | **A103**: velocity drive on walking bodies (built, opt-in, to measure) |
| 2 | One owner per entity; driver owns car and occupants | Implicit: each player's client is the only source for its own body and car | Write the owner down in the server table when ambient ownership moves off the host (with rank 4) |
| 3 | Parked car gets one identity before anyone drives it | A101: host's parked cars copied (12/13 within 30 m). A95 open: a player's car still lands on a host car | Claim-on-enter: the car a player enters is matched to the parked copy by key, not by model and distance |
| 4 | Host-authoritative traffic, guest population off, per-entity hand-off, caps | A80: host traffic copied, guest traffic cleared; caps 24 cars/48 parked | Busy-road measurement; hand a car to the guest when only the guest is near it (needs B: ownership message) |
| 5 | Shooter proposes, server may veto, victim applies | A79/B108 in place; shots 144/144 | Server plausibility checks (B) |
| 6 | Death slow motion local | time_kept/time_blocked counters exist | Verify with two games: die in one, measure the other's body speeds |
| 7 | Server clock anchor, correct on drift only | A100 done: anchor + rate, corrected when 1 min off | The title's own clock barely runs in this save, so it is set every ~2 s: check for sky stepping |
| 8 | Engine-native route | Closed (above) | - |

Not copied: no Cfx source is used anywhere; A103 is written from the description of the idea only.

## A103 measured (c93-17, DLL c941 `0b568aa2…6f02`, two real games)

Host player walked 40 m and back at 1.0-1.5 m/s; the other game logged the body's distance from its player every
0.5 s (`track`).
- Velocity drive **off** (walk out): 21 moving samples, mean 0.51 m, median 0.45 m, max 1.43 m (the first 3 s),
  then 0.0-0.6 m. This is the A99 rule alone and is much better than c93-11 (1.3-2.3 m).
- Velocity drive **on** (the turn-around and walk back): 28 moving samples, mean 1.07 m, median 0.74 m, max 3.5 m,
  with two stretches at 2.4-2.7 m and 3.5-4.0 m that only ended with a snap. 490 velocity writes in that window.
- The two windows are not the same path (the "on" one contains the turn-around), so this does not prove the
  drive makes it worse, but it shows no gain: setting a ped's velocity does not hold against its nav task.
**Kept off by default** (`REVIVED_FOOT_VEL=1` / `footvel on` still there). The doc's version does it in a
pre-physics hook, which we do not have; that hook is the thing to find if this is retried.

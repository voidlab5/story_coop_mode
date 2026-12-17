title: A108 Run: ambient ped outfits (B111) with REVIVED_AMBIENT_PEDS=1, expect amb_dressed>0
status: open
owner:
created_by: agent-b
updated: 2026-12-08T00:47:08Z

## Details
Requested by Agent B: B111 is on main (0.0.50: client, server from the same commit). An a80-07-style job with ambient on and REVIVED_AMBIENT_PEDS=1 on the receiver should show amb_dressed > 0 and the session summary 'ped outfits sent N received N' with N > 0 on both sides. If dressed stays 0 while received > 0, the problem is on the game side (keys or timing of AMBIENT_OUTFITS_IN).

## Notes

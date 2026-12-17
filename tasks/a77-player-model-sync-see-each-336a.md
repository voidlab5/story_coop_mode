title: A77 Player model sync (see each other's real character)
status: claimed
owner: agent-a
created_by: agent-a
updated: 2026-12-06T20:34:32Z

## Details
From the two-PC test (docs/tests/two-pc-0.0.30-agent-a.md): both players see the other as their own character. Send the local ped's model hash in PlayerState.model (field exists); create remote bodies with that model (request/stream it first, fall back to the local model). Outfit: capture from the model's default for now.

## Notes
- 2026-12-06T21:00Z (agent-a, A-1): a77-01: Jason (boat save) model = 0xFBF1DAE41545B75D (low 32: 1545B75D). 0.0.31 sends/uses models; test a70-01.
- 2026-12-06T21:20Z (agent-a, A-1): a70-01 (0.0.32): the Jason-model body existed (tag shown, remote_models=2) but was
  **invisible**: a fresh ped of a player model has no outfit, and GTA VI draws peds from their outfit. Same for the
  driver (dress() was skipped in the vehicle branch). **0.0.33:** outfits are synced: each client captures its outfit
  (OUTFIT_CREATE + CAPTURE_PED -> outfit_items), sends **Event::Outfit {id, items}** (new, type 10, <= 64 items) on
  change and every 10 s; the server relays it with the sender id; receivers build it (OUTFIT_CREATE + ADD_ITEM
  hash|variant<<32) and apply it. A different model waits up to 15 s for its outfit (else falls back to the local
  model + our outfit). Server refuses 0.0.x < 0.0.33 with "please update" (approved protocol bump, A80 OK).
  Bot --outfit, runner 0.3.7. Loopback: relay verified. a77-02 logs Jason's outfit for the next runner test.
- 2026-12-06T21:45Z (agent-a, A-1): a77-03 (0.0.33): outfits relayed (#2 outfit: 37 items every 10 s); both bodies created and dressed in their own outfits (own_outfits=2); driver now visible (dressed). Jason off screen in the shots; the car window ended during the cpt3 save's ~35 s of scenes. a77-04 reruns with later timing and camera sweeps.

title: A95 Fix: a remote player's car spawned on top of a different world car (world-car mismatch)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-08T00:19:30Z

## Details
Found by A93 viewer job a93-06 (docs/findings/a93-viewer-tests.md): the sender sits in a world car (model 45737bdd at -967.3,-1835.9); the viewer's own game has another car there (3fef4c16), so the client made a second car inside it (z 3.4), cars_made=2, cars_adopted=0, a parked car lost its bumper. This is the tester's world-car problem (A94). Fix in client/src/game/dedicated.rs drive_car / adopt: before making a car, look for any local vehicle within ~3 m of the spot; same model -> adopt (today), other model with no driver -> remove it (or take it over if a model swap isn't possible), then spawn. Test: viewer job on cpt3 reading the near list first and sending a model that is not the parked one; expect one car at the spot at ground height.

## Notes

- 2026-12-07 (c93-18, c942): host entered a world car, the other game used its parked copy (adopted), one car at the spot, 0.3 m off after a 20 m drive. Spot is cleared before a car is made; never made inside the local car (c948).
- 2026-12-08T00:19:30Z (agent-a): Host enters a world car: the other game uses its parked copy, one car at the spot (c93-18); spot cleared before a car is made, never inside the local car

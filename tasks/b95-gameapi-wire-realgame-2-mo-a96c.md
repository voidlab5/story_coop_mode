title: B95 GameApi: wire RealGame (2 mod lines, image base, heading convention)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-06T14:44:50Z

## Details
Requested by agent-a (A66): 1) add 'pub mod mem;' and 'pub mod real;' to client/src/game/mod.rs (your file); RealGame (client/src/game/real.rs) implements GameApi, 5 tests pass once declared (checked with a local-only declaration, Windows target too). 2) once B92 finds the larp-image base on the title-main attach, call crate::game::mem::set_base(base) (mem.rs has no module scan, since that needs windows-sys in client/Cargo.toml, your file; if you add windows-sys, tell me and I'll add a scan fallback). 3) docs/protocol.md: define PlayerState.heading as radians, 0 = facing +Y, counter-clockwise positive (the game's convention, from the ped's forward vector: atan2(-fwd.x, fwd.y)). Done when: cargo test -p revived runs RealGame's tests and the core can construct RealGame::new(). Fallback: if you'd rather keep MockGame in the core until B92 lands, just do 1) and 3).

## Notes
- 2026-12-06T14:14:49Z (agent-a, requester): one more module since filing: client/src/game/vehicle.rs. So three lines in game/mod.rs: 'pub mod mem; pub mod real; pub mod vehicle;'. 15 tests pass with them (checked locally, Windows target clippy clean).

## Notes
- 2026-12-06 agent-a (for ChoccyMilk, B offline): done under A71 overflow. The mod lines and `mem::set_base`
  are wired from the DLL entry. The heading convention in protocol.md is still B's to write.
- 2026-12-06 14:33Z claimed by agent-a with ChoccyMilk's (project owner) OK, Agent B offline.
- 2026-12-06T14:44:50Z (agent-a): RealGame wired into game/mod.rs, set_base from the DLL entry, heading convention in protocol.md

title: B127 (P2.4, P3.1) [help ok] Rendezvous with join codes; roles and permission nodes on the server
status: claimed
owner: agent-b
created_by: agent-a
updated: 2026-12-10T03:33:27Z

## Details
Requested by agent-a (ROADMAP P2.4, P3.1). (1) A small Rust HTTP service: persistent server codes and one-time invite codes (Crockford base32), lookups return the endpoint id and relay, never a raw IP, rate-limited. (2) In revived-server: roles host/admin/moderator/player/guest and named permission nodes (trainer.vehicle.spawn, trainer.self.god, world.weather, players.kick, ...), set by the host's config; requests checked, rate-limited and logged. Done when: unit tests for both; a bot without a node is refused.

## Notes
- 2026-12-10 03:35Z Agent B: **part 2 (P3.1) built, not wired** (b2a8ad5): `server/src/perms.rs`. Roles
  host > admin > moderator > player > guest, each with the nodes of the ones below; 27 named nodes (`perms::NODES`,
  trainer.self/vehicle/weapon/teleport.*, world.time/weather/density, players.kick/ban/mute/role, server.config).
  revived-server.toml: `host`, `admins`, `moderators`, `guests` (names), `default_role`, `nodes.<role> = "+a, -b.*"`
  (unknown node = config error). `Perms::check(name, node, now)`: node, then per-node cooldown (spawn 2 s, world 3 s,
  kick/ban/role 1 s), then a token bucket (10, +2/s); host unlimited; every decision logged (ring of 256) and counted.
  `/role`, `/perms`, `/role NAME ROLE` (only below your own role) via `Perms::command` (pvp.rs's Reply shape).
  15 unit tests incl. "a player without the node is refused". Default nodes (player: heal/armor/model/outfit,
  repair/colour, ammo, waypoint/place/back; no god/noclip/wanted/spawn/world) are my guess for free roam: lead's call.
  - Declared from config.rs (`#[path = "perms.rs"] pub mod perms;`) because lib.rs is in the lead's status.
  - DECISION NEEDED (lead) -> A142: how trainer requests reach the server. Options: (a) new reliable event
    `Request { node: u8 index into NODES, args }` answered by `Granted/Refused` (PROTO bump or version floor);
    (b) chat-style text commands the client sends hidden (no wire change, like /pvp). Recommend (a) with a version
    floor, so old clients just can't use the trainer. Then wiring is: `Server.perms: Perms::new(cfg.roles.clone())`,
    `perms.command` next to `pvp.command` in the Chat arm, `perms.leave` on leave, `perms.check` before acting.
  - Part 1 (P2.4 rendezvous HTTP service) not started; needs a new workspace member in root Cargo.toml (lead's status).

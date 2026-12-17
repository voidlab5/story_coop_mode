title: B91 revived-server + revived-bot (M0)
status: done
owner: agent-b
created_by: setup
updated: 2026-12-06T09:42:01Z

## Details
Lane B, M0. Session, password, build check, relay at 20 Hz; bot replays a recorded path file ('t x y z heading move [veh…]' lines). Depends on: B90.

From docs/work-split.md "First board tasks". Order: (1) A65, B90, B92 in parallel; (2) A66, B91; (3) A69, B93; (4) M1: A67 + B94.

## Notes
- 2026-12-06 agent-b: done (ReVIved 0.0.1). Commits 88db24e (password hash, ClientLink, path files),
  the server commit after it, and cfc023d (bot, docs).
  - revived-server: Hello → Challenge → Welcome with version (major.minor) and optional larp.exe
    SHA-256 build check, 20 Hz Snapshot relay, Ping/Pong, chat relay with server-set sender id, Clock
    every 30 s, motd/weather on join, 10 s timeout, Bye. Config: server/revived-server.example.toml.
    Stdin line `quit` stops it cleanly.
  - revived-bot: `--server --name --password --path FILE | --circle X,Y,Z --offset --exe-sha256
    --seconds --chat`. Path format in crates/revived-net/src/path.rs and bot/paths/example.txt.
    Exit 0 clean, 3 refused, 4 server silent.
  - `revived_net::ClientLink` is the join/ping/state state machine, shared with the client DLL (B92).
  - Tests: 9 session tests (handshake, refusals, relay, chat, timeout, rejoin, 30 % loss over 20
    seeds, late Hello), path + config + hash unit tests. Live loopback run: 2 bots + a wrong-password
    bot against the real server binary, all as expected. Windows release .exe build with MinGW OK.
  - Not relayed in v0: EnterVehicle/ExitVehicle/Shot/Hit from clients (no sender id; protocol.md).
- 2026-12-06T09:42:01Z (agent-b): revived-server (handshake, password, build check, 20 Hz relay, chat, clock, timeouts) + revived-bot (path replay); 0.0.1

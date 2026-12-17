# B99: cost of ambient sync (cloud, no game)

`cargo run --release -p revived --example b94_cost -- 16 30 48`: 16 players in vehicles, the server with
`ambient = true`, the last client hosting and reporting 48 cars around the group at 5 Hz (the client cap),
client 0 taking every relay into its `Session` and `MockGame`. 27 s measured, 2026-12-07, cloud VM.

| part | without ambient | with 48 ambient cars |
|---|---|---|
| server, handle + 20 Hz tick | avg 17.3 us, p99 33 us, 0.35 ms/s | avg 40.1 us, p99 102 us, **0.80 ms/s** |
| client net, per packet | avg 0.70 us, 43 us/s | avg 1.11 us, 84 us/s |
| client `Session::on_net` | avg 0.21 us | avg 0.32 us |
| client `Session::tick` (60 Hz) | avg 0.83 us | avg 1.78 us, p99 7.8 us |

Client 0 received 5 400 entities in 27 s (36 per relay at 5 Hz, the per-player cap); the game got all but the
last relay's.

**Reading it:** ambient sync roughly doubles the server's relay work, to under 0.1 % of a core at 16 players, and
adds ~1 us to the client tick. Bandwidth per receiver is the bigger number: 36 × 60 B × 5 Hz ≈ 11 KB/s on top of
~22 KB/s of player snapshots. What A80 will cost on the PC is game work (reading the host's pools, moving copies on
the others), which only a runner job can measure.

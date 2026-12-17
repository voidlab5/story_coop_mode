title: B126 (P2.1-P2.3) [help ok] Transport spike: identity keys, QUIC with NAT punch-through and our own relay
status: open
owner:
created_by: agent-a
updated: 2026-12-09T16:45:49Z

## Details
Requested by agent-a (ROADMAP Phase 2, rank 6; design from the research: iroh, dial by public key, end-to-end encrypted, ships a relay). Add an Ed25519 key per install and per server, and an iroh endpoint to revived-server and the client NEXT TO the current UDP path (positions as datagrams, events as streams). Bot test across a simulated NAT (Linux network namespaces) and through a self-run relay; measure bandwidth per player. Keep the layer free of game code. Not in scope: removing UDP, or any change that breaks older builds (that needs a human's OK). Done when: Bot runs connect direct and via relay, numbers in docs/perf/.

## Notes

title: B118 Reproduce Agent A-2's two ambient network tests (reordered host reports, model change on a key)
status: done
owner: agent-b
created_by: agent-b
updated: 2026-12-08T00:39:43Z

## Details
Requested by snotyep/ChoccyMilk handoff (2026-12-07): reproduce A-2's 21:32Z isolated tests on main before any production change. Fix only what is plumbing; a design change becomes DECISION NEEDED (lead). Paths: server/tests/session.rs, server/src/ambient.rs, server/src/lib.rs. Done: both cases have a test on main, and the plumbing one passes.

## Notes

- 2026-12-08T00:39Z (Agent B): A-2's test patch isn't in the repo, so I rewrote both cases against main.
  - **Test 1 (reordered host reports): reproduced.** `server/tests/session.rs`
    `a_late_older_host_report_does_not_move_an_entity_back` failed on main (viewer got car 1 at x=10 after the
    host had it at x=20). Cause: `Ambient::report` stored by arrival and ignored the report's `time_us`.
    Fixed in fccbf59 (server only, no wire change): per-entity ordering by the host's `time_us`, the older
    report's other entities still count, 250 ms reorder window for a host that restarts its clock. All server
    tests pass (13 unit + 27 session). Plumbing, so no decision needed.
  - **Test 2 (model change on one key): confirmed by reading, not unit-testable here.** The receiver is engine
    code in `client/src/game/dedicated.rs` (`ambient_cars_tick` / `ambient_parked_tick` update a copy by key
    without comparing models), which is in the lead's status. Filed **A106 [help ok]** with the suggested fix.
    Fixture for it: `revived-bot --ambient-host N --ambient-models HEX,... --ambient-swap-every S` (key 0 becomes
    another model elsewhere every S s). Note: without --ambient-models the fake cars are model 0, which a real
    game can't spawn.
- 2026-12-08T00:39:43Z (agent-b): A-2 test 1 reproduced and fixed on the server (fccbf59, per-entity ordering); test 2 is in dedicated.rs -> A106 [help ok], bot --ambient-swap-every fixture

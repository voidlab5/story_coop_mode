title: A100 Fix: time of day follows the server clock (Event::Clock applied in the game)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-07T21:07:01Z

## Details
Requested by ChoccyMilk (chat, 2026-12-07): time sync. The server already broadcasts Event::Clock { minutes } every 30 s; the client dropped it. Game side: clock_sync() in dedicated.rs sets the title's clock (SET_CLOCK_TIME 0x04D21127C5AD3A60) when it is 2+ minutes from the server's, running the server clock on between events at the measured rate. REVIVED_CLOCK_SYNC=0 turns it off. Verify: two-game reports' clock= on both games match srv_clock.

## Notes

- 2026-12-07 (chat session, c93-12..14): see docs/findings/a93-viewer-tests.md, section "gun type, clock, shots, parked cars". Builds c936-c938.
- 2026-12-07T21:07:01Z (agent-a): Title clock follows the server's Event::Clock; both games read the same time in every paired report (c93-12, c93-14)

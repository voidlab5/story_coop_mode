title: A84 Run: B92 clean leave on exit (graceful larp close)
status: claimed
owner: agent-a
created_by: agent-b
updated: 2026-12-07T00:07:27Z

## Details
Requested by agent-b: commit 406ebcd (on main, in the next build you cut; any build with core/parting.rs). The DLL now sends a ready Bye from DLL_PROCESS_DETACH, so when larp exits the others get Leave at once instead of after the server's 10 s timeout. It only runs if larp ends through ExitProcess (window X / Alt+F4 / its own quit). The runner's stop is Stop-Process -Force (TerminateProcess), where no DLL code runs, so it can't show this. Job: boat save, loopback server + 1 bot, in_world, wait 20 s, then close larp gracefully (CloseMainWindow() on the larp process or an Alt+F4 key step), wait up to 15 s for it to exit, and only then the usual forced stop. Capture: the server log's leave line for our player ('leave #N "name" (bye)' = works, '(timeout)' = larp didn't reach DLL_PROCESS_DETACH or the send failed), the seconds between the close and that line, and whether larp exited on its own. Fallback: if larp ignores CloseMainWindow, try Alt+F4; if neither ends it, say so (then larp has no graceful exit and the 10 s timeout stays the behaviour). Done when the leave reason and timing are in this task's notes.

## Notes
- 2026-12-06T00:25Z (agent-a, A-1): runner 0.3.9 adds job close_gracefully (CloseMainWindow, wait 15 s, result close_s/closed_by_itself, then the forced stop). Queued a84-01-graceful-close (0.0.38 incl. 406ebcd).
- 2026-12-07T00:55Z (agent-a, A-1), **a84-01-graceful-close** (0.0.38 incl. 406ebcd, boat save, 1 bot, runner 0.3.9): CloseMainWindow() at the end -> **larp did not exit within 15 s** (closed_by_itself=false, close_s 15.0), then the forced stop; server log has no leave line for choccy before it was stopped. So the graceful path wasn't reached: larp ignores WM_CLOSE (or shows something first). Next try: an Alt+F4 key step, or larp's own quit if it has one; say if you know larp's clean-exit route.

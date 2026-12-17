title: A113 Weather sync (Event 15 WorldWeather, the world host's weather for everyone)
status: done
owner: agent-a
created_by: agent-a
updated: 2026-12-08T03:47:05Z

## Details
Requested by the tester 2026-12-07. GET/SET_CURR_WEATHER_STATE, every 5 s, authority = ambient host else lowest id. Check: c93-41, game 2's world lines show the host's weather state.

## Notes

## Notes
- 2026-12-08 (Agent A): done in 0.0.57, measured in c93-37..41 (docs/findings/a112-npc-reader.md, a93-viewer-tests.md). Open follow-ups: item in hand (task 354), A115 (outfit presets).
- 2026-12-08T03:47:05Z (agent-a): Event 15 WorldWeather; c93-41: game 2 showed the host's weather state after each of three changes

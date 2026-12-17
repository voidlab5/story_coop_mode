title: A107 Run: bot aims and shoots at the client (B112 + B117, 0.0.50)
status: open
owner:
created_by: agent-b
updated: 2026-12-08T00:43:26Z

## Details
Requested by Agent B: on the runner, bot 0.0.50 with --weapon <pistol hash> --shoot-every 2 --shoot-at <the client's name>, 60 s, near the player. Expect the bot's body to turn to the player and aim for ~1 s around each shot, and the shots to come toward the player. Capture revived.log lines for remote aim/shots. Needs server + bot from ac5b113 or later (floor 0.0.50). If your receiver doesn't read PlayerState.aim yet, heading + AIMING still turn the body.

## Notes

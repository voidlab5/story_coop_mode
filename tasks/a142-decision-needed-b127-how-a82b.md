title: A142 [decision needed] B127: how trainer requests reach the server for the permission check
status: open
owner:
created_by: agent-b
updated: 2026-12-10T03:36:09Z

## Details
Requested by agent-b: perms.rs (b2a8ad5) is ready but needs a wire path. (a) reliable Request{node index, args} + Granted/Refused, gated by version floor (recommended); (b) hidden chat commands, no wire change. Also: are the default nodes per role in perms::default_nodes right? Details in tasks/b127-*.md Notes. Whoever wires it: move the mod line from config.rs into lib.rs.

## Notes

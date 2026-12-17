# The F8 menu redesign (A143)

The design is the tester's canvas "ReVIvedMP in-game menu" (claude.ai Design artifact, 2026-12-09): a GTA-style
side menu with a header, page title and row counter, rows of five kinds, a description box, key hints, a preview
panel for the loadout and the character, and the launcher's five themes plus Classic. **It replaces the F8 menu
of 0.0.82** (the text block in `client/src/game/menu.rs` shown by `root.debugMenu`). Every feature on the canvas
is planned below. Each row says how it is built and whether it can be built now or needs research first.

**0.0.91 (c93-127-dry):** the panel draws in game (Original and Slate themes seen), pages open and go back, the
run speed slider and armor work (armor filled to 100), search filters. Typing also reaches the game until A144.

Status: ✅ built · 🔨 build now (known commands) · 🔬 research first (named below) · 🔒 needs P3.1 roles/server rules.

## How it is drawn and driven

- Drawn in the name-tag movie (`client/src/overlay/nametags/Main.hx` → `tags.gfx`), as the old menu was: a new
  `MenuPanel` (Graphics rectangles and TextFields, DejaVu, no bitmaps) fed by `root.menu2(...)` from Rust with
  the visible page only (title, counter, up to 12 rows, description, toast, footer, theme colours, side, size).
  `root.debugMenu` stays for the old text menu until the new one has passed a test.
- The menu tree, navigation and every row live in Rust (`client/src/game/menu.rs`, rewritten): pages of rows,
  a stack for Back, the selected row per page, a search string. Rows: sub-page (›), toggle (on/off), list
  (‹ value ›), slider (bar), action, locked (greyed, with the reason), plus a right-hand value, a NEW badge and a
  favourite star. Actions still go to the trainer (`trainer.rs`) as `menu::Action`s.
- Keys: F8 open/close; ↑ ↓ move (hold: repeat; Shift: 10); Enter select; Backspace back; ← → change a list or
  slider; F search on pages that have it; Shift+Enter favourite/save. "Classic" layout keeps F7/F9/F10/F11/F6.
  🔬 While open the game must not also see those keys (Enter gets into cars, arrows move the phone):
  `DISABLE_CONTROL_ACTION` (F863094301664992) is in VI, but VI's control ids are not known yet.
- Settings are saved in `revived-menu.toml` next to the DLL (theme, selected-row style, side, size, sounds,
  layout, hotkeys, favourites, saved spots, saved outfits, saved loadouts). Nothing goes to the server.

## Every feature on the canvas

### Shell and settings
| Feature | How | Status |
|---|---|---|
| Panel: logo header, "MULTIPLAYER MENU", page title, row counter, 12 visible rows with scrolling, description box with accent rule, key-hint footer, toast line | `MenuPanel` in Main.hx | 🔨 |
| Five row kinds, locked rows with reason, value text, NEW badge, favourite star | Rust rows + panel | 🔨 |
| Themes: Original, Slate, Daylight, Leonida dusk, Warming; default follows the launcher | colours sent with each page; default read from the launcher's `launcher.toml` theme | 🔨 |
| Selected row: ReVIvedMP or Classic (Rockstar's white bar) | panel | 🔨 |
| Menu side left/right, size 90/100/115 % | panel position and scale | 🔨 |
| Sounds: the game's own menu sounds on move/select/back | 🔬 `PLAY_SOUND_FRONTEND` is not in the SHVI list; find VI's frontend sound command and sound names | 🔬 |
| Controls: Arrows and Enter, or Classic F6–F11 | both read every tick | 🔨 |
| Open from a controller (hold RB + Left) | 🔬 XInput read in the DLL, or the game's control ids | 🔬 |
| Any toggle or action on its own hotkey | saved bindings, checked every tick | 🔨 |
| Search (F): type to filter vehicles, models, places | letters read while the menu has the search open | 🔨 (needs the key-blocking research to stop the game typing too) |
| Mouse clicks on rows | 🔬 the cursor is the game's; show it and map clicks to rows | 🔬 |

### Players
| Feature | How | Status |
|---|---|---|
| List: name, ping, host mark; description: on foot/driving/passenger, distance, PvP state | peers + PvP state the client already has | 🔨 |
| Teleport to them | exists | ✅ |
| Get into their car (locked "Not in a car" when on foot) | exists | ✅ |
| Set a waypoint to them | `_SET_NEW_WAYPOINT` (43D5F41AED047FF0) | 🔨 |
| Spectate (admins only) | 🔒 P3.1 + 🔬 script camera commands (`CREATE_CAM`, `RENDER_SCRIPT_CAMS` not in the SHVI list) | 🔒🔬 |

### Self
| Feature | How | Status |
|---|---|---|
| God mode, Never wanted, Heal | exist | ✅ |
| Wanted level 0–5 stars | 🔬 no SET_PLAYER_WANTED_LEVEL in the SHVI list; read the wanted system (A116 knows the level) | 🔬 |
| Armor (fill) | `SET_PED_ARMOUR_IN_SLOT` (C3357AF4A6E5DEC9) + `GET_PED_MAX_ARMOUR_IN_SLOT` | 🔨 (slot ids to confirm) |
| Noclip, locked 30 s after a player shot you | move the player by the camera each frame, collision off, `FREEZE_ENTITY_POSITION` (294E68AB82610485); the lock needs hits-taken time (exists) | 🔨 |
| Super jump | 🔬 no super-jump command in the SHVI list; maybe an upward velocity on jump | 🔬 |
| Run speed 1.0×–2.0× | `SET_PED_MOVE_RATE_OVERRIDE` (5AF5C62EF7A407F0) | 🔨 |
| Infinite stamina | `RESET_PED_STAMINA` (38FC39F2C9AEC500) every second | 🔨 |
| God/noclip/wanted-clear refused while PvP-active | P3.10 | 🔒 |

### Appearance
| Feature | How | Status |
|---|---|---|
| Model by list; back to my own character | exists | ✅ |
| 100 named presets in 10 groups | 🔬 a curated table of 100 model hashes with names (the game has no names for ped models); built from looking at models in game | 🔬 |
| Every game model, by hash | the model list the trainer already reads | 🔨 |
| Outfit editor: Hat, Glasses, Mask, Top, Jacket, Gloves, Legs, Shoes, Bag, style and colour per slot | 🔬 VI dresses peds with item hashes (A114/B111 outfit items), not GTA V component numbers: which items fit which slot of which model is unknown | 🔬 |
| Randomize | 🔬 with the outfit research | 🔬 |
| Save this outfit / saved outfits (model + items) | the outfit items we already capture for sync, saved to the menu file; applied as copies are dressed | 🔨 |
| Preview of the real model, Q/E turn, wheel zoom | 🔬 render a ped into the menu (the game's own character-preview screen or a second camera) | 🔬 |

### Vehicles
| Feature | How | Status |
|---|---|---|
| Spawn by category, replace the last one | exists | ✅ |
| Search | with the search box | 🔨 |
| Favourites (Shift+Enter) at the top | menu file | 🔨 |
| Repair | exists (`SET_VEHICLE_FIXED` 562E51A9867EED7D is also known) | ✅ |
| Colours and parts | 🔬 a car's look is one preset hash (A114); which presets each model has is unknown | 🔬 |
| Names from the game itself | `GET_DISPLAY_NAME_FROM_VEHICLE_MODEL` (18E48FD30685E9FA) + label lookup | 🔬 (label lookup) |

### Weapons (loadout)
| Feature | How | Status |
|---|---|---|
| Two sidearms, two long guns, one throwable, one melee, parachute and armor, from GTA VI's 53 guns by their real names | give by hash exists (test command `weapon`); 🔬 the hash of each named gun and where the game keeps the names | 🔬 |
| Equip this loadout (replaces what you carry, ammo filled) | 🔬 remove-all and ammo commands | 🔬 |
| Save as a loadout / saved loadouts | menu file | 🔨 (after the names) |
| Attachments and tints per gun | 🔬 no weapon-component or tint command in the SHVI list | 🔬 |
| The server can limit any slot | 🔒 P3.1/P3.6 | 🔒 |

### Teleport
| Feature | How | Status |
|---|---|---|
| Map waypoint (in a car you go with the car) | exists | ✅ |
| To a player | exists | ✅ |
| Places (1,112, searchable) | the places list exists (`presets.tsv`); search with the search box | ✅ list, 🔨 search |
| My saved spots (Shift+Enter anywhere) | menu file | 🔨 |
| Back to the last spot | position kept before each teleport | 🔨 |
| Coordinates (type X, Y, Z) | with the search box's typing | 🔨 |

### World (host and admins only)
| Feature | How | Status |
|---|---|---|
| Time, weather, traffic for everyone | sync exists (A113); `SET_CLOCK_TIME` 04D21127C5AD3A60, `SET_WEATHER_TYPE` 01F6A4A5A6E8B0E5 | 🔒 P3.1/P3.8 |

### PvP
| Feature | How | Status |
|---|---|---|
| Passive mode: 30 s to start, locked 2 min after a kill | server rule exists (B129); timers on the server | 🔨 client row, 🔒 timers P3.2 |
| Team (only on team servers) | exists as F6 cycle | ✅ |
| Server rule shown | exists in the PvP state | ✅ |

### HUD and camera
| Feature | How | Status |
|---|---|---|
| Show HUD (hide for screenshots) | 🔬 no hide-HUD command in the SHVI list | 🔬 |
| Name tags | exists (`hide_tags`) | ✅ |
| Speedometer | drawn in the movie from our car's speed | 🔨 |
| Photo mode (free camera, the game keeps running) | 🔬 script cameras | 🔬 |

### Diagnostics
| Feature | How | Status |
|---|---|---|
| Session, position, write a log snapshot | exist | ✅ |

## Order of work
1. 0.0.91: the new panel and tree with every ✅ row, the 🔨 rows that need no research (settings, themes,
   favourites, saved spots, back, coordinates, waypoint to a player, run speed, stamina, armor, noclip), the
   old menu kept behind `REVIVED_MENU=classic` until a runner job and the tester have seen the new one.
2. Research tasks on the board: A144 keys (control ids and blocking, controller, mouse); A145 weapons (names and
   hashes, equip, attachments, tints); A146 appearance (100 presets, outfit slots, preview); A147 HUD and camera
   (hide HUD, photo mode, spectate, sounds); A148 wanted level, super jump, vehicle colours/parts and names.
3. 🔒 rows unlock with P3.1 roles and P3.2/P3.6/P3.8 server rules: shown locked with the reason until then.

# Interface review for 0.14: our screens against other games

Owner request: "the game UI still feels really bad". Look at the interfaces and menus of other games and say how to improve ours.

This document has five parts: what we have today, what other games do, the plan, the map requirements for the `map-3d` agent, and accessibility. It changes no code.

How it was made. The inventory was read from the code at the tip of `next-0.14` (`53e21b15`). Nothing was compiled or run, and the repo holds no screenshot of the game itself (only `assets/images/title/01.png` and the packaging icons), so every remark on our screens comes from layout code, not from a picture. The research was done on the web on 2026-12-02. Every source is named with its full address where it is used and again in the Sources section, with a flag when the page did not open.

The owner's design rules stand. Section 3.3 names the one place where this review argues against a rule, and the places where the code already breaks the rules.

## 1. What we have today

### 1.1 The short answer

The system is sound. `src/ui` has tokens, a grid, a page skeleton and tested rules. The problem is that the system covers a small part of the game.

- The rule tests walk two pages only: `PAGES = [Menu::Worlds, Menu::Settings]` in `src/menus/tests/rules.rs`. The main menu, pause, new world, multiplayer, players, update, the pack, the workshop, the chest, the field guide and the map are outside the tests. Round 2 of `handoff/specs/ui-system.md` (section 3.2) is still to do.
- The newest screens and HUD parts, added in 0.13 and 0.14, ignore the rules: borders, raw colours, 11 pixel text, title case, keys written into sentences.
- The player meets three different ways to move around a screen (focus rows, a screen cursor, a selected slot), keys that exist but are shown nowhere, and no feedback list for what was just gained or lost.

A player does not see "a design system with two pages converted". A player sees that each screen behaves a little differently. That is the feeling the owner describes.

### 1.2 Menus

| Screen | Shows | Operated by | Weaknesses seen in the code |
| --- | --- | --- | --- |
| Main menu, `src/menus/main_menu.rs` | The name of the game at 72 with a rule under it, on one `PANEL` column 300 wide: Continue with the world name, Worlds, New world, Multiplayer, Settings, Check for updates, Quit | Up, Down, Enter, pointer. The last entry used takes the focus | Continue is first, which is right. The column is `MENU_WIDTH` = 300, on no grid, with a negative margin and the only ornament rule of the game (`rule()`), all listed as drift in `ui-system.md` 2.2 and not fixed. No footer legend, so no key is shown here although "every action shows its key". Continue names the world but not where the player is or when it was last played, which the worlds table knows (`src/menus/worlds/when.rs`) |
| Worlds, `src/menus/worlds` | A table of saved worlds (name, last seen, place, play time), an action bar per mode, an empty state | Arrows, Enter, letters for actions, wheel, pointer | Converted and tested. Five rows at once. Delete confirms in the row. The strongest page we have |
| New world, `src/menus/new_game` | Name and seed fields, Create | Typing, Tab between fields, Enter | Old layout (`root_on`, `footer`). No word on what a seed does or that an empty seed is random. Not in the rule tests |
| Multiplayer, `src/menus/multiplayer` | Saved servers and LAN games in two sections, a form (name, address, password), a joining screen, a password prompt | Arrows, Enter, letters, pointer | Old layout. Its section titles use a third pair of title gaps. The joining screen shows a line and Cancel, and no step or time, so a slow join looks like a hang |
| Settings, `src/menus/options` | Tabs: Graphics, Controls, Ship, Audio, General, and a controls reference. Sections with icons, steppers, toggles, key rows. One line under the list describes the focused row or names the first key conflict | Arrows, Left and Right to step, Enter to rebind then a key, pointer | Converted and tested. Gaps: descriptions exist for Graphics and three General rows only (`describe.rs`), nothing for Controls or Audio. One Reset row per key list, no reset for a page or for one row. No accessibility page: `Interface size`, `Reduce motion`, `Mono`, `Markers over the world`, `Head bob`, `Speed effects`, `Blood` and `Hitstop` are spread over three tabs. Hold and toggle are fixed in the label: "Crouch (hold)", "Wings (toggle)", "Throw (hold)" (`binds.rs`). Only keyboard keys can be bound (`rebind.rs` reads `KeyboardInput`), so no mouse button. Conflicts are named one at a time on a line that the description also uses |
| Pause, `src/menus/pause.rs` | "Paused" as a 16 pixel caps heading on a panel: Resume, Settings, Open to LAN, Save and quit to menu, Save and quit the game. World name in a corner, a "Saved" notice | Up, Down, Enter, Esc | Old layout (`root`, `panel`, `heading`). The pause is where a player goes when lost, and it shows one hint, "Resume Esc". No way to see the controls without going Settings, then a tab, then the reference. No word on what the player was doing (course, active pin) |
| Players, `src/menus/players.rs` | Who shares the session | Up, Down, Esc | Old layout, reached only through pause |
| Update, `src/menus/update` | Release notes and a progress bar | Enter, Esc | On the scale, 600 wide on no grid |

### 1.3 The HUD over the world

`menus::hud::context::shown` (`src/menus/hud/context/elements.rs`) decides what shows from where the player is. That rule is good and rare: most games show everything always.

| Element | Where | Shows | Weaknesses seen in the code |
| --- | --- | --- | --- |
| Compass, `src/menus/hud/compass` | Top centre, 360 wide | N, a mark per marker (home, ship, course, pins, friends, herds, dropped tools) with a short distance under it | Icons without names by owner decision. Two marks on one bearing are told apart by opacity only |
| Coordinates line, `coords.rs` | Top left | "12.4° N 103.2° E 245 m" | Always on while on a ground (`GROUND` set). A reading most players never use, at the first place the eye lands |
| Climate line, `climate.rs` | Under the coordinates | "14 C - clear" | Always on in air. It matters when it is a danger, and then it should be `WARN`; the rest of the time it is noise |
| Minimap, `src/menus/hud/minimap` | Top right, a square of 128 to 240 pixels | The ground around the player, or the system chart in space, with marks. A key steps its range | Always on on the ground. Compass and minimap both answer "which way" at the same time |
| Markers over the world, `src/menus/hud/onscreen` | On the target or clamped to the screen edge with an arrow | Course, followed pin, friends, home, ship. A pool of six, ranked, overlapping ones dimmed | Good rules (`rule.rs`, `overlap.rs`, a setting with a Minimal step). Keep |
| Prompt line, `prompt.rs` | Bottom centre above the hotbar | One row, highest wins: a block sentence, what was just picked up, a running course, a ready course, the action on what the robot looks at | One line carries five kinds of message. A pickup notice hides the action prompt and is itself hidden by a warning, so gains are easy to miss. Keys are written into sentences: "Open {thing}, H breaks it" (`prompt.rs`), so a second action has no key cap and does not follow the layout |
| Robot condition, `robot_hud.rs` | Bottom left | A silhouette of ten body parts filled by health, a shield bar "SHD 920/920", "100% · DEF 82%" | Breaks five owner rules at once: a 2 pixel border (`BorderColor`), a filled box in the HUD, text at 11 pixels (the scale starts at 16), raw colours (teal, amber, orange, crimson, cyan `#38D9FF`), and health told by hue alone from green to red. Abbreviations "SHD" and "DEF" |
| Boss bar, `foe/boss_bar.rs` | Top centre | A framed health bar, "PHASE II" badge | Described in its own doc as "classic framed". Gold and crimson borders, raw colours, a near-opaque fill. It is another game's look |
| Animal labels, `foe` | Over heads | Name over a health bar | Fine in principle. Checked against the token rule only by eye |
| Reticle, `reticle.rs` | Centre | Four ticks that close when an animal is in reach, a hit mark at four corners | Shape carries the state, not colour. Good. Size and tone are constants (another agent is adding settings) |
| Flight block, `panel.rs`, `flight.rs` | Bottom left when seated | Altitude, speed, throttle, assist, apsides, gear, headlight, warp spool, each when it means something | Rows of text. The context rule keeps it short. Each switch shows its key. Good |
| Banner, `banner.rs` | Top, on arrival | The name of the planet and its system | Fine |
| Hotbar, `src/craft/ui/hotbar.rs` | Bottom centre | Six slots, number, picture, wear bar, the held one marked | Slots are 56 pixels. The held slot is marked by an `ACCENT` bar, a fill and nothing else, so the name of the held tool is never on screen |
| Static, `snow.rs` | Full view | Noise when the head is hurt | Diegetic and on theme. It needs a "reduce" option for players sensitive to flicker (section 5) |

On foot on a planet the player sees, at once: coordinates, climate, compass with distances, minimap with caption, up to six world markers, animal labels, the reticle, the prompt, the hotbar and the robot widget. That is ten elements for a game whose rule is "the HUD has no panels and what the player sees is real".

### 1.4 Pack, workshop, chest

One screen with two tabs, `src/craft/ui`. The chest is a sibling screen, `src/craft/chest/ui.rs`.

| Pane | Shows | Operated by | Weaknesses seen in the code |
| --- | --- | --- | --- |
| Pack, `blocks.rs`, `figure.rs`, `grid.rs`, `grid_detail.rs` | Three blocks: the robot turning with four armor slots and a backpack slot and its health, shield, armor and slots; a load bar over a grid six cells wide; the details of the chosen slot with a 3D picture and bars | Mouse: click selects or equips, drag moves, right drag takes half, right click splits, Shift click sends to the hotbar. Keys: arrows, Enter Hold, S Sort, X Drop, Shift X half, 1 to 6 to a slot, Tab to the workshop | The mouse rules are one sentence of 16 pixel text under the grid (`grid.rs` `HINT`), and a second sentence under the figure. The legend shows four moves; right click to split is in neither. Two cursors live side by side: `bench.cursor` over rows and `bench.selected_slot` over cells (`keys.rs` `step`). No comparison between the held tool and the chosen one. A drop on a cell that refuses the item gives no reason. Details name keys in sentences that do not follow a rebind: "Press R with pistol or rifle held to load", "Left-click shoot Right-click aim R reload", "Hold in hotbar and press Interact/Click to place" |
| Workshop, tools, `cards.rs`, `offer.rs`, `intent.rs` | Four intents (cut, pierce, crush, throw), three proposed tools as cards with one reason, what each takes, and four bars | Left, Right intent, Up, Down card, Enter Make, H other head, J other shaft, T Treat | This is our own idea and the best screen in the game: the player says what they want to do and the game proposes. Keep it and protect it |
| Workshop, catalog, `catalog_ui.rs`, `catalog_panel.rs` | A strip of categories, a list of recipes with "Ready (n)", "Missing" or "Needs a workbench", and an inspector with a picture, a have and need list, Craft 1, Craft x5, Craft Max | Left, Right category, Up, Down recipe, Enter, C, M, O to cycle the ore | A second crafting model beside the first, with another look: title case ("Craft Max"), "x5", "&" in sentences, keys in words ("Click / O to cycle"). "Missing" does not say what is missing in the list; the player must open each recipe. No way to keep a recipe in view while out gathering. The empty state names a key in the sentence ("with H") |
| Chest, `src/craft/chest/ui.rs` | Two grids, "Chest Storage" and "Pack & Hotbar", Quick Stack (Q), Sort (R) | Drag, right drag, Shift click sends across | Built on `page`, which is right. Title case and "&" break the wording style. Q and R are constants, not bindable, and R is also Wings, Recentre, reload and rename elsewhere |

### 1.5 Map and charts

`src/map` and `src/computer`. One screen, four levels: a planet spread flat, then the charts of a system, a galaxy and the universe. `handoff/specs/UX.md` reviewed it in depth for 0.11 and most of that plan shipped (one Go command, the Go card, pins as one system, plain block reasons).

| Part | Shows | Operated by | Weaknesses seen in the code |
| --- | --- | --- | --- |
| Planet level, `planet.rs`, `roam.rs`, `glance` | An equirectangular picture, clear where nobody has been, tiles when close, markers | Wheel zooms on the pointer, drag pans, right click drops a pin, click selects | A flat projection stretches the poles and has seams; the `map-3d` branch replaces it with a globe. The unexplored ground is `BLANK` white at 8 percent, with one caption "Not explored yet." |
| Charts, `src/computer` | Orbits, moons, the course line, labels that never overlap, N and a scale bar | Click selects, double click goes into a place, Backspace or the path goes out, wheel zooms, `/` searches, Enter is Go | The legend has four entries (`layout.rs` `LEGEND`: Select, Pin, Zoom or scroll, Close). Double click, Backspace, `/`, drag, right click, Enter, Home and Del are shown nowhere or only as a tooltip. Going from one level to the next is a double click and a fade, not one continuous zoom |
| Side panel, `side.rs`, `readout.rs`, `results.rs` | Search, the card of the selected place with facts in groups, pins (up to eight) with distance, players, the Go card | Pointer, arrows through results, R rename, Del remove | Dense but ordered. Eight pins is low for a game about exploring planets. Pins have one icon and one colour, so eight pins look alike on the picture |

### 1.6 Field guide

`src/fauna/guide`. A list of the species of the planet underfoot on the left, a card on the right, built like the map card. Up, Down, PgUp, PgDn, wheel, K or Esc. Its layout constants are its own (`layout.rs`), listed as a break in `ui-system.md` 2.4. Species not yet seen are the natural place for a "not seen yet" row that invites the player to look; check `book.rs` shows one.

### 1.7 What cuts across every screen

1. Keys that cannot be rebound and are written as letters: H to break (`PICK_KEY`), R to reload (`src/craft/gun/fire.rs`), 1 to 6, the mouse buttons, Q and R in the chest, S, X, H, J, T, C, M, O in the pack and workshop, R and Del on the map.
2. One letter with many jobs. R is Wings, Recentre view, reload, Sort in the chest and Rename on the map. H breaks stone in the world and swaps the head in the workshop.
3. No teaching. The first-time hints of 0.11 were removed on purpose (commit `b8ca7cb1`, CHANGELOG: "It shows only what a key does right now"). Nothing replaced them. The only full list of keys is three levels deep: pause, Settings, the reference tab.
4. No history of what happened. A pickup, a broken tool, a full pack and "Saved" each show for a moment in different places. Nothing lists the last few.
5. Three vocabularies for the same deed: "Make" (tools), "Craft 1" (catalog), "Hold" (pack) against "equip" in the details.
6. Sound carries facts that no picture carries: thunder, an animal call, a swing that meets nothing ("its whoosh says it", `reticle.rs`), the sonic boom of another ship (`src/audio/cue.rs`).

## 4. The map: critique and requirements for `map-3d`

Owner, 2026-12-02: "the map is really hard to use at the moment, same for the right sidebar, maybe we should rethink the whole thing from scratch", and "a 3D map of the space" for the system and the galaxy. The planet surface map may stay 2D or be offered both ways.

This section is written for the agent on `map-3d`. It was committed first, before the rest of the review. Source flags are honest: "opened" means the page was read, "snippet" means only a search result was seen, "failed" means the page did not open. Where a statement rests on the reviewer's own knowledge of a game and no page confirmed it, the text says so.

### 4.1 Why the map is hard to use today

Read from `src/map` and `src/computer` at `53e21b15`.

1. Two models for one screen. The map has a `Level` (`src/map/level.rs`: `Chart` or `Planet`) and the board has a `Tab` (`src/computer/tab.rs`: System, Galaxy, Universe). A level change is a double click or a click on the path (`src/map/nav/mod.rs`). The doc says it plainly: "The wheel never changes the level." So the wheel stops dead at both ends of every level. A player who zooms out of a planet expects to see its system. Nothing happens.
2. Two selections. The keyboard focus stays on the selected search result while the pointer selects marks on the chart (`src/computer/view.rs`: "hovering one lights it and never moves the keyboard focus"). `src/computer/hold.rs` exists only to sort out which of the two Escape lets go of.
3. The side panel is five tools stacked in 416 pixels (`src/computer/view.rs` `side()`): the search with one to eight results, the head of the card with Go, the facts, the pins, the players, then the legend. They fight for height. `src/computer/layout.rs` spends 60 lines of arithmetic (`FIXED`, `BODY`, `CARD_HEAD`, `PIN_FOOT`) to decide who loses, and at 960 by 540 the facts are cut by design. The pins and the players sit under the facts in the part that scrolls, so the list a player uses most is the one furthest down.
4. The search is a filter of the open tab, not a search. It narrows the rows of the current table (`src/computer/sift.rs`), takes letters only, 16 at most. A planet in another system answers "No place is called ...".
5. Most commands are invisible. The legend has four entries (`layout.rs` `LEGEND`: Select, Pin, Zoom or scroll, Close). Double click to go in, Backspace to go out, `/` to search, drag to pan, right click to pin, Enter for Go, Del and R on a pin are in no legend.
6. Pins are small and poor. Eight at most (`src/map/places/mod.rs` `MAX`), on planets only, one icon and one colour. A player cannot pin a planet or a system. The pin key removes a pin when one is within ten metres and drops one otherwise, so one key does two opposite things.
7. Words lie on the picture in six places: the path and the caption in a top band, three lines in a bottom band (route progress, course, place under the pointer), N and the scale. Labels must avoid both bands (`layout.rs` `clear_of_bands`).
8. The charts are flat. A chart is "seen from above the plane of the system or galaxy" (`src/computer/chart.rs`), so height above the plane is lost, and the planet is an equirectangular sheet that stretches the poles.
9. The picture is a boxed square beside a panel. The chart is laid out on a square inside a panel inside the screen margins (`layout.rs`). A third of the screen is the side panel whatever the player is doing.

What is good and must survive: one Go command with plain block reasons (`src/computer/go.rs`, `course.rs`), labels that never overlap (`labels.rs`), the scale bar, the reveal rules of the atlas (`reveal.rs`), the facts of a planet in plain words with a comparison to home (`feel.rs`, `words.rs`), zoom on the pointer (`pointer/wheel.rs`), and `menus::Resolver` as the one answer to where a marker is (`handoff/specs/markers.md`).

### 4.2 What the references show

| Reference | What it shows | Principle | Source and status |
| --- | --- | --- | --- |
| No Man's Sky galaxy map, as a failure | A critic calls it "a three-dimensional field of indistinguishable dots". After leaving a station "the interface provides no way to show you where the damn place was in this endless soup of floating dots". No search by name. No trace of the way taken: "If the map view showed a trail of where you'd been, then I could have re-traced my steps" | A 3D field of marks is unreadable unless marks differ, places can be found by name, and the map remembers where the player has been | https://www.shamusyoung.com/twentysidedtale/?p=33790 (opened, first 100 000 characters) |
| Starfield maps, as a failure | "I find the star system map navigation quite overwhelming, to the point that I've become overly reliant on fast travel". "I wish the map UI itself had more distinctive markers to make it easier to differentiate between systems." The surface map "doesn't offer much in the way of information". A placed pin shows as "a small square" that "easily blends" into the HUD, and the distance to it is hard to judge | When the map is hard, players stop flying and use fast travel: the map decides whether exploration is played at all. A pin is worth what its HUD marker is worth | https://www.gamesradar.com/the-starfield-map-is-the-one-thing-stopping-me-from-living-my-spaceflight-fantasy (opened). https://www.gamesradar.com/the-starfield-map-is-not-going-down-well (failed: body truncated) |
| Elite Dangerous galaxy map | Hovering a star gives a small menu: select, plot route, system map. A search by name moves the view to the best result and Enter cycles the results. One route at a time, drawn in one colour. A "realistic" view and a schematic "map" view with tick-box filters. Bookmarks have custom names, an alphabetical list, a limit of 200, and show on both the galaxy map and the system map | Actions live on the thing selected, not in a far panel. Search moves the camera. One route, one colour. Bookmarks work at every scale and are many | https://www.gamepressure.com/elitedangerous/galaxy-map/z7739d (opened). https://elite-dangerous.fandom.com/wiki/Galaxy_Map (opened with the headless fetch; the plain fetch answered 402) |
| Elite Dangerous, depth in 3D | The galaxy map draws a grid plane and a vertical line from each star to it, so height reads on a flat screen, and a held mouse button moves the view up and down | In 3D without stereo, depth needs a reference plane and drop lines | Reviewer's knowledge of the game. The pages opened do not describe the grid. The vertical move is in a forum post seen as a snippet only: https://steamcommunity.com/app/359320/discussions/0/523083364935234323/?ctp=2 |
| Kerbal Space Program map view | The camera always orbits a focus: a body or the ship. A double click on a body focuses it, Tab cycles the focus, Backspace returns to the ship | Never a free camera in empty space. The camera always has a pivot the player chose and one key returns to "me" | https://wiki.kerbalspaceprogram.com/wiki/Map_View (failed: bot wall). Snippets only: https://forum.kerbalspaceprogram.com/topic/195106-change-focus-in-map-view-ps4 and https://steamcommunity.com/app/220200/discussions/0/2381701715723145926 |
| Google Earth | Three reset keys: n is "Reset to north-up view", u is "Reset to top-down tilt", r is "Center Earth" | A 3D map needs a cheap way home. Each axis of freedom the camera has gets its own reset | https://support.google.com/earth/answer/148115?hl=en (opened) |
| Semantic zoom | "Semantic zooming changes the representation of an object based on scale, rather than simply resizing it." | What a mark shows depends on the scale: a dot, then a name, then its moons | https://en.wikipedia.org/wiki/Zooming_user_interface (opened) |
| Overview, filter, detail | "Overview first, zoom and filter, then details-on-demand" (Shneiderman, 1996) | The screen order for any map: the picture first, filters second, a detail card only for what is selected | Known from the literature. Not confirmed on a page: https://en.wikipedia.org/wiki/Ben_Shneiderman was opened and does not quote it |
| Star Citizen 3.23 star map rework | The studio rebuilt the map for "improved visuals and usability, including easier search and trip planning". A test build shipped with the search field swallowing clicks on the map | Search and route planning are the two jobs a star map is judged on. A text field must give the pointer back | Snippets only: https://starcitizen.tools/3.23 and https://robertsspaceindustries.com/spectrum/community/SC/forum/4/thread/3-23-ptu-feedback-new-starmap-and-areamap (failed: only the title loaded) |
| Elite Dangerous system map and orrery | Players asked for years for a true orrery beside the schematic system map, and for a switch between real and logarithmic distances | A system has two honest pictures: a schematic that fits on a screen and a true one. Say which one is shown | Snippets only: https://forums.frontier.co.uk/threads/why-doesnt-the-system-map-look-like-this.105398/post-1636611 |
| Outer Wilds ship log | A mark on an entry tells that a place still holds something not found | The map can say "there is more here" without saying what | Snippet only (a review quoted by a search result): https://www.pressreader.com/australia/edge/20190620/282278141843961. https://outerwilds.wiki.gg/wiki/Ship_Log (failed: 401). https://outerwilds.fandom.com/wiki/Ship_Log (failed: 402) |
| Homeworld sensors manager | A 3D tactical view where a move order is given on a disc in the plane, and height is added with a held key | Pick on a plane first, add height second. Two small steps beat one 3D gesture | Snippet only: https://homeworldremastered.neocities.org/download/pdf/referenc.pdf (failed: PDF not readable) |
| Zelda: Breath of the Wild map | Pins and stamps of several shapes, placed from the map or by looking through a scope | Pins need kinds the player chooses, told apart by shape | Reviewer's knowledge. https://zelda.fandom.com/wiki/Map (failed: 402) |

Other pages opened and not used: https://www.space.com/entertainment/space-games/why-space-games-still-struggle-with-the-scale-of-the-universe (on scale, nothing on maps). Failed: https://pcgamer.com/what-no-mans-sky-could-learn-about-exploration-from-kerbal-space-program (body not loaded).

### 4.3 The screen, rethought

One picture, one selection, one card, one list. Everything else goes.

```text
+--------------------------------------------------------------------------------+
| Universe > Milky > Sol > Earth                                     [/] Search   |   head: the path at the left, search at the right
|                                                                                |
|                                                                                |
|                     the map, edge to edge                  +-----------------+ |
|                                                            | (icon) Mars     | |   the card: only while something is selected
|                                                            | Planet, visited | |
|                                                            | 1.2 AU, 4 min   | |
|                                                            | [ Go  G ]       | |
|                                                            | Pin B  More     | |
|                                                            +-----------------+ |
|  (N)  scale 1 AU                                                               |   orientation mark and scale, bottom left
| Back Esc   Me Home   List Tab   Pin B   Go G   Orbit Drag   Zoom Wheel         |   foot: the legend of what works now
+--------------------------------------------------------------------------------+
```

The frame above is a drawing aid. The card has no border in the game: it is a `PANEL` fill.

M1. The map is the page. The picture runs edge to edge under the page skeleton of `ui::page`: head, content, foot, with `EDGE` margins for the words. No boxed square, no permanent side panel. The game stays blurred under it only where the map has nothing to draw.

M2. One selection. A mark is hovered (its name shows), selected (the card opens) or focused (the camera turns around it). The keyboard and the pointer move the same selection. Arrows step to the nearest mark in that direction on screen. Remove the second cursor of the result list and `src/computer/hold.rs` with it.

M3. One card, only when something is selected. `PANEL`, `S4` padding, `span(4)` wide, on the right edge. Head: icon, name, kind and state ("Planet, visited"). Then the distance and the time, then Go as the one `ACCENT` action with its key, then a row of plain actions (Pin, Rename, Remove, as they apply). Three to five facts chosen for the kind. "More" unfolds the full record in the same card, which then scrolls alone. No list ever lives in the card. With nothing selected there is no card and the picture has the screen. Principle: actions live on the thing selected (Elite Dangerous, https://www.gamepressure.com/elitedangerous/galaxy-map/z7739d), details on demand.

M4. One list, on demand. A key (Tab, or the search key) opens a drawer on the left, `span(4)` wide, that closes again. It holds one list with a filter row: All, Places, Pins, Players. Each row: icon, name, distance, sorted by distance by default. Typing filters it. A row under the cursor is selected on the map at once and the camera eases to it; Enter focuses it. This replaces the search results, the pins section and the players section of `src/map/side*.rs` and `src/computer/results.rs`.

M5. The search is global. It finds any charted place at any level, and any pin, by name. Results name their parent ("Phobos, moon of Mars"). Choosing one moves the camera there across levels. Digits and spaces are allowed. When the field has the keyboard, a click on the map gives the keyboard back (the Star Citizen test-build fault above). Principle: Shamus Young's complaint is "no way to show you where the damn place was" (https://www.shamusyoung.com/twentysidedtale/?p=33790).

M6. The legend is the footer of the page and it is complete. Back first, as on every page. Then only what works for the current selection and level. Every pointer gesture is named there too (Orbit Drag, Pan Right drag, Zoom Wheel). Nothing the map can do is absent from it.

M7. Words on the picture are labels of marks, the orientation mark and the scale. The route progress and the course line move to the card. The place under the pointer is the hover label. The caption of the planet moves to the card of the planet.

### 4.4 The 3D space map (system, galaxy, universe)

S1. The camera always orbits a pivot, and the pivot is always a thing: the selected body, or the player. Left drag orbits. Right drag or middle drag pans in the reference plane; the pivot then is a point of the plane, drawn as a small cross, until a mark is selected again. The wheel zooms toward the pointer, as today. No roll, ever. Pitch is clamped between 10 and 89 degrees above the plane, so up is always up and the picture never flips. Principle: Kerbal Space Program's focus model (sources in 4.2, snippets only).

S2. One key returns to "me": the camera eases back to the player, at the scale the map opens at, north up, default tilt. One more key resets the bearing to north up without moving. Principle: Google Earth's n, u and r (https://support.google.com/earth/answer/148115?hl=en).

S3. A reference plane and drop lines. Draw the plane of the system (the ecliptic) or of the galaxy as a faint disc with rings or a grid in `HAIRLINE`. From every mark that is off the plane, draw a thin line down to the plane, ending in a small tick. Without this a 3D chart on a flat screen cannot be read. Orbits are rings in `HAIRLINE`; the orbit of the selected body is `TEXT`.

S4. The zoom is continuous across levels. Zooming out of a planet shows its moons, then the system, then the neighbouring stars, then the galaxy. Zooming in on a mark past a threshold enters it. The level changes by a cross fade of `motion` length while the wheel keeps turning. The wheel never reaches a dead end, except at the universe and at the closest ground view. The double click and the path stay as shortcuts. `Level` and `Tab` become one value, the scale band.

S5. Semantic zoom, written as a table the code follows. A sketch to refine:

| Scale band | Marks drawn | Labels |
| --- | --- | --- |
| Planet and moons | The body as a lit globe, moons on orbits, ship, home, pins as marks on the globe | Body, moons, pins on hover |
| System | Star, planets on orbits, moons only of the selected planet, ship, course | Star, planets; moons on hover |
| Neighbourhood | Stars within reach, the course, visited ones filled | Home, selected, course target, pinned; others on hover |
| Galaxy | The stars as a cloud, charted ones brighter, home, me, pins | Home, me, selected, pins |
| Universe | Galaxies | Home, me, selected |

S6. Marks must differ by something true. A visited place is a filled mark, a charted one an outline, an unknown one a dot (the atlas knows: `src/computer/atlas.rs`, `reveal.rs`). A star's mark grows with its class. Home, the ship and "me" keep their icons from `ui::Icon`. Shape and fill carry it, not hue. Principle: "more distinctive markers" (GamesRadar on Starfield, source in 4.2).

S7. Labels never overlap and have an order. Keep `src/computer/labels.rs`. Order: selected, course target, me, home, ship, pins, friends, then by nearness to the camera. A label that loses shows on hover. Labels and marks are interface nodes projected each frame at the resolution of the interface, never text in the 3D scene: the game picture is 360 rows high and scaled up, and text drawn in it would be unreadable.

S8. A trail. Draw the way the ship came as a faint line through the last places visited in this session, in `TEXT_2`. Principle: the missing trail in No Man's Sky (source in 4.2).

S9. One route. The course is one `ACCENT` line from the ship to the target. The card of the target carries the distance, the time, the state ("Charging the warp drive") and the block reason in the words of `src/computer/course.rs`. A blocked course is `WARN` on the card and a dashed line on the picture, so the state does not rest on colour.

S10. Distances are honest about their scale. Inside a system the orbits keep the logarithmic spacing of `src/computer/scale.rs`, since true spacing puts every planet on the star. The scale mark then says "not to scale" in place of a bar. Between stars the scale is true and the bar shows it.

S11. An orientation mark, bottom left, by the scale. It shows north of the plane and the tilt of the camera as a small figure. A click on it does the north reset of S2. It carries a `Tip`.

S12. Filters, few. A row in the list drawer: Orbits, Names, Pins, Players, Unvisited. Each a toggle with its word. They persist for the session.

S13. Pins work at every level. A pin can sit on a point of a planet, on a planet or moon, or on a system. The list shows them all with their parent. Raise `MAX` from 8 to at least 32. A pin has a name and one of six shapes the player picks; `PIN` stays its one colour. The pin key always adds; removing is an action on the card of the pin. The marker of the followed pin over the world and on the compass uses the same shape.

S14. The map opens on "me" every time, at the band that suits where the player is: the ground view on a planet, the system in space. The selection of the last visit is kept, so the card of the course target is there.

S15. Motion. Every camera move is eased and under half a second. With `Reduce motion` on, the camera cuts and the bands switch without the fade.

S16. Keyboard alone must do everything: arrows select, Plus and Minus zoom, a held modifier with arrows orbits, Enter focuses, and the Go, pin, list, search and "me" keys. All of them are bindable and shown through `ui::keys`, never as letters in a sentence.

### 4.5 The planet: globe and ground map

P1. Offer both, by scale, in one zoom. Far out the planet is a globe the player turns. Below a threshold (about a twentieth of the way around) the picture becomes a flat ground map, north up, centred where the globe was looked at. At that scale a flat map has no visible distortion and is easier to read and to pin on. The switch is a cross fade inside the continuous zoom of S4.

P2. The globe turns under the pointer: the point grabbed stays under the pointer. North stays up; the globe does not roll. The line between day and night is drawn, since it is real and helps orientation.

P3. The ground map stays north up, always. The player's mark turns, the map does not. The minimap may turn; the map never does.

P4. Unexplored ground stays clear, as today, but the edge of the explored ground is drawn, and the card of the planet says the share explored ("3 percent explored").

P5. Pins on the ground: a right click drops one where the pointer is and opens its name at once, with the shape choice beside it. Dragging a pin moves it. The list drawer filters to the pins of this planet when the band is the planet.

P6. Home, the ship and "me" are always findable: when one is off the picture, an arrow on the edge of the map points to it with its distance, as the markers over the world do (`src/menus/hud/onscreen`).

### 4.6 Checks for the lead and the owner

- From the ground, turn the wheel back without stopping: ground, globe, moons, system, stars, galaxy, universe. No dead end, no click needed.
- Press the "me" key anywhere: the camera comes home in under half a second.
- Orbit the system map for ten seconds at random: the picture is never upside down, north is still up, and every planet off the plane has its line to the plane.
- Type the name of a moon of another planet: it is found, named with its parent, and Enter flies there.
- With nothing selected, no card and no list are on screen.
- Every action in the foot legend works, and nothing works that the legend does not name.
- Drop twenty pins on three bodies with different shapes: all are in the list, each with its parent and distance.
- At 960 by 540 and at interface size Large nothing is cut: add the map page to `PAGES` in `src/menus/tests/rules.rs`.
- Look at a screenshot in greyscale: selected, course, blocked course, visited and unvisited can still be told apart.

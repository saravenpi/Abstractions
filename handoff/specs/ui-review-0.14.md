# Interface review for 0.14: our screens against other games

Owner request: "the game UI still feels really bad". Look at the interfaces and menus of other games and say how to improve ours.

This document has six sections: what we have today, what other games do, the plan, the map requirements for the `map-3d` agent, accessibility, and the sources. It changes no code.

How it was made. The inventory was read from the code at the tip of `next-0.14` (`53e21b15`). Nothing was compiled or run, and the repo holds no screenshot of the game itself (only `assets/images/title/01.png` and the packaging icons), so every remark on our screens comes from layout code, not from a picture. The research was done on the web on 2026-12-02. Every source is named with its full address where it is used and again in section 6, with a flag when the page did not open.

Limits of the research, stated once. Two research agents of this session opened most of the pages and reported what each says; the reviewer opened the map pages of the first table of 4.2 and checked Xbox guidelines 101 and 107 against the agents' report. Most pages were read through a tool that returns a summary, so a short quote is as that summary gave it. Game UI Database (https://www.gameuidatabase.com/) refused every request (403), and Interface In Game (https://interfaceingame.com/) opened but serves pictures the tools cannot see, so no screenshot of another game was looked at: the study rests on written analysis. Kerbal Space Program's wiki, the Fandom wikis and several magazine pages did not open; section 6 lists them.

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
| Static, `snow.rs` | Full view | Noise when the head is hurt | Diegetic and on theme. It needs a calmer mode for players sensitive to flicker (section 5.8) |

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

`src/fauna/guide`. A list of the species of the planet underfoot on the left, a card on the right, built like the map card. Up, Down, PgUp, PgDn, wheel, K or Esc. Its layout constants are its own (`layout.rs`), listed as a break in `ui-system.md` 2.4. A species not yet seen is a row "Unknown species" with its own icon, and the heading counts "3 of 12 seen" (`book.rs`): a good pattern, the same idea as the "more to explore" mark in 4.2. The close hint follows a rebound key. The guide has no search and one way to browse, which is fine for the dozen species of one planet.

### 1.7 What cuts across every screen

1. Keys that cannot be rebound and are written as letters: H to break (`PICK_KEY`), R to reload (`src/craft/gun/fire.rs`), 1 to 6, the mouse buttons, Q and R in the chest, S, X, H, J, T, C, M, O in the pack and workshop, R and Del on the map.
2. One letter with many jobs. R is Wings, Recentre view, reload, Sort in the chest and Rename on the map. H breaks stone in the world and swaps the head in the workshop.
3. No teaching. The first-time hints of 0.11 were removed on purpose (commit `b8ca7cb1`, CHANGELOG: "It shows only what a key does right now"). Nothing replaced them. The only full list of keys is three levels deep: pause, Settings, the reference tab.
4. No history of what happened. A pickup, a broken tool, a full pack and "Saved" each show for a moment in different places. Nothing lists the last few.
5. Three vocabularies for the same deed: "Make" (tools), "Craft 1" (catalog), "Hold" (pack) against "equip" in the details.
6. Sound carries facts that no picture carries: thunder, an animal call, a swing that meets nothing ("its whoosh says it", `reticle.rs`), the sonic boom of another ship (`src/audio/cue.rs`).

## 2. What other games do

Each row gives what the screen does well, the principle behind it, and the page it comes from. Faults are kept: a documented failure teaches as much as a success. Maps are in section 4.2 and the accessibility guidelines in section 5. We take the principle, never the look.

### 2.1 HUD: flight, survival, minimal

| Reference | What it does, or fails to do | Principle | Source |
| --- | --- | --- | --- |
| The Long Dark HUD | "Solid white is used in almost all the UI elements, with black providing contrast for different backgrounds." "Many Heads-Up Display elements are contextual and some can even be set to fade out over time." Bars carry no numbers because "numbers take more time to read"; the exact values live in the inventory. Faults: afflictions "disappear no matter the severity", health shows no trend, and subdued accents "are often hard to notice at a smaller size" | A white HUD on black backing works. Fade by default, but never fade a dangerous state. Show level on the HUD, numbers on the full screen | https://www.gamedeveloper.com/design/long-dark-survival-game-hud-ui |
| HUD elements ranked (PC Gamer) | Compass: "a compass bar is all you need for in-game wandering. Telling you that there's something ahead but not exactly what you'll find along the way lets you feel like you're exploring." Minimap: "just enough visual information to decide we'd be better off just pulling up the fullscreen map". Health meters sit "as far as possible from where I want my eyes to be" | A compass strip gives a bearing without giving the answer. A minimap that cannot replace the map costs screen it does not earn | https://pcgamer.com/videogame-hud-elements-ranked |
| Ghost of Tsushima (creative director) | The goal was to "keep the screen as clean as possible", and to "keep people immersed in this world instead of just more compasses and mini-maps on the screen". The full map still has pins and waypoints | Guidance in the world, precise planning on the full map | https://www.androidcentral.com/ghost-tsushima-creative-director-interview |
| Where to place the minimap (Game Developer) | Keep the distance between the core action and the minimap small | The cost of a HUD element is the eye travel from the centre | https://www.gamedeveloper.com/disciplines/-where-should-we-place-the-mini-map- |
| Elite Dangerous cockpit | The interface is "rendered in 3D as a holograms". Looking at a side panel opens it, so the forward view stays clear. The heat signature is a shape: "The thinner it is, the harder it is to spot you." | Keep the centre clear. Secondary panels wait at the edge. A shape can replace a number | https://www.gamepressure.com/elitedangerous/main-interface-elements/z8738f |
| The navball (DLR and AIAA paper) | "In its essence a Navball is a marriage between a marine globe compass and an artificial horizon gauge." The level mark "stays permanently upright while the Navball's globe rotates around it. This makes reading easier." Three of its ten markers were enough to land. The paper's own fault: with a black half and a grey half "a stronger color contrast could be more favorable" | One instrument that shows where I point and where I go, in one frame, replaces several numbers | https://elib.dlr.de/220675/1/V_24_Neves_01-%20paper_AIAA_The_Navball.pdf |
| Dead Space | Health on the back, ammunition on the weapon. The designer wanted to remove "a wall of safety between the player and the game". The interface "forces my gaze inward" | Where information sits decides where the player looks | https://gamedeveloper.com/design/video-designing-i-dead-space-i-s-immersive-user-interface and https://www.thegamer.com/dead-space-horror-ui/ |
| "Going HUDless for Immersion" | "simply presenting a menu in a new way doesn't make it anything more than a menu" | Dressing an interface as part of the world does not fix a slow or unclear one | https://www.popmatters.com/107913-going-hudless-for-immersion-2496052745.html |
| The four kinds of game interface (Stonehouse; Fagerholt and Lorentzon) | Diegetic (in the fiction and the space), meta, spatial, non-diegetic. Use the plain kind when the others would hurt legibility. The thesis warns of "The Immersive Fallacy" | Choose per element by what must be legible, not by doctrine | https://gamedeveloper.com/design/user-interface-design-in-video-games and https://publications.lib.chalmers.se/records/fulltext/111921.pdf (abstract and contents only) |
| A marker devlog | Plain projection "didn't work well when the objective was behind the player or off-screen". The fix: clamp to the edges and fade by distance | The off-screen and behind-the-camera cases are the real work of a marker. We did that work in `src/menus/hud/onscreen` | https://well-played-studios.itch.io/same-day-delivery/devlog/955758/the-struggle-of-the-directional-marker |
| No Man's Sky interface, as a failure | The game "has you hold down buttons for a full second before the game responds". "You can't close the map with any of the close buttons." Constant "INVENTORY. FULL." interruptions. "Why isn't E working? Oh, it's not E, it's left mouse." | A hold is for destructive actions only. One close key everywhere. One verb, one input, on every screen | https://www.escapistmagazine.com/no-mans-interface/ and https://www.shamusyoung.com/twentysidedtale/?p=43366 |

### 2.2 Inventory, crafting, equipment

| Reference | What it does, or fails to do | Principle | Source |
| --- | --- | --- | --- |
| Minecraft inventory | Each mouse verb has one meaning everywhere: left click picks up or places a stack, right click splits or places one, Shift click moves between the open containers, a double click gathers, number keys swap with a hotbar slot | Click to pick up and click to place makes dragging optional. A modifier does one thing on every screen | https://minecraft.wiki/w/Inventory |
| Minecraft recipe book | A search, tabs, and a switch between all recipes and those that can be made now. A recipe with missing materials is "highlighted red". A toast tells of a new recipe | The catalog filters to "what I can make now". Fault: the missing state is colour alone | https://minecraft.wiki/w/Recipe_book |
| Terraria inventory | "Quick Stack to Nearby Chests" sends items to chests that already hold that item. Sort leaves the hotbar and favourites alone. A favourite cannot be dropped, stacked away or sorted. A trash slot keeps the last thing thrown away | A bulk action needs a lock per item. A deletion can be undone for one step | https://terraria.wiki.gg/wiki/Inventory |
| Satisfactory to-do list | A recipe is added to a list from the bench. The HUD list totals what is needed against what is held; "a full bar with a tick" means enough | A pinned recipe shows have and need on the HUD, with a mark that is not a colour | https://satisfactory.wiki.gg/wiki/To-Do_List |
| Satisfactory craft bench | Recipes on the left with a search. The detail says how many can be made. Space latches the craft so a large batch needs no held button | Say how many can be made. Offer a latch for any hold | https://satisfactory.wiki.gg/wiki/Craft_Bench |
| Subnautica players | A player asks to pin recipes to the HUD to stop reopening the menu; the answers point to a mod | If the player must memorise a recipe between two screens, a pin is missing | https://steamcommunity.com/app/264710/discussions/0/3020122487780781919 |
| Destiny's interface | "The bigger the text, the more important the information stated." Items grow under the cursor | Hierarchy can come from text size alone. Every target shows a hover state | https://www.gamedeveloper.com/design/what-to-steal-from-destiny-s-ui |
| Elden Ring menus, as a failure | The sort key is missing from the footer hints: "somehow FromSoft forgot to add that clicking the left stick lets you sort". An item cannot be used from the equipment tab. Critics say the game "does a bad job of communicating what certain icons mean" | Every action available appears in the footer. An item's actions work wherever the item is shown | https://www.gamingbible.com/features/elden-ring-is-amazing-but-fromsoftware-is-still-making-mistakes-20220318 and https://kotaku.com/elden-ring-ui-ux-user-experience-interface-fromsoftware-1848637410 |
| Dark Souls menus, as a failure | The menu does not fill the screen or pause, so "it's way too easy to not notice that it's still open" | An open menu is unmistakable, and input is fully on or fully off | https://www.wurb.com/stack/archives/6774 |
| Tears of the Kingdom materials | Scrolling one long row of materials becomes a chore as the pack grows. The fix asked for: pin favourites to the front | A list that worked for ten items fails at a hundred | https://www.digitaltrends.com/gaming/3-zelda-tears-of-the-kingdom-nitpicks/ |
| No Man's Sky 4.0 inventory | A layout change left three technology slots in the top row and players said it "essentially deleted dozens of hours of grinding" | A layout change must not undo what players built | https://kotaku.com/no-mans-sky-waypoint-update-inventorygate-1849660101 |
| Escape from Tarkov (student case study) | "Players must open the inventory for basic real-time information" | Vital state belongs on the HUD, not behind the pack | https://viniciuspim.github.io/TarkovCaseStudy.html |
| Fortnite (its UX director) | "We do not want, however, to challenge them in figuring out how to equip an item." | Put the difficulty in the game, never in the interface | https://celiahodent.com/understanding-the-success-of-fortnite-ux/ |
| Onboarding techniques (Roblox documentation) | Three ways: a visual cue with no text, a lesson triggered in play, and a hint that shows only after a delay, for the player who has not yet done the thing | Hint just in time, and only to the player who needs it | https://create.roblox.com/docs/production/game-design/onboarding-techniques |

Nothing opened covered a character figure with equipment slots in depth, item comparison, or Valheim's crafting list (both wikis refused). The remarks on our figure in section 3 rest on the general rules above and on the Xbox guidelines.

### 2.3 Menus and settings

| Reference | What it says | Principle | Source |
| --- | --- | --- | --- |
| "The Ten Commandments of Video Game Menus" (Kotaku) | "Continue" is the first entry. Settings save when changed. "We All Shall Agree Where Everything Goes". The map is at most one level deep. Invert Y is offered before play | The default action is the likely one, and navigation never surprises | https://kotaku.com/the-ten-commandments-of-video-game-menus-5955855 |
| Settings checklist (Game Developer) | "Does the back button only go back one menu option?" "Can you easily reset keybinding?" "Can you modify settings while playing the game?" "Can you toggle the ingame tips off and on?" | Settings are reached from the title and from pause. Back moves one level. Rebinding has a reset | https://www.gamedeveloper.com/design/create-better-game-settings-options-handy-checklist- |
| Xbox guideline 112, navigation | Repeated components keep the same place and order. A linear list wraps, a grid does not. A large inventory or bestiary can be searched in more than one way. Back is on every submenu. A key capture says how to leave it | The same thing sits at the same place on every page | https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/112 |
| Xbox guideline 113, focus | The focus is highly visible, by a change of size or weight or a block fill, and always on screen | The player always sees which row the keys act on | https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/113 |
| Xbox guideline 114, context | The player knows where they are in the hierarchy. Help describes the focused item. A preview shows what a setting changes. One function has one icon and one label everywhere. A glossary defines the game's own words | Every setting explains itself where it is | https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/114 |

## 3. The plan

### 3.1 The improvements, ordered by impact for effort

The map comes first because the owner named it and because it decides whether exploration is played at all (section 4.2, the Starfield and No Man's Sky rows). It is also the largest piece of work and it is already staffed. The others are ordered by what they give for what they cost.

#### 1. Rethink the map: one picture, one selection, one card, one list

- Problem: section 4.1, in `src/map` and `src/computer`.
- Principle: one continuous map across scales (EVE Online, https://www.eveonline.com/news/view/a-map-to-treasure), actions on the thing selected (Elite Dangerous, https://www.gamepressure.com/elitedangerous/galaxy-map/z7739d), places found by name and a trail of where the player has been (https://www.shamusyoung.com/twentysidedtale/?p=33790).
- Change: sections 4.3 to 4.5.
- Verify: section 4.6.
- Release: 0.15, on `map-3d`. Nothing of it belongs in the 0.14 slice.

#### 2. Bring the robot condition widget and the boss bar under the rules

- Problem: `src/menus/hud/robot_hud.rs` draws a bordered box with 11 pixel text, five raw colours and health told by hue from green to red. `src/menus/hud/foe/boss_bar.rs` draws a gold and crimson frame. Both are on screen in every fight, and both look like another game.
- Principle: a white HUD with dark backing, level on the HUD and numbers elsewhere (The Long Dark, https://www.gamedeveloper.com/design/long-dark-survival-game-hud-ui). "Color alone should never be used to represent information" (Xbox guideline 103, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/103). Text of 18 pixels at least at 1080p on a PC (guideline 101, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101): 11 pixels at 720 is 16.5 at 1080.
- Change, robot: no border and no box. The ten parts stay as a silhouette, each part a faint `SLOT_FULL` track filled from the bottom in `TEXT` by its health. A part under 50 percent fills in `WARN`, under 25 percent in `DANGER`, the meaning these tokens already have. Under the figure, one HUD line of 16 pixel `TEXT` names the worst part in words when one is under 50 percent ("Left arm 22 %"), with the `Danger` icon under 25. The shield is a second HUD line, "Shield" with a `meter`, not a coloured border. "SHD" and "DEF" become words. The whole widget hides while the body is whole and the shield full, as the integrity row did.
- Change, boss: the name at 20 in `TEXT`, under it a `meter` `span(6)` wide with a `HAIRLINE` track and a `TEXT` fill, the lost health trailing in `TEXT_2`, and "Phase 2" at 16 in `TEXT`. No frame, no badge, no fill behind.
- Verify: extend the rule walk to the HUD root: no `BorderColor`, sizes on the type scale, colours are tokens. A probe shot in a fight, on foot, reads in greyscale.
- Release: 0.14.

#### 3. Take the keys out of the sentences

- Problem: letters are typed into prose, so they ignore the layout and any rebinding. `src/menus/hud/prompt.rs`: "Open {thing}, H breaks it". `src/craft/ui/grid_detail.rs`: "Press R with pistol or rifle held to load", "Left-click shoot Right-click aim R reload", "Hold in hotbar and press Interact/Click to place". `src/craft/ui/catalog_ui.rs`: "dig terrain with H". `src/craft/ui/catalog_panel.rs`: "Click / O to cycle".
- Principle: "When a player remaps a control within the game, the labelling of the new mapping is represented correctly across any hints, tips, tutorials" (Xbox guideline 107, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/107). One verb, one input (https://www.shamusyoung.com/twentysidedtale/?p=43366).
- Change: every key on screen goes through `ui::keys` (`key_hint`, `KeyLine`, `bound`), which already follows the layout. The prompt shows two hints side by side when a thing has two actions ("Open chest" with its key, "Break" with its key). The details of an item end with a row of key hints, not a sentence.
- Verify: a test greps the strings of `src/craft/ui` and `src/menus/hud` for a capital letter standing alone as a word; a probe shot on an AZERTY layout shows the right caps.
- Release: 0.14 for what is shown. Making the fixed keys bindable (`PICK_KEY`, reload, 1 to 6, the chest and workshop letters, the mouse buttons) is item 15.

#### 4. Make every legend complete, and delete the hint sentences

- Problem: the pack explains the mouse in a sentence under the grid (`src/craft/ui/grid.rs` `HINT`) and another under the figure (`figure.rs`), the chest in a third (`src/craft/chest/ui.rs`). The pack legend has four entries (`keys.rs` `PACK_LEGEND`) and leaves out the right click that splits a stack.
- Principle: every action available appears in the footer (the Elden Ring fault, https://www.gamingbible.com/features/elden-ring-is-amazing-but-fromsoftware-is-still-making-mistakes-20220318).
- Change: the footer legend of the pack, the workshop and the chest names every key and every mouse gesture as hints: "Move Drag", "Half Right drag", "Split Right click", "To hotbar Shift click", "Wear Click". The three sentences go. The legend wraps to two lines when it must, as the map legend does.
- Verify: for each pane, a test lists the `Press` and `Pointed` variants and asserts each has a hint.
- Release: 0.14.

#### 5. Put the controls on the pause screen

- Problem: the first-time hints were removed on purpose (commit `b8ca7cb1`). Since then nothing teaches, and the only list of keys is pause, Settings, the last tab. The pause screen (`src/menus/pause.rs`) shows one hint.
- Principle: the thing a lost player needs is one level deep (https://kotaku.com/the-ten-commandments-of-video-game-menus-5955855). A hint goes to the player who needs it, when they ask (https://create.roblox.com/docs/production/game-design/onboarding-techniques). This respects the owner's decision: nothing appears over the game unasked.
- Change: pause is built on `ui::page`. Left, the entries on `span(5)`. Right, a section "Controls" that lists the keys of where the player is: on foot or in the ship, from `Bind::FOOT` or `Bind::SHIP`, reusing the lines of `src/menus/options/reference.rs`. Above it one line of state: the course or the followed pin and its distance, when there is one.
- Verify: add `Menu::Pause` to `PAGES` in `src/menus/tests/rules.rs`. A fit test at 960 by 540 and at Large. A probe shot of pause on foot and seated shows two different key lists.
- Release: 0.14.

#### 6. Calm the HUD on foot

- Problem: on foot the coordinates line and the climate line are always on (`GROUND` in `src/menus/hud/context/elements.rs`), at the top left, where reading starts. Ten elements show at once (section 1.3).
- Principle: fade by default and never fade a dangerous state (The Long Dark, same source). A compass bar is enough for wandering (https://pcgamer.com/videogame-hud-elements-ranked). It is also the owner's own rule: "Never show a reading that means nothing where the player stands."
- Change: the coordinates leave the on-foot HUD; they stay on the map and in the ship in the air, where a height is flown by. The climate line shows for six seconds when the weather word changes or on landing, and stays for as long as it is a warning (`WARN`), then fades through `fade.rs`. The minimap stays, by the owner's layout, but see 3.3.
- Verify: `tests_shown` and `tests_context` assert the new sets; a probe shot on foot in clear weather shows a top left corner with nothing in it.
- Release: 0.14.

#### 7. Say what is missing in the workshop list, in one vocabulary

- Problem: a recipe row says "Missing" (`src/craft/ui/catalog_ui.rs`), in `WARN` against `ACCENT` for "Ready", so the state is a colour and the reason is one click away. Two crafting models use two sets of words: "Make" against "Craft 1", "Craft x5", "Craft Max".
- Principle: the Xbox example for crafting marks a missing ingredient four ways: the count needed, the count held, a warning sign and the words (guideline 103, same source). Say how many can be made (https://satisfactory.wiki.gg/wiki/Craft_Bench).
- Change: the row reads "Needs 2 flint" with the `Danger` icon, or "Can make 4" with `Check`, or "Needs a workbench" with its icon. The buttons read "Make", "Make 5", "Make all (12)". Sentence case everywhere, no "x5", no "&".
- Verify: a test builds a pack that lacks one material and asserts the row names it. A greyscale shot tells ready from missing.
- Release: 0.14.

#### 8. Make the keyboard focus plain to see

- Problem: a focused row and a hovered row share `Look::Active` and the `HOVER` fill, white at 10 percent (`src/ui/style.rs`, `src/ui/theme.rs`). Over a bright blurred sky that is faint.
- Principle: the focus is highly visible, by a block fill or a change of weight or size (Xbox guideline 113, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/113). We cannot use weight: the font has no bold.
- Change: raise `HOVER` to white at 16 percent, and give the row that has the keyboard focus a 4 pixel bar of `TEXT` on its left edge, the twin of the `ACCENT` bar of a chosen row. Menu entries keep their chevron.
- Verify: a unit test on `surface`; a shot of Settings over a white sky.
- Release: 0.14.

#### 9. Finish the page skeleton for the main menu, pause and players

- Problem: three menus still use `root_on`, `panel`, `heading`, `rule` and `MENU_WIDTH` (`src/menus/main_menu.rs`, `pause.rs`, `players.rs`); the drift is listed in `handoff/specs/ui-system.md` 2.2. The rule tests cover two pages.
- Principle: "We All Shall Agree Where Everything Goes" (https://kotaku.com/the-ten-commandments-of-video-game-menus-5955855); repeated components keep their place (Xbox guideline 112).
- Change: main menu: the title on the icon line, no rule under it, entries on `span(4)`, a footer legend (Choose, Open, Quit). Continue gets a second line in `TEXT_2`: where the player is and when the world was last played, from `src/menus/worlds/when.rs`, as a `row_tall`. Pause and players as in item 5.
- Verify: `PAGES` gains `Main`, `Pause`, `Players`; the four walking tests pass.
- Release: 0.14.

#### 10. An accessibility page, and a description for every setting

- Problem: the options that help a player with a disability are spread over three tabs (`src/menus/options/pages.rs`), and `describe.rs` covers Graphics and three General rows.
- Principle: The Last of Us Part II and God of War Ragnarök group their options and lead with them (https://blog.playstation.com/2020/06/09/the-last-of-us-part-ii-accessibility-features-detailed/, https://blog.playstation.com/2022/05/19/god-of-war-ragnarok-accessibility-features-revealed/). Help describes the focused item (Xbox guideline 114).
- Change: a tab "Accessibility" with sections Seeing (Interface size, the crosshair rows of the other agent, Markers over the world), Motion (Reduce motion, Head bob, Speed effects, Hitstop, Field of view) and Hearing (Mono; the captions of item 13 later). Rows move, they are not copied. Every row of every tab gets one plain sentence in `describe.rs`.
- Verify: a test asserts `describe` is not empty for every `Field` but `Key`; the page is in the walk.
- Release: 0.14 for the regrouping and the words; the new options of section 5 in 0.15.

#### 11. A feed for what just happened, and a prompt line for actions only

- Problem: the prompt line carries five kinds of message and shows one (`src/menus/hud/prompt.rs` `choose`). A pickup hides the action, a warning hides the pickup. "Saved" lives in a corner of the pause screen.
- Principle: a list of recent events that fade with age (Minecraft's captions, https://minecraft.wiki/w/Subtitles). The player sets how long notices stay (Forza Horizon 5, https://news.xbox.com/en-us/2021/11/04/gaming-for-everyone-the-accessibility-features-of-forza-horizon-5/). Do not interrupt (the "INVENTORY. FULL." fault above).
- Change: build the Toast of `ui-system.md` 1.6 as `src/ui/toast.rs`: up to three HUD lines stacked on the right edge under the minimap, newest at the bottom, each 16 pixel `TEXT` with an icon, fading after four seconds. It takes pickups ("Flint, 3"), "Pack full", a tool that broke, "Saved", a pin dropped. The prompt line keeps blocks, the course and actions.
- Verify: a test sends four notices and asserts three lines and their order; a shot while picking up beside a chest shows the action prompt and the pickup together.
- Release: 0.14 if the slice has room, after item 3 since both edit `prompt.rs`. Else 0.15.

#### 12. One way to move things in the pack

- Problem: two cursors (`bench.cursor` and `bench.selected_slot`, `src/craft/ui/keys.rs`), drag as the main gesture, no reason given when a drop is refused, no name for the held tool on the hotbar, no comparison with the held tool.
- Principle: click to pick up, click to place (https://minecraft.wiki/w/Inventory). Content works without path-based gestures, which include click and drag (Xbox guideline 107). An item's actions work wherever the item is shown (the Elden Ring fault).
- Change: one cursor over cells, moved by the arrows across the grid, the hotbar and the figure's slots. Enter picks up the item under the cursor, Enter on another cell places it, Escape puts it back: the keys can do all that a drag does. A refused drop writes its reason on the notice line ("Boots go on the feet"). The details of a tool show its four bars over the held tool's bars in `TEXT_2`. Changing the held slot shows the tool's name above the hotbar for two seconds.
- Verify: the drag tests gain a twin by keys; a player moves armor on and off without the mouse.
- Release: 0.15.

#### 13. Captions for the sounds that carry facts

- Problem: thunder, an animal call out of view, another ship's boom, the warp drive and the companion's voice are sound only (`src/audio/cue.rs`).
- Principle: section 5.7.
- Change: a setting "Captions" sends these cues to the feed of item 11 as words with a side arrow.
- Release: 0.15.

#### 14. Pin a recipe to the HUD

- Problem: a player who lacks flint closes the workshop and must remember what was missing.
- Principle: https://satisfactory.wiki.gg/wiki/To-Do_List and https://steamcommunity.com/app/264710/discussions/0/3020122487780781919.
- Change: "Pin" on a recipe or a tool card. One pinned recipe shows as HUD lines under the feed: each material with held over needed, and `Check` when enough. It leaves when made.
- Release: 0.15.

#### 15. Finish round 2, and make every key bindable

- Problem: new world, multiplayer, update, the pack, the chest and the field guide are outside the rule tests. A dozen keys are constants (section 1.7), and R has five jobs.
- Principle: remap every control in the game, the Escape key included (Xbox guideline 107).
- Change: convert the remaining pages and add them to `PAGES`. Move the constants into `Keymap` with their rows in Settings, let a mouse button be bound, and give the chest and the map their own letters so R keeps two jobs at most.
- Release: 0.15.

### 3.2 The first slice for 0.14

Ten tasks. Each can go to a separate coding agent that works blind. The files do not overlap, with two exceptions that are named.

| Task | Item | Files | What to check |
| --- | --- | --- | --- |
| A. Robot condition as HUD lines | 2 | `src/menus/hud/robot_hud.rs`, `src/menus/hud/tests_frame.rs` | No border, no box, text at 16, tokens only. Hidden while whole |
| B. Boss bar without a frame | 2 | `src/menus/hud/foe/boss_bar.rs`, `src/menus/hud/foe/boss.rs` | Name, meter, "Phase 2". No raw colour |
| C. Keys out of sentences | 3 | `src/menus/hud/prompt.rs`, `src/menus/hud/tests_prompt.rs`, `src/craft/ui/grid_detail.rs` | Two hints for a chest. No letter typed in a string |
| D. Complete legends | 4 | `src/craft/ui/keys.rs`, `src/craft/ui/grid.rs`, `src/craft/ui/figure.rs`, `src/craft/ui/paint.rs`, `src/craft/chest/ui.rs` | Every gesture in the footer. The three sentences gone. Chest titles in sentence case |
| E. Main menu, pause and players on the page | 5, 9 | `src/menus/main_menu.rs`, `src/menus/pause.rs`, `src/menus/pause_hud.rs`, `src/menus/players.rs`, `src/menus/options/reference.rs`, `src/menus/tests/rules.rs` | Three pages in `PAGES`. Controls on pause, by context |
| F. Calm HUD | 6 | `src/menus/hud/context/elements.rs`, `src/menus/hud/context/here.rs`, `src/menus/hud/climate.rs`, `src/menus/hud/tests_shown.rs`, `src/menus/hud/tests_context.rs`, `src/menus/hud/tests_climate.rs` | No coordinates on foot. Climate on change and on warning |
| G. Workshop words | 7, 3 | `src/craft/ui/catalog_ui.rs`, `src/craft/ui/catalog_panel.rs` | "Needs 2 flint", "Make all (12)", keys as hints |
| H. Accessibility tab and descriptions | 10 | `src/menus/options/mod.rs`, `pages.rs`, `describe.rs`, `hint.rs`, `icons.rs`, `view.rs` and their tests | Every row described. Rows moved, not copied |
| I. Visible focus | 8 | `src/ui/style.rs`, `src/ui/theme.rs`, `src/ui/table.rs`, `src/ui/item.rs` | The focus bar. `HOVER` at 16 percent |
| J. Calm static under Reduce motion | section 5.8 | `src/menus/hud/snow.rs` and its test | With the setting on: two changes a second, half the bars, dropouts that fade |

Overlaps. Task H and the crosshair agent both add rows to `src/menus/options/pages.rs`: land the crosshair branch first and let H move its rows. Task I changes a token that every page reads, so the lead looks at one shot of each page after it.

Stretch, after C: the feed of item 11 (`src/ui/toast.rs` new, `src/ui/mod.rs`, `src/menus/hud/mod.rs`, `src/menus/hud/prompt.rs`, `src/craft/pack` where `Notice` is sent).

For 0.15: items 1, 12, 13, 14, 15, the new options of section 5, and item 11 if it missed the slice.

### 3.3 The owner's rules: where the code breaks them, and the one this review argues with

The rules stand. They are good rules, and two of them are what the best references do: The Long Dark's white on black, and a HUD that depends on where the player is.

Where the code breaks them today. These are faults to fix, not rules to change.

- No borders: `src/menus/hud/robot_hud.rs` and `src/menus/hud/foe/boss_bar.rs` set `BorderColor`.
- The type scale starts at 16: `robot_hud.rs` writes text at 11.
- Colour is a token with a meaning: both files and their raw colours.
- The HUD has no panels: the robot widget and the boss bar sit on near-opaque fills.
- Every action shows its key: section 1.7, and the legends of item 4.
- Every empty state says why: "Missing" in the workshop list says that, not why.

The rule this review argues with: "the in-game HUD over the live world has no panels", for one group of players. The numbers are in `src/ui/theme.rs` itself: over a pure white sky HUD `TEXT` keeps 3.8 to 1, `WARN` 3.7 and `DANGER` 2.7. The guidelines ask for 4.5 to 1, measured "against the lowest-contrast area", and suggest a solid backing whose opacity the player sets (Xbox guideline 102, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/102; Game Accessibility Guidelines, "at least 4.5:1", https://gameaccessibilityguidelines.com/provide-high-contrast-between-text-and-background/). The Long Dark's critic found the same on a like-minded HUD: faint elements "are often hard to notice at a smaller size". So the rule fails low-vision players under a bright sky, and the warnings fail first. The proposal keeps the rule as the default and adds a setting, "HUD backing", Off by default: On lays `PANEL` behind each HUD group, padded `S2`. Nobody who does not ask for it sees a panel. This is section 5.2.

A lesser point, raised and left to the owner. The compass and the minimap answer the same question on foot. The PC Gamer ranking in 2.1 speaks for the compass alone. A setting "Minimap: On, In the ship only, Off" would let the owner try the game without it on foot before deciding.

Nothing else in the rules causes a problem this review could find. Black and white, one font, no rounded corners, the spacing scale and "nothing is decoration" cost no usability, as long as state is carried by shape, fill and words, which black and white forces anyway.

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

A second research pass, run by a research agent of this session, added the references below. All were opened unless flagged.

| Reference | What it shows | Principle | Source |
| --- | --- | --- | --- |
| EVE Online star map rework (developer blog, 2014) | Continuous zoom from the galaxy down to stations, by wheel or double click. Stated goal: "consolidating the solar system map and the star map into one seamless map". The developer admits the 3D map has less strategic value than the 2D tools players made, and the beta shipped without search | One continuous map across scales beats one screen per scale. A 3D map does not win by being 3D | https://www.eveonline.com/news/view/a-map-to-treasure |
| "No More Wrong Turns" (Game Developer, 2009) | 3D maps are "often too complicated to use quickly and easily". "Too many elements however can distract the player." | The more dimensions a map shows, the slower it reads. Flatten wherever depth carries no decision | https://gamedeveloper.com/design/no-more-wrong-turns |
| Globe views (EuroCarto 2026 abstract) | Three habits come from paper maps: north up, a pan that follows the hand, and zoom to the cursor. On a globe they cannot all hold. "Google Earth easily loses north-up". Each product keeps all but one. Losing north costs the user an extra action and "increases cognitive load" | On a globe, choose the one habit to give up, give up only that one, and offer one key back to north up | https://ica-abs.copernicus.org/articles/12/97/2026/ica-abs-12-97-2026.pdf |
| Mapbox interaction defaults | Wheel zoom anchors at the pointer, drag pan has inertia that decays, arrow keys pan, a double click zooms at the point | Zoom at the pointer, pan with decaying inertia, every mouse action has a key | https://docs.mapbox.com/mapbox-gl-js/api/handlers/ |
| Axis Maps cartography guide | Arrow keys for panning are "important for accessibility!". "It's generally a good idea to include some kind of reset button". Active filters stay visible with an easy way to clear them. A short hover label, then a fixed detail panel on click | Reset, visible filter state and two-stage detail are baseline map features | https://www.axismaps.com/guide/map-interaction |
| Zelda: Breath of the Wild map, reviewed by cartographers | Zoom snaps to set levels. "When zoomed out to the entirety of Hyrule, only labels for major regions are shown." Unexplored regions show a pattern, not a blank. Pins "disappear when you reach them, reinforcing that they're meant to be one-time beacons". Stamps are capped at 100 and never labelled. Pins dock to the edge of the minimap | Each zoom level has its own label set. A temporary beacon and a permanent note are two different objects | https://stamen.com/cartographers-play-video-games-a-review-of-the-map-in-the-legend-of-zelda-breath-of-the-wild/ |
| Breath of the Wild, pin from the world | A marker can be placed through the scope while looking at the world, or on the map | Let the player pin what they look at without opening the map | https://gamedeveloper.com/art/a-ui-ux-analysis-of-zelda-breath-of-the-wilds |
| Elden Ring map, reviewed by cartographers | The unrevealed map is "not a complete blank slate". Ten marker symbols, 100 markers. Faults: beacons "don't show on the other map when toggling between" layers, and "It's not clear what the isolines represent." | Player markers survive every change of layer. Every kind of line drawn has a legend | https://stamen.com/cartographers-play-video-games-a-review-of-the-map-in-elden-ring/ |
| Elden Ring markers | "Map markers are all a standard green", so they are hard to tell apart. The map "lacks a location preview" | Markers differ by shape. Selecting a place previews it | https://superjumpmagazine.com/analysing-the-ux-design-of-elden-ring |
| Starfield surface maps, before and after | At launch "nothing but a blue background covered in dots". Eight months later the fix: "you can see the terrain, all the detail on the terrain, trees, rocks, all the structures" | A surface map without the ground is not a map | https://kotaku.com/starfield-local-planet-town-map-scanner-xbox-help-1850797729 and https://www.gamesradar.com/games/rpg/it-took-eight-months-but-starfield-is-finally-getting-proper-surface-maps-in-the-rpgs-largest-update-since-launch |
| No Man's Sky galaxy map, player thread (2022) | "Its like you can only move towards the center or away from the center." A player "cannot center the view over a custom waypoint". No distances in the list of discoveries. The cursor snaps to systems the player did not want | Free pan in every direction, a command to centre on my waypoint, a distance on every list row, no snapping that overrides intent | https://steamcommunity.com/app/275850/discussions/0/6670425060426336790 |
| No Man's Sky Waypoint update | "The maximum number of Communication Station icons displayed at once has been reduced." | Cap how many marks of one class show at once | https://www.nomanssky.com/waypoint-update/ |
| Elite Dangerous, added after launch | "Partial name searching added to galaxy map", "Improved range display and route finding", icons for missions and stored ships on both maps, "System map camera controls are now much less sensitive" | Search, range and "my things" were fixes players demanded. They are the baseline | https://www.pcgamesn.com/elite-dangerous/elitedangerous-beta-300-update-is-cosmically-massive |
| Stellaris | The whole game is run "on a galaxy-wide scale from a single screen". State is drawn on the map object. A right click on a star gives its actions | The map is where the player acts, not a picture beside a menu | https://www.pcgamer.com/uk/why-i-love-stellaris-slick-interface |
| Mass Effect 2 galaxy map | The names of active missions sit on the map at the place they concern: "Information where and when you need it". The author adds that the map "did get a little bit crowded" | The reason to go somewhere is shown on the destination | https://thatgamesux.com/mass-effect-2s-galaxy-map-offers-information-when-you-need-it |
| Outer Wilds ship log (modding documentation of its data) | Two views of one record: by connection and by planet. A fact is a rumor or an explored fact. An entry can carry a "more to explore" flag. The planet view offers "Mark On HUD" | A log separates "heard of" from "been there", flags what is unfinished, and any entry can become a HUD marker | https://nh.outerwildsmods.com/guides/ship-log |
| Outer Wilds playtests (studio blog) | Playtesters "quickly resorted to jotting down their discoveries on a notepad", which "pretty much confirms that the onboard ship computer should keep track of your discoveries" | If testers reach for paper, the game owes them that record | https://www.mobiusdigitalgames.com/blog/demaking-outer-wilds |
| Death Stranding route | A route chained from markers on the map comes back as a dotted line in the world. The automatic route "just draws a straight line between two points" | A route planned on the map returns as a line in the world | https://www.shacknews.com/article/114831/how-to-plot-a-route-on-the-map-in-death-stranding and https://www.ludo.guide/guide/death-stranding-directors-cut/route-planning |

A warning the owner should read. Two of these sources speak against 3D maps: the EVE developers found their own 3D map less useful than flat ones, and "No More Wrong Turns" calls 3D maps slow to read. The owner asked for a 3D space map and this review supports it, on three conditions that sections 4.3 and 4.4 turn into requirements: a reference plane with drop lines (S3), a camera that cannot get lost (S1, S2), and one key that lays the map flat, seen from above (S17). With those, the 3D map is the present chart plus depth, and never less than the present chart.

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

S13. Pins work at every level. A pin can sit on a point of a planet, on a planet or moon, or on a system. The list shows them all with their parent, and a pin stays visible at every scale band (the Elden Ring fault in 4.2 is a marker lost on a change of layer). Raise `MAX` from 8 to at least 32; the references allow 100 (Breath of the Wild, Elden Ring) to 200 (Elite Dangerous). A pin has a name and one of six shapes the player picks; `PIN` stays its one colour. The pin key always adds; removing is an action on the card of the pin. The followed pin stays what it is today, the one the compass leads to; its marker over the world and on the compass uses its shape. Arriving at it stops the following and keeps the pin.

S14. The map opens on "me" every time, at the band that suits where the player is: the ground view on a planet, the system in space. The selection of the last visit is kept, so the card of the course target is there.

S15. Motion. Every camera move is eased and under half a second. With `Reduce motion` on, the camera cuts and the bands switch without the fade.

S16. Keyboard alone must do everything: arrows select, Plus and Minus zoom, a held modifier with arrows orbits, Enter focuses, and the Go, pin, list, search and "me" keys. All of them are bindable and shown through `ui::keys`, never as letters in a sentence.

S17. One key lays the map flat: the camera eases to straight above the plane, north up, and the picture is then the chart of today. The same key tilts it back. The map remembers the choice. A player who finds 3D slow keeps a 2D map and loses nothing (see the warning at the end of 4.2).

S18. No snapping against intent. The pointer selects the mark under it, or the nearest within a few pixels, and nothing else. Pan is free in every direction of the plane. Drag has a short decaying inertia, as `src/computer/coast.rs` gives it today, and any key press stops it.

S19. Every list row and every card shows a distance, in the unit `src/computer/gaps.rs` picks.

### 4.5 The planet: globe and ground map

P1. Offer both, by scale, in one zoom. Far out the planet is a globe the player turns. Below a threshold (about a twentieth of the way around) the picture becomes a flat ground map, north up, centred where the globe was looked at. At that scale a flat map has no visible distortion and is easier to read and to pin on. The switch is a cross fade inside the continuous zoom of S4.

P2. The globe turns under the pointer: the point grabbed stays under the pointer. North stays up; the globe does not roll. Of the three habits of a flat map, the globe keeps north up and the pan that follows the hand, and gives up exact zoom to the cursor: the wheel zooms toward the pointer as well as it can without turning north away (the EuroCarto abstract in 4.2). The line between day and night is drawn, since it is real and helps orientation.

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
- Press the flat key in the system and in the galaxy: the picture is the chart seen from above, north up, and the same key tilts it back.
- Follow a pin, walk to it, open the map: the pin is still there and no longer followed.

## 5. Accessibility

Two guideline sets are used. The Xbox Accessibility Guidelines, cited as XAG with their number, at https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101 and its sibling pages. The Game Accessibility Guidelines, cited as GAG, at https://gameaccessibilityguidelines.com/full-list/.

What we already have, and should say so in the release notes: one setting scales the whole interface, keys follow the keyboard layout, most keys can be rebound with a reset, conflicts are named, mouse sensitivity and invert Y, field of view from 60 to 110, head bob, speed effects, hitstop, blood, reduce motion, mono sound, separate volumes, a marker setting with a minimal step, and every setting saved and reachable from pause.

### 5.1 Text size

- The rule. On a PC text is at least 18 pixels at 1080p, measured from the top of the tallest letter to the bottom of the lowest, and scales to 200 percent of that without loss (XAG 101, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101). GAG is stricter: 28 pixels at 1080p is a floor, "aim to exceed it" (https://gameaccessibilityguidelines.com/use-an-easily-readable-default-font-size/).
- Where we are. The interface scales with the window height, so `FONT_SMALL` = 16 at 720 is a 24 pixel font at 1080: above the Xbox floor, under the GAG one. At interface size Small it is 18, on the floor. At Large it is 30. The widget of `robot_hud.rs` at 11 is 16.5 at 1080 and fails.
- Change, 0.14: fix the 11 pixel text (item 2). Describe Small as "below the size we recommend" in `describe.rs`.
- Change, 0.15: add a step "Larger 150%" to `InterfaceSize` (`src/settings/gameplay.rs`), which gives 36 pixels at 1080 and meets the 200 percent rule. Every page must then fit: the fit tests that run at Large run at 150 too, and pages scroll in one direction only, as XAG 101 asks.
- Sentence case and left alignment, which XAG 101 asks for, are already our rules. The capitals of section titles are one or two words and exempt.

### 5.2 Contrast

- The rule. 4.5 to 1 for text and for important marks, 3 to 1 for large text and for inactive controls, 7 to 1 in a high contrast mode. Over a picture, measure against the worst spot, and offer a solid backing with adjustable opacity (XAG 102, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/102).
- Where we are, from the numbers in `src/ui/theme.rs`. On `PANEL` over a white sky: `TEXT` 5.8, `TEXT_2` 3.9, `PIN` 4.3, `ACCENT` 3.2. On the HUD with its shadow over a white sky: `TEXT` 3.8, `WARN` 3.7, `DANGER` 2.7. So secondary text on a panel, the accent, and all HUD text under a bright sky are under 4.5.
- Change, 0.15: a setting "High contrast" in the Accessibility tab. On: `PANEL` and `PANEL_BLUR` go to 85 percent, `TEXT_2` to white at 85 percent, `HAIRLINE` to 40 percent, and the HUD gets its backing (the "HUD backing" of section 3.3, which can also be set alone). The lead recomputes the ratios with the method already used for the comments of `theme.rs` and writes them there.
- The HUD shadow lies down and right only. A second copy up and left would make it an outline, which GAG names as the fallback when there is no backing ("prominent outlines and shadows", https://gameaccessibilityguidelines.com/provide-high-contrast-between-text-and-background/). Bevy 0.20 gives one `TextShadow` per text, so this costs a second text node per HUD line: do it only if the backing is refused.

### 5.3 Colour vision

- The rule. "Color alone should never be used to represent information" (XAG 103, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/103). "Use colour as a back-up" to text, symbol, pattern or shape; a filter over the whole screen is "a blunt instrument"; about 8 to 10 percent of men have a red and green deficiency (GAG, https://gameaccessibilityguidelines.com/ensure-no-essential-information-is-conveyed-by-a-colour-alone/).
- Black and white is an advantage here: most of our state is already shape and tone. The places where hue alone carries a fact:

| Where | Today | Change |
| --- | --- | --- |
| Robot parts, `robot_hud.rs` | Green to red by health | Fill height, plus `WARN` and `DANGER` with the `Danger` icon and the part named in words (item 2) |
| Recipe state, `catalog_ui.rs` | `ACCENT` "Ready" against `WARN` "Missing" | Icon and words (item 7) |
| `WARN` against `DANGER` everywhere | Orange against red, close for many eyes | `DANGER` always carries the `Danger` icon; `WARN` carries none or `Info` |
| A blocked course on the map | `WARN` line | Dashed line as well (S9) |
| Friends, `src/map/palette.rs` | Twelve colours, one per player | Add the first letter of the name in the mark, on the map and the minimap |
| Two compass marks on one bearing | 100 against 40 percent opacity | Keep, and offset the one behind by 4 pixels down so both shapes show |
| Chosen against current row | `SELECT` (blue tint and bar) against `HOVER` | Already two channels with the bar; item 8 adds the focus bar |

- No colour filter is proposed. The fixes above remove the need.

### 5.4 Remappable keys

- The rule. Every control can be remapped in the game, the Escape key included, with presets and a reset, and every prompt shows the new key (XAG 107, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/107; GAG, https://gameaccessibilityguidelines.com/allow-controls-to-be-remapped-reconfigured/). The game is fully usable with the keyboard alone. A key capture says how to leave it (XAG 112).
- Where we are. 34 actions can be bound (`src/menus/options/binds.rs`). Not bindable: break (`PICK_KEY`, H), reload (R), the hotbar digits, attack, aim and place on the mouse, the letters of the pack, the workshop, the chest and the map, and Escape. `rebind.rs` reads keyboard keys only, so no mouse button can be given to an action. Mouse look has no key alternative.
- Change, 0.14: item 3, so that what is shown is true.
- Change, 0.15: item 15. Also: a capture row reads "Press a key. Esc cancels." while it waits; Left-handed and Arrows presets beside the reset; arrow keys can turn the view (the ship already has turn keys), so the mouse is not essential.

### 5.5 Hold or toggle

- The rule. Holding "requires much greater motor ability than pressing"; offer a toggle as a setting (GAG, https://gameaccessibilityguidelines.com/avoid-provide-alternatives-to-requiring-buttons-to-be-held-down/). XAG 107 cites The Long Dark, whose option "converts all press and hold actions into press actions". The Last of Us Part II and God of War Ragnarök set hold or toggle per action (https://blog.playstation.com/2020/06/09/the-last-of-us-part-ii-accessibility-features-detailed/, https://blog.playstation.com/2022/05/19/god-of-war-ragnarok-accessibility-features-revealed/).
- Where we are. The mode is fixed and written into the label: "Crouch (hold)", "Wings (toggle)", "Throw (hold)", and sprint is held.
- Change, 0.15: one row per held action in the Accessibility tab, section Hands: Crouch, Sprint, Throw, Aim, each "Hold" or "Toggle". The label of the action loses its bracket. For Throw, toggle means: press to start the wind-up, press again to release. Dragging in the pack gets its key twin in item 12, which XAG 107 asks for by naming click and drag among path-based gestures.

### 5.6 The crosshair

Another agent is adding size and colour. To make the set complete:

- Offer size and contrast; the default can keep the style (GAG, https://gameaccessibilityguidelines.com/provide-a-choice-of-cursor-crosshair-colours-designs/).
- Colour: do not offer a free colour wheel. Offer White (default), Black, and the tokens `ACCENT` and `PIN`, so the palette holds. Add "Outline: Off, Thin, Thick": a dark edge around the dot and the ticks does more for visibility over snow or sky than any hue, and it is the HUD shadow idea applied to the crosshair.
- Size: three or four steps on the 4 pixel grid, for the dot and for the ticks of `src/menus/hud/reticle.rs` together.
- "Dot: Always, With a tool, Never". God of War Ragnarök offers an always-on centre dot in three sizes and seven colours, partly against motion sickness (same PlayStation source). Always-on helps players who get sick in first person.
- Show the crosshair live beside the rows while they are focused, over a light and a dark sample: a setting previews what it changes (XAG 114, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/114).
- The reticle already tells "in reach" by closing its ticks and a hit by four corners: shape, not colour. Keep that whatever the colour chosen.
- Shooters go further (outline opacity and thickness as numbers, inner and outer lines). The pages for Halo Infinite and Valorant did not open and are snippets only (section 6). We do not need that depth.

### 5.7 Captions and visual cues for sound

- The rule. Caption the sounds that matter, apart from speech subtitles and with their own switch (GAG, https://gameaccessibilityguidelines.com/provide-captions-or-visuals-for-significant-background-sounds/; in one game 14 percent of players used it). Critical sound needs a visual with its kind and its direction (XAG 103). Subtitles: on by default or offered before the first sound, at the text size of 5.1, 40 characters a line and two lines at most, on a solid backing of adjustable opacity, the speaker named, arrows for direction (XAG 104, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/104).
- The model that suits us is Minecraft's: a short list in a corner, each line a source and a verb in plain words ("Rabbit squeaks"), a "<" or ">" for a source off screen, the line fading as the sound fades (https://minecraft.wiki/w/Subtitles). It is text, it needs no colour, and it is the feed of item 11.
- Our cues that carry a fact, from `src/audio/cue.rs`, and their words:

| Cue | Caption |
| --- | --- |
| Thunder | "Thunder, far" or "Thunder, near", with a side arrow |
| An animal call | "<name> calls", with a side arrow; "Something calls" for a species not yet seen |
| A blow that lands or glances out of view | "Hit" or "Glancing hit" |
| A swing that meets nothing | "Miss", since today only the whoosh says it (`reticle.rs`) |
| Warp spool, fire, exit | "Warp drive charging", "Warp", "Out of warp" |
| Another ship's shock wave | "Sonic boom", with a side arrow |
| The companion speaks | A subtitle with its name, if the line has words |
| A hard landing | "Hard landing" |

- Change, 0.15: "Captions: Off, On" and "Caption backing" in the Accessibility tab, section Hearing; the cues above write to the feed. A sound that repeats (thunder in a storm) renews its line, it does not add one.
- A storm at night is told by flashes too; no change needed there.

### 5.8 Motion and flashing

- The rule. Offer to turn off camera shake, head bob and animated backgrounds (XAG 117, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/117). A picture fails when it flashes more than about three times a second over about a fifth of the screen (XAG 118, https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/118). GAG gives three flashes a second over a quarter of the screen, and counts more than five moving high-contrast stripes as a trigger; never call a setting "epilepsy safe" (https://gameaccessibilityguidelines.com/avoid-flickering-images-and-repetitive-patterns/).
- A risk in our code. `src/menus/hud/snow.rs` draws eight bars of noise across the view that change 20 times a second (`RATE`), up to nine tenths of them at once, with dropouts that black the screen at 92 percent. On a badly hurt head that is a full-screen flicker far past both limits. Nobody has measured it; it should be treated as failing until someone does.
- Change, 0.14 if the lead agrees, since it is small and a safety matter: with `Reduce motion` on, the static changes twice a second, shows half the bars at half the opacity, and a dropout fades in and out over half a second. The meaning stays: the head is hurt.
- `Reduce motion` today only calms the title slides (`src/screens/slides.rs`). In 0.15 it should also cut the camera flights of the map (S15), the fades between map bands, and the banner's movement. Describe it so: "Calms flashes, static and moving pictures."

### 5.9 First start and wording

- Offer the accessibility settings on first launch, or have defaults that already comply (XAG 112). Proposal, 0.15: the first start shows one page before the title with four rows only: Interface size, Captions, High contrast, Hold or toggle, and "Continue". Everything is in Settings later.
- The wording of an option is part of it. Celeste changed "We believe that its difficulty is essential to the experience" after a player said it felt "othering" (https://www.vice.com/en/article/celeste-assist-mode-change-and-accessibility/). Our descriptions say what a setting does and never who it is for.
- The interface should read at the level of a young teenager (XAG 114). Our plain-words rule already asks for that. The words to fix are the abbreviations of the new screens: "SHD", "DEF", "x5", "Max".

## 6. Sources

Every page consulted on 2026-12-02. "Opened" means the page was read, through a tool that mostly returns a summary. "By the reviewer" marks the pages the reviewer opened; the rest were opened by the two research agents of this session.

### 6.1 Opened

Accessibility guidelines:

- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101 (also by the reviewer)
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/102
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/103
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/104
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/105
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/107 (also by the reviewer)
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/112
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/113
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/114
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/117
- https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/118
- https://gameaccessibilityguidelines.com/full-list/
- https://gameaccessibilityguidelines.com/allow-controls-to-be-remapped-reconfigured/
- https://gameaccessibilityguidelines.com/use-an-easily-readable-default-font-size/
- https://gameaccessibilityguidelines.com/provide-high-contrast-between-text-and-background/
- https://gameaccessibilityguidelines.com/ensure-no-essential-information-is-conveyed-by-a-colour-alone/
- https://gameaccessibilityguidelines.com/avoid-provide-alternatives-to-requiring-buttons-to-be-held-down/
- https://gameaccessibilityguidelines.com/provide-captions-or-visuals-for-significant-background-sounds/
- https://gameaccessibilityguidelines.com/include-interactive-tutorials/
- https://gameaccessibilityguidelines.com/if-the-game-uses-field-of-view-3d-engine-only-set-an-appropriate-default-for-the-expected-viewing-environment/
- https://gameaccessibilityguidelines.com/avoid-flickering-images-and-repetitive-patterns/
- https://gameaccessibilityguidelines.com/provide-a-choice-of-cursor-crosshair-colours-designs/
- https://gameaccessibilityguidelines.com/ensure-that-all-settings-are-savedremembered/
- https://gameaccessibilityguidelines.com/celeste-assist-mode

Games praised for accessibility:

- https://blog.playstation.com/2020/06/09/the-last-of-us-part-ii-accessibility-features-detailed/
- https://blog.playstation.com/2022/05/19/god-of-war-ragnarok-accessibility-features-revealed/
- https://news.xbox.com/en-us/2021/11/04/gaming-for-everyone-the-accessibility-features-of-forza-horizon-5/
- https://www.vice.com/en/article/celeste-assist-mode-change-and-accessibility/
- https://www.inverse.com/gaming/hades-god-mode-interview
- https://minecraft.wiki/w/Subtitles
- https://www.familygamingdatabase.com/accessibility/The+Long+Dark

Maps:

- https://www.shamusyoung.com/twentysidedtale/?p=33790 (first 100 000 characters; by the reviewer and an agent)
- https://www.gamesradar.com/the-starfield-map-is-the-one-thing-stopping-me-from-living-my-spaceflight-fantasy (by the reviewer and an agent)
- https://www.gamesradar.com/games/rpg/it-took-eight-months-but-starfield-is-finally-getting-proper-surface-maps-in-the-rpgs-largest-update-since-launch
- https://kotaku.com/starfield-local-planet-town-map-scanner-xbox-help-1850797729
- https://kotaku.com/starfield-new-3d-surface-city-maps-update-small-pc-rpg-1851453075 (served the article also listed as https://kotaku.com/starfields-tiny-cities-an-escape-from-tarkov-debacle-a-1851454626/4)
- https://www.gamepressure.com/elitedangerous/galaxy-map/z7739d (by the reviewer and an agent)
- https://elite-dangerous.fandom.com/wiki/Galaxy_Map (by the reviewer, with the headless fetch; the plain fetch answered 402)
- https://www.pcgamesn.com/elite-dangerous/elitedangerous-beta-300-update-is-cosmically-massive
- https://www.eveonline.com/news/view/a-map-to-treasure
- https://www.pcgamer.com/uk/why-i-love-stellaris-slick-interface
- https://thatgamesux.com/mass-effect-2s-galaxy-map-offers-information-when-you-need-it
- https://steamcommunity.com/app/275850/discussions/0/6670425060426336790
- https://www.nomanssky.com/waypoint-update/
- https://stamen.com/cartographers-play-video-games-a-review-of-the-map-in-the-legend-of-zelda-breath-of-the-wild/
- https://stamen.com/cartographers-play-video-games-a-review-of-the-map-in-elden-ring/
- https://superjumpmagazine.com/analysing-the-ux-design-of-elden-ring
- https://www.vice.com/en/article/how-i-learned-to-love-the-diy-map-in-breath-of-the-wild
- https://gamedeveloper.com/art/a-ui-ux-analysis-of-zelda-breath-of-the-wilds
- https://gmtk.substack.com/p/how-nintendo-solved-zeldas-open-world
- https://www.shacknews.com/article/114831/how-to-plot-a-route-on-the-map-in-death-stranding
- https://www.ludo.guide/guide/death-stranding-directors-cut/route-planning
- https://nh.outerwildsmods.com/guides/ship-log
- https://gamingtrend.com/reviews/little-big-universe-outer-wilds-review
- https://en.wikipedia.org/wiki/Outer_Wilds (first 100 000 characters)
- https://www.mobiusdigitalgames.com/blog/demaking-outer-wilds
- https://www.mobiusdigitalgames.com/blog/a-look-into-playtests
- https://www.mobiusdigitalgames.com/blog/more-playtest-review (nothing on navigation)
- https://ica-abs.copernicus.org/articles/12/97/2026/ica-abs-12-97-2026.pdf
- https://support.google.com/earth/answer/148115?hl=en (by the reviewer and an agent)
- https://docs.mapbox.com/mapbox-gl-js/api/handlers/
- https://www.axismaps.com/guide/map-interaction
- https://gamedeveloper.com/design/no-more-wrong-turns
- https://en.wikipedia.org/wiki/Zooming_user_interface (by the reviewer)
- https://en.wikipedia.org/wiki/Ben_Shneiderman (by the reviewer; does not quote the mantra)
- https://en.wikipedia.org/wiki/Information_visualization_reference_model (by the reviewer; does not quote the mantra)
- https://www.space.com/entertainment/space-games/why-space-games-still-struggle-with-the-scale-of-the-universe (by the reviewer; nothing on maps)
- https://interfaceingame.com/games/elite-dangerous/ (list of screens only)
- https://interfaceingame.com/games/no-mans-sky/ (list of screens only)

HUD:

- https://www.gamedeveloper.com/design/long-dark-survival-game-hud-ui
- https://pcgamer.com/videogame-hud-elements-ranked
- https://www.androidcentral.com/ghost-tsushima-creative-director-interview
- https://www.gamedeveloper.com/disciplines/-where-should-we-place-the-mini-map-
- https://www.gamepressure.com/elitedangerous/main-interface-elements/z8738f
- https://elib.dlr.de/220675/1/V_24_Neves_01-%20paper_AIAA_The_Navball.pdf (pages 1 to 14 of 16)
- https://en.wikipedia.org/wiki/Kerbal_Space_Program
- https://gamedeveloper.com/design/video-designing-i-dead-space-i-s-immersive-user-interface
- https://www.thegamer.com/dead-space-horror-ui/
- https://www.popmatters.com/107913-going-hudless-for-immersion-2496052745.html
- https://www.escapistmagazine.com/no-mans-interface/
- https://gamedeveloper.com/design/user-interface-design-in-video-games
- https://publications.lib.chalmers.se/records/fulltext/111921.pdf (abstract and contents only)
- https://www.wayline.io/blog/minimap-menace-waypoints-killing-exploration (a blog of low authority; not used)
- https://well-played-studios.itch.io/same-day-delivery/devlog/955758/the-struggle-of-the-directional-marker
- https://www.gamesradar.com/uk/the-making-of-outer-wilds (nothing on the HUD)
- https://gamedeveloper.com/design/outer-wilds-critical-analysis

Inventory, crafting, menus:

- https://minecraft.wiki/w/Inventory
- https://minecraft.wiki/w/Recipe_book
- https://terraria.wiki.gg/wiki/Inventory
- https://satisfactory.wiki.gg/wiki/To-Do_List
- https://satisfactory.wiki.gg/wiki/Craft_Bench
- https://steamcommunity.com/app/264710/discussions/0/3020122487780781919
- https://gamewith.net/subnautica-2/75999 (a guide site)
- https://www.gfinityesports.com/article/resident-evil-4-remake-inventory-system
- https://viniciuspim.github.io/TarkovCaseStudy.html (a student case study)
- https://www.digitaltrends.com/gaming/3-zelda-tears-of-the-kingdom-nitpicks/
- https://www.nintendolife.com/features/26-tweaks-that-make-zelda-tears-of-the-kingdom-better-than-botw?page=2
- https://gdcvault.com/play/1023107/Tenacious-Design-and-The-Interface (session description only)
- https://www.gamedeveloper.com/design/what-to-steal-from-destiny-s-ui
- https://www.gamingbolt.com/destinys-original-user-interface-was-pretty-bad
- https://kotaku.com/watch-the-evolution-of-destiny-s-user-interface-1782289001
- https://www.wurb.com/stack/archives/6774
- https://www.gamingbible.com/features/elden-ring-is-amazing-but-fromsoftware-is-still-making-mistakes-20220318
- https://kotaku.com/elden-ring-ui-ux-user-experience-interface-fromsoftware-1848637410
- https://kotaku.com/no-mans-sky-waypoint-update-inventorygate-1849660101
- https://www.shamusyoung.com/twentysidedtale/?p=43366 (first 100 000 characters)
- https://celiahodent.com/understanding-the-success-of-fortnite-ux/
- https://create.roblox.com/docs/production/game-design/onboarding-techniques
- https://kotaku.com/the-ten-commandments-of-video-game-menus-5955855
- https://www.gamedeveloper.com/design/create-better-game-settings-options-handy-checklist-
- https://researchdiscovery.drexel.edu/esploro/outputs/graduate/The-UX-of-settings-menus-in/991020340714604721 (abstract only)
- https://interfaceingame.com/ (home page; pictures not viewable)

### 6.2 Failed

Reference sites the brief named:

- https://www.gameuidatabase.com/ (403, title only)
- https://www.gameuidatabase.com/index.php (403)
- https://www.gameuidatabase.com/gameData.php?id=1099 (403, guessed address)
- https://interfaceingame.com/games/the-long-dark/ (404, guessed address)
- https://interfaceingame.com/games/subnautica/ (404, guessed address)
- https://interfaceingame.com/games/valheim/ (404, guessed address)
- https://interfaceingame.com/games/outer-wilds/ (404, guessed address)

Bot walls and payment walls:

- https://wiki.kerbalspaceprogram.com/wiki/Map_View (bot wall)
- https://wiki.kerbalspaceprogram.com/wiki/Navball (bot wall)
- https://web.archive.org/web/2024/https://wiki.kerbalspaceprogram.com/wiki/Map_view (the tool cannot fetch this host)
- https://web.archive.org/web/2024/https://wiki.kerbalspaceprogram.com/wiki/Maneuver_node (the tool cannot fetch this host)
- https://forum.kerbalspaceprogram.com/topic/210240-the-new-ui-for-ksp2-improvements-and-regressions-from-previous-concepts (403)
- https://elite-dangerous.fandom.com/wiki/System_Map (402)
- https://elite-dangerous.fandom.com/wiki/HUD (402)
- https://outerwilds.fandom.com/wiki/Ship_Log (402)
- https://outerwilds.fandom.com/wiki/Spaceship (402)
- https://outerwilds.wiki.gg/wiki/Ship_Log (401)
- https://zelda.fandom.com/wiki/Map (402)
- https://valheim.fandom.com/wiki/Crafting (402)
- https://valheim.wiki.gg/wiki/Crafting (401)
- https://subnautica.fandom.com/wiki/PDA (402)

Other failures:

- https://www.gamesradar.com/the-starfield-map-is-not-going-down-well (body truncated)
- https://pcgamer.com/what-no-mans-sky-could-learn-about-exploration-from-kerbal-space-program (body not loaded)
- https://robertsspaceindustries.com/spectrum/community/SC/forum/4/thread/3-23-ptu-feedback-new-starmap-and-areamap (title only)
- https://homeworldremastered.neocities.org/download/pdf/referenc.pdf (PDF not readable)
- https://www.giantbomb.com/profile/gamer_152/blog/markers-i-a-deep-dive-into-dead-spaces-ui/249377/ (403)
- https://forums.frontier.co.uk/threads/odysseys-hideous-first-person-hud.626374 (403)
- https://medium.com/@charliedeets/thoughts-on-mass-effect-andromedas-user-experience-7e8d2a684928 (403)
- https://medium.com/super-jump/armchair-vgux-no-mans-sky-9d91bb257e16 (403)
- https://medium.com/@brdelfino.work/ux-and-ui-in-game-design-exploring-hud-inventory-and-menus-5d8c189deb65 (403)
- https://www.trustedreviews.com/news/no-mans-sky-8-ways-it-can-be-better (530)
- https://bethesda.net/en/game/starfield/article/6WtjA0qCOiOWiPrCwDFjDt/starfield-may-update-highlights (403)
- https://psu.com/news/no-mans-sky-update-7-10-rolls-out-with-forsaken-traders-minimal-hud-mode-more-full-patch-notes-listed (500)
- https://devdocs.xbox.com/gaming/accessibility/xbox-accessibility-guidelines/109 (redirects to a home page)
- https://forums.warframe.com/topic/765560-waypoint-markers-coming-changes/?page=1 (403)
- https://www.moddb.com/news/update-128-the-big-hud-discussion (403)
- https://primagames.com/tips/elite-dangerous-starters-guide-user-interface-tips-training-modules (403)
- https://www.gamepressure.com/elitedangerous/sensor-panel-scanner/z8739c (404, guessed address)
- https://steamcommunity.com/app/1190460/discussions/0/3194737075879746177 (page shell only)
- https://www.gamesradar.com/top-7-amazing-video-game-maps-do-more-just-show-way-go (body truncated)
- https://www.gamesradar.com/finally-zelda-breath-of-the-wild-fixes-open-worlds-by-not-telling-you-anything (body truncated)
- https://pcgamer.com/17-tiny-things-that-drive-us-crazy-about-mass-effect-andromeda (body truncated)
- https://www.pcgamer.com/uk/the-new-elite-dangerous-update-makes-exploration-more-fun/ (body truncated)
- https://www.pcgamer.com/starfield-city-maps (body truncated)
- https://www.pcgamer.com/most-games-today-still-hide-common-avoidable-accessibility-issues/ (body not served)
- https://www.pcgamer.com/escape-from-tarkov-is-a-compelling-game-about-gear-and-how-we-store-it/ (body not served)
- https://gameaccessibilityguidelines.com/avoid-or-provide-option-to-disable-any-difference-between-controller-movement-and-camera-movement-such-as-weaponwalk-bobbing-or-mouse-smoothing/ (404)
- https://asgamedesign.blogspot.com/2021/03/valheim-menus.html (404)
- https://screenrant.com/resident-evil-village-inventory-re4-attache-case-better/ (404)
- https://www.gamesradar.com/the-hidden-value-of-video-game-main-menus-and-the-design-secrets-that-compel-you-to-hit-play/ (body not served)
- https://www.gamesradar.com/hades-god-mode-achievements/ (body not served)
- https://www.snackbar-games.com/features/new-game-truly-great-games-need-intuitive-menus (timeout)
- https://blog.playstation.com/2022/05/19/god-of-war-ragnarok-new-accessibility-features-detailed/ (404, wrong address; the right page opened)
- https://www.fortnite.com/news/visualize-sound-effects-fortnite-accessibility (403, guessed address)
- https://www.epicgames.com/help/fortnite-battle-royale-c-34254770/a25071786 (403)
- https://www.gamespot.com/articles/how-to-use-visualize-audio-effects-in-fortnite/1100-6498314/ (403)
- https://support.halowaypoint.com/hc/en-us/articles/4408122295444-Accessibility-features-in-Halo-Infinite (403)
- https://www.gamespot.com/articles/halo-infinite-multiplayer-accessibility-settings-let-you-move-beyond-red-vs-blue/1100-6494579/ (403)

### 6.3 Seen as a search snippet only

Nothing in this document rests on these alone, except where the text says "snippet".

- https://steamcommunity.com/app/359320/discussions/0/523083364935234323/?ctp=2
- https://forum.kerbalspaceprogram.com/topic/195106-change-focus-in-map-view-ps4
- https://steamcommunity.com/app/220200/discussions/0/2381701715723145926
- https://wiki.kerbalspaceprogram.com/wiki/Maneuver_node
- https://starcitizen.tools/3.23
- https://forums.frontier.co.uk/threads/why-doesnt-the-system-map-look-like-this.105398/post-1636611
- https://forums.frontier.co.uk/goto/post?id=8790439
- https://forums.frontier.co.uk/threads/galaxy-route-plotter-broken-after-ascendancy-update.629063
- https://forums.frontier.co.uk/threads/updated-symbols-for-scanner-radar.416631
- https://www.pressreader.com/australia/edge/20190620/282278141843961
- https://steamcommunity.com/app/1840080/discussions/4/4330852793645733776
- https://gdcvault.com/play/1018819/Crafting-Destruction-The-Evolution-of
- https://www.csit.carleton.ca/~rteather/pdfs/GEM2014_poster2.pdf
- https://sportskeeda.com/esports/valorant-a-complete-guide-mastering-crosshair-settings
- https://satisfactory.wiki.gg/wiki/Title_screen
- https://docs.luanti.org/for-players/inventory/
- https://forums.factorio.com/viewtopic.php?p=394594
- https://www.altchar.com/reviews/escape-from-tarkov-review-when-survival-feels-like-an-achievement-ae8eG7K0smm5
- https://devtrackers.gg/escapefromtarkov/p/2cda8a96-list-of-current-ui-ux-issues-possible-qol-improvements-megathread

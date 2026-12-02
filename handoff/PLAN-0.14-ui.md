# Plan for the interface of 0.14.0

Owner requests of 2026-12-02: "I don't like this blue primary colour in the game UI, it's weird. We should have a better design for all the UI in general, a better theme for the components, actual reusable components. Pop-ups that give good feedback whenever something happens in the game. Achievements and default quests, like a default achievement tree somewhere in the game with a nice UI, for the player to be a bit guided." Before that: "the game UI still feels really bad", "the map is really hard to use, same for the right sidebar".

Seven streams. One agent each, own worktree and branch from `next-0.14`. Agents never compile (`AGENTS.md`, The loop). The rules of `handoff/PLAN-0.14.md` apply to every stream.

## Decisions taken by the lead

- **No blue.** The interface is black and white, as the design rules already say. `ACCENT` becomes white: the primary action is a filled white control with `INK` text, selection is a white fill stronger than `HOVER`. Meaning colours stay and stay rare: `PIN`, `WARN`, `DANGER`, one colour per friend. The owner can veto: it is one token.
- **One kit.** Every screen is built from the components of `src/ui`. A screen that lays out raw nodes for something the kit has is a bug.
- **One feedback channel.** Any area writes a `ui::Toast` message (`src/ui/toast.rs`, already on `next-0.14`: `icon`, `title`, `detail`, `weight` of `Note`, `Good`, `Warn`, `Great`). Only the toast stream draws it.
- **Guidance is optional.** Quests suggest, they never block. The tracker can be hidden in settings.

## Streams

### U1. theme: no blue (branch `ui-theme`)

- Owns: `src/ui/theme.rs`, `src/ui/style.rs`, `src/ui/theme_tests.rs`, the design rules in `AGENTS.md` and `handoff/specs/ui-system.md`, and one-line edits wherever `ACCENT` or `SELECT` is used (49 places).
- Change `ACCENT` and `SELECT` as decided. Go through every use: where blue carried a meaning (the course on the compass, the map and the charts; the primary action; selection; meters), make sure the meaning is still readable without it, by fill, weight of tone, icon shape or position, and with contrast of at least 4.5 to 1 on `PANEL` and with the HUD shadow over a bright sky.
- Tidy the tones: a short documented ramp for surfaces (panel, raised, hover, selected, pressed, disabled) and for text, each used for one thing.
- Tests: contrast of every text and fill pair; no chrome colour outside the tokens.

### U2. kit: reusable components (branch `ui-kit`)

- Owns: new files under `src/ui` (not `theme.rs` colours, not `toast.rs`), and the screens of `src/menus` except `src/menus/hud` and `src/menus/options` rows that the crosshair stream touches. Does not touch `src/map`, `src/craft/ui`, `src/computer`.
- Inventory what exists (`widgets`, `item`, `tile`, `section`, `table`, `meter`, `state`, `chrome`, `page`, `scroll`, `tooltip`, `key_line`) and what screens build by hand. Then complete the kit so a screen needs nothing else: button (primary, plain, danger, icon-only with tip), toggle, stepper, slider, choice list, tabs, text field, search field, list row with primary action, card, stat, progress, badge, key hint, dialog with confirm and cancel, empty state, tooltip. Each has its states (rest, hover, focus, pressed, selected, disabled), keyboard and mouse, sound through the existing observers, and a doc line saying when to use it.
- Migrate the menus to it and delete what they stop using.
- A gallery screen behind the `dev` feature that shows every component in every state, for the owner and the probe.
- Tests: every component obeys the layout rules; focus moves through each.

### U3. toasts: feedback when something happens (branch `ui-toasts`)

- Owns: `src/ui/toast.rs` (keep the message as it is; add to it only if needed and say so), new `src/menus/hud/toasts*`, and one-line writers in the areas that have something to say.
- A stack at a fixed place of the HUD that never covers the crosshair, the hotbar or the compass: enters and leaves with durations from `src/ui/motion.rs`, respects reduce motion, holds by weight, merges repeats ("Iron ore +3" counts up instead of stacking), caps the stack, queues the rest. HUD rules: no panel over the live world, HUD shadow, `TEXT`. A `Great` toast is larger and has its own sound.
- Wire real events: item picked up, pack full, craft done, tool or part broken, pin dropped, course set or reached, home set, game saved, discovery of a body or a species, friend joined or left, entering and leaving atmosphere or water where useful. Never for something the player sees anyway each second.
- Settings: toasts on, important only, off.
- Tests: merge, cap, hold times, nothing under a menu.

### U4. journey: quests and the achievement tree (branch `journey`)

- Owns: a new area `src/journey` (model, tracking, save, screen, HUD tracker), its key in settings, one-line signals in other areas where no message exists yet.
- Model: a tree of achievements as data, each with a name, one sentence, an icon, what unlocks it and what it needs before it. Branches: survive (gather, craft, workbench, tools, armor, backpack, chest, home), creatures (field guide entries, a hunt, a boss), fly (wingsuit, ship, orbit, a moon, another planet, another star), build and friends (two seats, a friend aboard). About 40 nodes, all reachable in the game as it is: check each against real code.
- Default quests: the first hour as a chain that follows the tree from landing to the first flight to orbit, one current step shown with its key or place, and the next one offered when it is met. Skippable, hideable.
- Tracking from real game events, counted once, saved per world and per player, old saves load with nothing unlocked and then credit what the save already proves (items owned, bodies visited).
- Screen: the tree drawn as a tree, pan and zoom with mouse and keys, locked, available and done told apart without colour alone, the selected node with its sentence and progress, a count per branch. Opened by a key shown in the pause menu and the HUD hint.
- Feedback: writes `ui::Toast` with `Weight::Great` on an achievement and `Good` on a quest step.
- Tests: the tree has no cycle and no orphan; each trigger unlocks its node once; save round trip; the screen obeys the layout rules.

### U5. map: rethought from scratch (branch `map-3d`, running)

A 3D map of the system and the galaxy with continuous zoom, the 2D surface map kept, a new side list. Brief sent on 2026-12-02.

### U6. review against other games (branch `ui-review`, running)

Writes `handoff/specs/ui-review-0.14.md`. Its first slice becomes follow-up tasks after U1 to U4 merge.

### U7. crosshair size and colour (branch `crosshair-settings`, running)

## Merge order

U1, U2, U3, U7, U4, U5, then the tasks from U6. U1 first because every other stream reads the tokens. Conflicts in `src/ui/mod.rs` are expected and small.

## What the lead checks

Compile and tests per branch, then the probe with the gallery, the title screen, the pack, the map, the journey screen and a toast of each weight. The owner judges the look in the dev build.

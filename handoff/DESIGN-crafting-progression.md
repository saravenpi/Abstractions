# Design: a crafting interface where nobody is lost

Owner request: "Look online for good practices for a better crafting interface and system, so that people are
not lost, and there is a nice and hyping evolution of crafting something new and having to gather the
resources for it."

Base: branch `fix-caves-leaves` at `b859bfc0`. Track F of `handoff/PLAN-0.14.1-open.md` is rebuilding the
Workshop tab into a fixed two-column screen: a scrolling recipe list on the left, a fixed recipe panel on
the right with the craft action pinned at its bottom. Everything here sits on top of that layout and lands
after it.

This is a design. No code changed.

## The answer in short

The player is lost for three reasons. They see all 60 recipes at once from the first minute. What a recipe
needs is shown only while the workshop is open. And the hints tell them to "dig 0.6 m" when the game shows
no depth.

The fix, in order of value against cost:

1. Show the depth while digging, and say plainly when a pick cannot go deeper.
2. Write each hint for the planet underfoot, with its key, and link a missing part to its own recipe.
3. Open the workshop on what the player can make or nearly make.
4. Track one recipe: its have and need stay on the HUD while the player gathers, and a toast says when it is ready.
5. Make the first craft of each recipe a moment: a toast that says what the new thing opens.
6. Learn recipes by carrying their materials, so the list grows with the player.
7. Show the next rung: a mining branch in the journey and quest steps past the first tool.
8. Later: minerals in the field guide, and a vein struck offers a pin on the map.

Steps 1 to 5 keep every recipe the game has today and change no rule of the game. Step 6 changes what the
player sees first and is an owner decision.

## What the player meets today

### How a player learns of a recipe

They do not learn: every recipe is there from the start. The catalogue is one list of 60 recipes:
22 in `src/craft/build/catalog.rs`, 7 pickaxes in `catalog_picks.rs`, 15 weapons and guns in
`catalog_arms.rs` and 16 special rounds in `catalog_ammo.rs`. `catalog()` concatenates them.

The workshop opens on the All tab (`Bench::default`, `category: Category::All`, in `src/craft/ui/bench.rs`).
`filtered_recipes` in `src/craft/ui/catalog_ui.rs` returns every recipe for All. A new player with a spear,
a knife and nothing else reads 60 rows, almost all of them "Needs ...".

The Tools tab is a different thing: the solver proposes three tools for an intent (cut, pierce, crush,
throw) from what the pack holds. It already works the way a new player needs. It is the last tab.

### How a player finds what a recipe needs

Each recipe row says where it stands, under its name (`standing` in `catalog_ui.rs`): "Can make 3",
"Needs 2 flint, 1 stick" or "Needs a workbench". This is good and stays.

The right panel lists each ingredient with have and need and a hint (`ingredient_row` and `missing_hint`
in `src/craft/ui/catalog_panel.rs` and `src/craft/build/catalog.rs`). The hints come in three kinds:

- A tab to visit: "Make it in the Basics tab", "Make Spark or Brimstone Powder in the Basics tab", "Make it in the Weapons tab". The player must close the recipe, find the tab, then find the row.
- A place, written from the rules that place the ore (`Mineral::where_found` in `src/world/rocks/veins.rs`): "Break it on lava worlds and worlds with air. Dig >= 2.0m on any solid world."
- A hand-written line on a recipe: "Dig Copper >= 0.6m or Siderite >= 2m on any world", "Break Brimstone on hot worlds, or dig Pyrite >= 0.8m or Galena >= 1.2m".

The hints are true, because `veins.rs` writes them from `SEAMS` in `src/world/rocks/tune.rs`. But they are
written for every world at once, not for the one underfoot.

Once the screen closes, nothing of the recipe stays. The player must remember "3 copper, 3 sticks" while
digging.

### What gates progression

Three gates, all physical:

- **The station.** A recipe needs the workbench of the habitat or a placed workbench. By hand: wood recipes, torch, workbench, stone and bone tools (`src/craft/build/station.rs`, `NEEDED`, `HAND_STONES`).
- **Hardness.** A stone needs a pick one tier below the pick its own head makes: basalt or flint 1, copper 2, siderite 3, corundum 4, moissanite or lonsdaleite 5 (`mineral_tier`, `head_tier` in `src/craft/pack/pick/tier.rs`).
- **Depth.** Each pick tier digs to a limit: hands 1.2 m, tier 1 2.5 m, tier 2 4.5 m, tier 3 6.5 m, tier 4 8.5 m, tier 5 no limit (`dig_depth_limit`). Ores start at fixed depths: copper 0.6 m, cryolite 0.7 m, pyrite 0.8 m, quartz 1.0 m, siderite 2.0 m, corundum 3.5 m (`SEAMS`).

Weapon heads have their own three tiers, stone, metal and alien (`src/craft/arms/tier.rs`). The 24 minerals
came in 0.13; the single mining ladder came in 0.14 (CHANGELOG 0.14.0, Changed).

### How the game guides a player now

The journey (`src/journey/`) is an achievement tree of 42 nodes behind `P` and a chain of 15 quest steps
for the first hour (`quest.rs`). One step shows at a time as two lines on the left edge of the HUD
(`journey/hud.rs`). A done node writes a toast (`journey/judge.rs`, `achieved`).

The crafting part of the chain ends early: saw planks, place a workbench, "Press Enter at the bench, make a
tool". Then it moves to animals, the wingsuit and orbit. The survive branch of the tree
(`journey/tree/survive.rs`) has nodes for the first tool, a gun, a chest, armour and a backpack. It has no
node for a pickaxe, a pick tier, a mineral or a depth. `Deed` in `journey/deed.rs` has no deed for them
either.

A craft writes a note on the bench; `menus/hud/toasts/feed.rs` turns it into a toast of weight `Good`
(`words::bench`). The first copper pickaxe gets the same toast as the fortieth plank.

### Where a new player gets lost

1. **Sixty rows on the first open.** The All tab shows everything, from planks to lonsdaleite Aegis boots. The player cannot tell what to aim for next.
2. **A depth nobody shows.** The hint says "Dig >= 0.6m". The prompt says "Dig ground" (`menus/hud/prompt/said.rs`) and never how deep the hole is. The game knows it: `Digs::depth_at` in `src/world/digs/map.rs`.
3. **The wrong refusal.** At its depth limit a pick is refused with the hardness words: "Too hard! Needs a tier 2 pickaxe (copper)" (`dig.rs`, `reject_dig` is called for both cases). The player reads "the stone is too hard" when the truth is "your pick digs no deeper".
4. **Hints for every world but this one.** "Break it on lava worlds" says nothing about whether it lies here. The workshop knows the planet: `ui::here::Here` holds it.
5. **Tabs as directions.** "Make it in the Basics tab" sends the player on a search for a row.
6. **Needs vanish on close.** Nothing on the HUD remembers what the player came out to gather.
7. **No next goal after the first tool.** The quests stop crafting at "make a tool"; the tree has no mining ladder. The player does not see that copper opens siderite, which opens corundum.
8. **No moment.** A new tier feels like any other craft.

## What good practice says

Each finding is from a page read for this design. The URLs are bare so they stay visible.

### Pace the recipes; do not grant them all at once

Crashlands granted every recipe of a station when the station was built. Crafting "alternated between being
boring and overwhelming", and players skipped most recipes to rush the next station. The fix: a station
starts with a few key recipes that give direction, and the rest are found in the world. Many of the found
recipes speed up harvesting or open higher resources, so "Recipes got their own Loop!"
(Samuel Coster, https://www.gamedeveloper.com/design/how-we-unbroke-our-crafting-system).

Minecraft unlocks most recipes when the player holds a particular item; a few unlock on other triggers,
such as touching water for a boat. A notification in the top right corner says a recipe unlocked
(https://minecraft.wiki/w/Recipe_book).

Subnautica learns blueprints by scanning fragments; the number of fragments varies by object. Scanning a
fragment already known gives 2 titanium instead, so a scan is never wasted
(https://subnautica.fandom.com/wiki/Scanner_(Subnautica)).

Astroneer turns found items and samples into bytes in a research chamber, and bytes buy unlocks. An early
mission, "For Science!", asks the player to use the chamber, so research is also the tutorial
(https://astroneer.fandom.com/wiki/Research_Chamber).

### Filter to what can be made, group by kind

Minecraft's recipe book toggles between "Show all" and "Show craftable", groups recipes in tabs, and can
hide tabs with no known recipe. A recipe with missing materials shows its button in red; a click lays the
pattern in the grid (https://minecraft.wiki/w/Recipe_book).

No Man's Sky hides a technology blueprint once it is installed and shows it again if dismantled, so the
list holds only what can still be useful (https://nomanssky.fandom.com/wiki/Blueprint).

### Track the recipe while gathering

Satisfactory's to-do list sits on the right of the screen. The player adds a recipe from the codex, the
build menu or the craft bench. The list adds up the materials and shows the total needed against what the
inventory holds, with a bar per material that fills and ends with a tick. Items drop off the list once
made (https://satisfactory.wiki.gg/wiki/To-Do_List).

Subnautica added pinned recipes to the first game in the Living Large update
(https://unknownworlds.com/news/subnautica-living-large-update-released). In Subnautica 2, pinned recipes
"highlight when the player acquires resources relevant to those recipes"
(patch notes 1.2, https://kotaku.com/subnautica-2-buddy-system-update-co-op-1-2-patch-notes-unknown-worlds-2000726159).

### Say what an item is for

Terraria's Guide shows the recipes an item goes into, with the station each needs, when the player shows
him the item (https://terraria.wiki.gg/wiki/Guide).

Readable crafting needs no book: "Drop iron into the shape of a sword, and you have a sword", and in
The Last of Us "bottles and rags clearly translate to molotov cocktails"
(Bryant Francis, https://www.gamedeveloper.com/design/7-crafting-systems-game-designers-should-study).

### A visible ladder of goals

Satisfactory's milestones are its main progression. Only tier 0 is open at the start, in order; finishing
it opens tiers 1 and 2, and each phase of the space elevator opens two more. Each milestone shows its cost
and what it unlocks, so the next goal is always on screen
(https://satisfactory.wiki.gg/wiki/Milestones).

### What the sources agree on

- Start small and grow the list from what the player touches.
- Keep the goal on screen while the player gathers, as have against need.
- Tell the player the moment something new opens, and what it opens.
- Always show the next rung.

## The design

It keeps the owner's rules from `AGENTS.md`: no borders, black and white glass, every action shows its
key, every empty state says why, what the HUD shows depends on context, and what the player sees is real.
The last rule matters most here: no ore markers on the map or the compass. The game does not know where a
vein is until a dig strikes it (`mined_vein` rolls per cell), and the roadmap says "the scanner gives odds,
not a map" (ROADMAP 0.20). So "where to find" is words about this planet and its depths, and a pin the
player drops on a vein they really found.

### Step 1: show the depth, and the right refusal

**What the player sees.** Aiming at the ground, the prompt reads `Dig ground, 0.4 m down  H`. When the pick
is at its limit: `This pick digs to 2.5 m. A copper pickaxe digs to 4.5 m.` When the stone is too hard,
the line stays as it is: `Too hard! Needs a tier 2 pickaxe (copper)`.

**Why.** Every ore hint is a depth. Without a readout the player cannot follow them.

**Files.** `src/menus/hud/prompt/said.rs` (the "ground" line), the offer that carries the dig place, `src/craft/pack/pick/dig.rs` (split `reject_dig` into a depth refusal and a hardness refusal), `src/craft/pack/pick/tier.rs` (a words function next to `tier_name`).

**Test.** Unit tests on the words: the ground prompt with a depth, the depth refusal names the limit of the held tier and the next pick. A test that a dig at the limit of a tier 1 pick gives the depth refusal and a dig into siderite with a tier 1 pick gives the hardness one. The owner checks the prompt in a dev build.

**Cost.** Small. Does not touch the workshop, so it does not wait for Track F.

### Step 2: hints for this planet, with the key, and links to recipes

**What the player sees.** Under a missing ingredient:

- `Copper: dig 0.6 m down here. Aim at the ground, H.`
- `Brimstone: not on this world. It lies on lava and hot worlds.`
- `Sticks: a recipe.  Enter  Go to Sticks` in place of "Make it in the Basics tab". The key jumps the list to that recipe, on its tab.

**Why.** Hints today are written for every world. The workshop already knows the planet (`Here`), and
`Mineral::mined_on` and `lies_on` answer "here or not".

**Files.** `src/world/rocks/veins.rs` (a `where_here(record)` beside `where_found`, from the same tables), `src/craft/build/catalog.rs` (`missing_hint` takes the planet; the hand-written `hint` strings of `AnyMineral` give way to a hint built from each allowed ore, cut to the ones that lie here), `src/craft/ui/catalog_panel.rs` (the hint line and a "Go to" action on a recipe ingredient), `src/craft/ui/click.rs` and `keys.rs` (the action and its key).

**Test.** For a desert record: copper says "here" with its depth, cryolite says "not on this world" with its worlds. Every recipe ingredient that is itself a recipe gets a link to an existing recipe id. A test that the hint never names a depth a different table would give: build it from `SEAMS` only.

**Cost.** Small to medium. Touches the right panel, so it lands after Track F.

### Step 3: open on what matters

**What the player sees.** The workshop opens on the Craftable tab when it holds anything, else on a new
order of All: first what can be made, then what lacks one kind of thing, then the rest. A recipe that lacks
only one ingredient reads `Almost: needs 1 copper`.

**Why.** Minecraft's craftable filter and Crashlands' lesson: the first screen should point somewhere.

**Files.** `src/craft/ui/bench.rs` (default tab), `src/craft/ui/catalog_ui.rs` (`filtered_recipes` sorts, `standing` adds "Almost").

**Test.** A new kit pack opens on a list whose first row can be made by hand. The order is stable for equal rows. The empty state still says why.

**Cost.** Small. After Track F.

### Step 4: track a recipe

**What the player sees.** In the workshop, the right panel's footer gains `Track  F` beside Make. The
screen closes, and on the left edge of the HUD, under the quest tracker:

```text
Copper pickaxe
Copper  1 / 3      dig 0.6 m down here
Sticks  3 / 3
```

The lines follow the HUD rules: no panel, the HUD shadow, `TEXT`. A line that is met turns to `TEXT_2`
with a check icon; the other lines stay `TEXT`. Only the first missing line carries its hint, so the
tracker stays three or four lines.

A pick-up of a tracked material adds to the toast the game already writes: `Copper +2` gains the detail
`3 of 3 for Copper pickaxe`. When every line is met, one toast of weight `Good`: `Copper pickaxe is ready`
with `Make it at a workbench` or `Make it by hand, I` as the second line, by what the recipe needs.

After the craft the tracker clears by itself. Pressing `F` again on the tracked recipe stops tracking.

**Where it shows.** On foot and swimming only: a new `Element::Recipe` in
`menus::hud::context::elements`, in `FOOT` and in the swimming set. Gliding, in the ship and in warp it is
hidden. The quest tracker and this one share the left column; when both show, the quest step is first.

**Why.** Satisfactory's to-do list and Subnautica's pinned recipes. This is the step that answers "having to
gather the resources for it": the goal stays in view while the player gathers, and the toast lands at the
moment of getting what was needed.

**Files.** New `src/craft/track/` (the tracked recipe id, have and need from `ingredient_have`, the ready signal), `src/craft/ui/keys.rs` and `catalog_panel.rs` (the Track action), new `src/menus/hud/recipe.rs` (the HUD lines), `src/menus/hud/context/elements.rs` (the element), `src/menus/hud/toasts/feed.rs` and `words.rs` (the gain detail and the ready toast). The tracked id saves with the journey progress of the world and player (`src/journey/progress.rs`, `save.rs`), since that is already per world and per player. The layer rules hold: `menus` reads `craft`, not the reverse.

**Test.** Have and need follow the pack after a pick-up and a drop. The ready toast fires once when the last line is met and not again on more pick-ups. The tracker clears after the craft. `shown` contains `Recipe` on foot and not in the ship. The id survives a save and load. A recipe id that no longer exists loads as nothing tracked. Probe: open the workshop at the home bench, track the copper pickaxe, close, screenshot the HUD on foot; the lead looks for the tracker under the quest lines and nothing else moved.

**Cost.** Medium. After Track F.

### Step 5: the first craft is a moment

**What the player sees.** The first time a recipe is made in this world, the toast is of weight `Great`
(kept by the Important setting) with the recipe's icon: `First copper pickaxe`, and its summary as the
second line: `Tier 2. Breaks siderite, the meteoric iron buried 2 m down, and digs to 4.5 m.` Every later
craft keeps today's `Good` toast. The new item's slot on the hotbar under the workshop takes the `SELECT`
fill for a second, so the eye goes to it.

**Why.** Every source above tells the player the moment something new opens. The summaries already say
what each item opens; they only need to be said at the right moment.

**Files.** `src/journey/progress.rs` (the set of recipe ids made, saved with the world), `src/craft/build/catalog_craft.rs` or the workshop note (which recipe was made), `src/menus/hud/toasts/words.rs` (the first-craft toast), `src/craft/ui/hotbar.rs` (the short fill).

**Test.** First craft gives `Great`, the second gives `Good`. A world saved before credits nothing as made, so a player's next craft of each recipe gets one first-craft toast. The words are the recipe's summary.

**Cost.** Small.

### Step 6: learn recipes by carrying their materials

**What the player sees.** At the start the workshop lists the hand recipes and what the kit's materials
make. A recipe joins the list the first time the pack holds one of its key materials: the head ore of a pick
or a weapon, the plate ore of armour, the part of an animal of a round. A toast says it, weight `Note`:
`New recipe: Copper pickaxe`. The end of the list reads, in words: `24 more recipes to learn. Carry a new
material to learn what it makes.`

The next rung of each ladder is always listed even before it is learnt, as a goal: the next pickaxe and the
next weapon tier show with `Learn it: carry copper` in place of their needs.

**Why.** Crashlands and Minecraft. The list grows with the player, and each new material is a small reward
of its own: picking up the first copper opens three or four recipes at once.

**Files.** New `src/craft/build/learn.rs` (the rule: which inputs teach a recipe, and the next rung of each ladder), `src/journey/progress.rs` and `save.rs` (the known set), `src/craft/ui/catalog_ui.rs` (filter and the closing line), `src/menus/hud/toasts/feed.rs` (the learn toast). A world saved before learns at load from what its pack and chests hold, as the journey credits from state today.

**Test.** A new kit knows the hand recipes and nothing that needs copper. Picking up copper teaches every recipe with a copper key input, with one toast each and no toast at load. The next rung shows while unknown. Every recipe of the catalogue can be learnt: a test walks the catalogue and fails on a recipe no material teaches.

**Cost.** Medium. Owner decision, see below.

### Step 7: show the next rung

**What the player sees.** The journey tree gains a mining branch: `Stone pick`, `Copper`, `Copper pick`,
`Meteoric iron`, `Siderite pick`, `Corundum`, `Corundum pick`, `Diamond hard`. Each node says what it opens,
as the pick summaries do. The quest chain gains three steps after the first tool: `Make a stone pickaxe`,
`Dig copper 0.6 m down, H`, `Make a copper pickaxe`. The workshop heading names the pick the player holds
best: `Best pick: tier 1, digs to 2.5 m. Next: copper pickaxe.`

**Why.** Satisfactory's milestones: the next goal and what it unlocks are always on screen. Today nothing
shows the ladder until the player hits it.

**Files.** `src/journey/deed.rs` (new deeds appended last, since their keys are saved: best pick tier, minerals carried), `src/journey/track/pack.rs` (raise them from the pack), new `src/journey/tree/mine.rs` and `tree/mod.rs`, `src/journey/quest.rs`, the workshop heading in `src/craft/ui/view.rs`.

**Test.** Holding a copper pickaxe unlocks `Copper pick`. A world saved with a corundum pick is credited the whole branch at load without toasts. The quest steps meet in order. The tree layout tests still hold with the new branch.

**Cost.** Medium.

### Step 8, later: minerals in the field guide, and pins on veins

**Field guide.** A Minerals list beside the species: the 24 minerals, unknown until held, each with where
it lies on this planet (step 2's words), the pick it needs, and the recipes it goes into, as Terraria's
Guide does. The pack detail of a mineral (`src/craft/ui/grid_detail/kinds.rs`) gains the same "Used in"
line. Files: `src/fauna/guide/` grows a second list. Cost: large.

**Pins.** When a dig strikes a vein, the toast offers `Pin it  B` (the pin key), and the pin is named
`Copper vein, 1.1 m`. The pin is real: it marks a place the player dug. Files: `src/map/pins.rs`, the dig
toast. Cost: small, after step 4.

## The order, by value against cost

| Order | Step | Value | Cost | Waits for |
| --- | --- | --- | --- | --- |
| 1 | Depth readout and the right refusal | High | Small | Nothing |
| 2 | Hints for this planet, links to recipes | High | Small to medium | Track F |
| 3 | Open on what can be made | Medium | Small | Track F |
| 4 | Track a recipe on the HUD | High | Medium | Track F |
| 5 | First-craft moment | Medium | Small | Nothing |
| 6 | Learn recipes by carrying materials | High | Medium | Steps 3 and 4 |
| 7 | Mining branch and quest steps | Medium | Medium | Nothing |
| 8 | Minerals in the field guide, vein pins | Medium | Large, small | Step 2 |

Steps 1, 5 and 7 touch no file of Track F and can start now.

## Decisions for the owner

1. **Discovery (step 6).** Hide recipes until learnt, or keep all 60 visible and rely on steps 3 and 4? Hiding is the stronger fix and the bigger change. The roadmap's 0.20 says "no recipe and no weapon is written by hand", so the catalogue itself may later give way to the solver; is discovery worth building on it now?
2. **How many tracked recipes.** One (simplest, the HUD stays quiet) or up to three (Satisfactory lists many)?
3. **The Track key.** `F` is the use key in the world but free inside the workshop. Another letter?
4. **Where the tracker sits.** Under the quest step, or in its place while a recipe is tracked?
5. **The first-craft moment.** A `Great` toast and a slot fill only, or also a sound or a slow turn of the item in the right panel?
6. **The default tab (step 3).** Craftable first, or All sorted with the craftable on top?
7. **More quest steps (step 7).** Extend the first-hour chain into the mining ladder, or keep the chain short and let the tree carry it?
8. **Hints that name other worlds.** "It lies on lava worlds" could name the nearest lava world the charts know. Useful, but it points off-planet early. Yes or later?

## Sources

Read for this design:

- https://minecraft.wiki/w/Recipe_book
- https://terraria.wiki.gg/wiki/Guide
- https://satisfactory.wiki.gg/wiki/Milestones
- https://satisfactory.wiki.gg/wiki/To-Do_List
- https://unknownworlds.com/news/subnautica-living-large-update-released
- https://kotaku.com/subnautica-2-buddy-system-update-co-op-1-2-patch-notes-unknown-worlds-2000726159
- https://subnautica.fandom.com/wiki/Scanner_(Subnautica)
- https://astroneer.fandom.com/wiki/Research_Chamber
- https://www.gamedeveloper.com/design/how-we-unbroke-our-crafting-system
- https://www.gamedeveloper.com/design/7-crafting-systems-game-designers-should-study
- https://nomanssky.fandom.com/wiki/Blueprint

Read, nothing usable: https://valheim.fandom.com/wiki/Crafting (the page lists recipes and does not say how
they are discovered; the editors mark it for deletion).

Failed, not used:

- https://valheim.wiki.gg/wiki/Crafting (HTTP 401)
- https://astroneer.fandom.com/wiki/Research (HTTP 402)
- https://subnautica.fandom.com/wiki/Scanner (HTTP 402, then only a disambiguation page)
- https://progameguides.com/news/subnautica-below-zero-snowfox-update-patch-notes-new-vehicle-creatures-and-recipe-pinning/ (HTTP 403)

Not covered: Valheim's discovery by touching materials, Satisfactory's MAM, and No Man's Sky's tracked
recipes. No page read describes them, so the design does not lean on them.

## Owner decisions (2026-12-03)

1. Recipes are learnt by carrying a key material. The next rung of each ladder stays listed as a goal.
2. One tracked recipe at a time, with `F` in the workshop.
3. A first craft gets the `Great` toast and the item turns slowly in the recipe panel. No sound.
4. The first-hour quests extend into the mining ladder, with a mining branch in the journey tree.

Lead defaults, open to change: the tracker sits under the quest step; the workshop opens on All with the
craftable recipes first; hints name only worlds the player has already visited.

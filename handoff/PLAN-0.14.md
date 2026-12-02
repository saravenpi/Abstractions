# Plan for 0.14.0

Owner requests of 2026-12-02, split into ten streams. One agent per stream, each in its own worktree and branch. Agents never compile (see `AGENTS.md`, The loop). The lead merges into `next-0.14`, builds one branch at a time, runs the tests and the probe, then releases from `staging`.

## Rules for every stream

- Read `AGENTS.md` first. Follow the code rules, the Bevy rules and the design rules.
- Stay inside the areas your stream owns. If you must touch another stream's area, keep the edit to a few lines and name it in your report.
- Find the root cause before you change anything. Each request names a symptom.
- Write or rewrite the tests that hold the new behaviour.
- `cargo fmt --all` and `filet check .` before each commit. Conventional Commits, no co-author line.
- Add a line under `## [Unreleased]` in `CHANGELOG.md` for what the player notices. Put it at the end of the right subsection to keep merges simple.
- Final report: commit hashes, exact test filters to run, probe stages and what to look at, and what you could not check.

## Streams

### 1. reach: attacks match the body

Owner: "bosses hit me from so far away", "creatures attack me with so much range when their body shows nothing, it feels like invisible attacks, even between creatures", "the shockwaves on the ground do not follow the curves of the map".

- Areas: `src/fauna/attack`, `src/fauna/collide`, boss attack code and its tests (`tests_boss.rs`, `tests_hunt.rs`), the shockwave effect.
- An attack lands only when a visible part of the attacker (or a visible projectile or wave) reaches the target. Derive reach from the drawn body: its parts and its scale. This holds for creature against creature too.
- Telegraphed boss attacks (`Seismic Slam`, `Rampage Charge`, `Bio Barrage`) damage only inside what the player can see: the ring of the wave, the path of the charge, the projectiles.
- The shockwave ring is laid on the ground: it follows the terrain height along its whole circle and stays readable on slopes.
- Tests: a target one metre past the visible reach takes no damage; a ring vertex sits on the ground height.

### 2. creatures: realistic looks

Owner: "eyes, horns, antlers and mouths are not realistic, they look like Roblox. Scales, fur, skin. Real creatures, still procedurally generated, not low poly".

- Areas: `src/fauna/mesh.rs`, `src/fauna/looks.rs`, `src/life/body`, `src/life/tissue`, `src/skin`. Not `src/fauna/attack`.
- Eyes: a real eyeball with sclera, iris, pupil shape by kind (round, slit, bar), a wet highlight and lids. Placed by skull shape, front for hunters and side for grazers.
- Horns and antlers: curved, tapered, ridged horns; branching antlers grown by a rule, with tines. Enough segments to read as round.
- Mouths: jaws that fit the diet, with lips, teeth or a beak, and an inside.
- Covering: procedural scales, fur and bare skin as material detail (normal and roughness variation, pattern by kind), picked from the tissue of the kind.
- Smoother bodies: more segments and smooth normals near the camera. Keep the existing levels of detail and budgets for far animals: the detail goes to the near level only.
- Everything stays seeded and deterministic. Frozen hashes that change are updated on purpose and listed in the report.

### 3. caves: walkable and closed

Owner: "it is impossible to go underground, it keeps putting us back up", "cave entries have no walls in some places and we can see under the map".

- Areas: `src/world/caves`, `src/world/footing.rs`, `src/world/digs`, the code that keeps the body above ground (`src/player`, `src/avatar/ground.rs`) only where it causes the push.
- Find what lifts the body to the surface height when it stands below it, and make it accept cave floors and dug holes: the ground under the body is the collider under it, not the height field.
- The cave mesh closes against the terrain: the mouth has a full wall ring joined to the hole cut in the ground, with no gap at any level of detail. The surface chunk is cut exactly where the mouth is.
- Tests: a body placed on a cave floor stays there for 120 frames; every edge of a mouth ring is shared with a wall or the terrain cut.

### 4. glide: symmetric pitch

Owner: "when gliding, W and S should pitch equally and more. Hard to pitch right now, and up and down are not equal".

- Areas: `src/gear` (`servo.rs`, `aero.rs`, `input.rs`, `tune`).
- Same pitch rate and same authority for nose up and nose down, and a higher rate. Keep the stall and the dive limits physical.
- Tests: holding W for one second and S for one second from level flight give opposite and equal pitch changes within 5 percent.

### 5. inventory: mouse, drag and drop, armor panel

Owner: "we cannot drag and drop items to reorder them", "in chests the mouse is disabled, we cannot move items in and out", "armor slots are too close to the grid. Like Minecraft: a 3D view of our character with its stats, and the armor slots beside it at the right spots".

- Areas: `src/craft/ui`, `src/craft/pack` (view side), `src/craft/chest` (view side), `src/menus` where the pack screen lives.
- Drag and drop with the mouse in the pack, the hotbar, the armor slots and the chest: pick up, drop, swap, split a stack with the right button. Keys keep working.
- In the chest screen the cursor is free and both grids take the mouse.
- Pack screen layout: on the left a live 3D view of the robot (render to texture, slow turn, shows worn armor and backpack) with health, shield and armor stats; the four armor slots stand beside the head, chest, legs and feet; the pack grid is apart on the right with a clear gap. Follow the interface system (`handoff/specs/ui-system.md`).
- The grid draws as many slots as `pack` reports: stream 6 adds capacity from a backpack. Read the capacity through one function and do not hardcode 24.

### 6. wear: armor and backpack on the robot

Owner: "the armors should show for real on the robot 3D model", "with animal skin we could craft backpacks to hold more stuff, and the backpack should show on the back of the character and render well even with armor on".

- Areas: `src/avatar` (`dress.rs`, `mesh`), `src/craft/armor`, `src/craft/pack` (model side), `src/craft/matter`, recipes.
- Each worn armor piece is a mesh on the matching part of the robot, in first person where visible and in third person, and on other players in multiplayer.
- New item: backpack, crafted from animal hide (add the hide drop if there is none). Sizes by tier. Worn in its own slot. It adds pack rows. Taking it off with items in the extra rows is refused or spills them: pick one and test it.
- The backpack mesh sits on the back and clears the chest armor and the wings of the gear.
- Save and net: the worn backpack and the extra slots are saved and synced. Keep old saves loading. If the protocol changes, bump it and say so.
- Expose the pack capacity as one function for stream 5.

### 7. workbench: crafting needs a station

Owner: "crafting only at the workshop next to the home base, or a craftable workbench like in Minecraft".

- Areas: `src/craft/build`, `src/craft/ui` (only the rule that opens crafting), `src/home/works.rs`, `src/craft/matter`.
- Crafting opens only within reach of a station: the workshop of the home base, or a workbench the player crafts and places.
- A small hand list stays available anywhere: the workbench itself and the first tools, so a player far from home is never stuck.
- The workbench is placeable and breakable, saved and synced like chests.
- Chests: breaking a chest with a tool gives the chest back as an item and spills its content, so it can be moved.
- Away from a station the craft key says why, in words.

### 8. sun: bright centre and eclipses

Owner: "the sun is black in the centre", "since planets orbit for real, solar eclipses should happen".

- Areas: `src/render/sun.rs`, `src/render/bodies*`, `src/render/sky*`, `src/render/glare.rs`, `src/render/lighting`, `src/render/exposure`.
- Find why the centre of the disc is black (overflow, a negative value after tone mapping, a mask drawn over the disc) and fix the cause.
- Eclipses from the real positions: when a moon or a planet covers the sun as seen from the camera, the disc is covered by the real body, the sunlight and skylight drop by the covered fraction, and the corona shows at totality. A moon in the shadow of its planet goes dark too.
- Tests: coverage is 0 apart, 1 when a larger disc is centred on the sun, and between for a partial overlap; light scales with it.

### 9. water: one sea at every distance

Owner: "going fast above the water it renders what is under it, sometimes no water and half-loaded chunks", "close water is darker, far water is lighter, so there is a dark circle under me", "the water suddenly becomes transparent while it lags loading what is under it". Look up good practice online.

- Areas: `src/world/sea`, `src/effects/water`, `src/render/murk`, the sea parts of `src/world/chunks`.
- Research first: ocean rendering at planet scale (projected grid, clipmaps, depth-based absorption, far-field shading). Cite every page you used, with its full URL, in the report.
- The sea surface is always there: it does not wait for the seabed chunks. Opacity comes from the water depth of the height model, not from whether the chunk under it has loaded.
- Do not load or draw seabed detail that cannot be seen from the camera height. Deep water far away needs no bed mesh at all.
- One shading model for near and far water: the same colour at the seam, with detail fading by distance. No ring under the player.
- Tests: the colour at the near and far side of the seam match within a small tolerance; water is opaque over deep sea with no bed chunk loaded.

### 10. lod: smooth planet detail

Owner: "the polygon simplification when we fly out of the planet jumps from size to size. Make it smooth and linear instead of steps, with the same optimisations".

- Areas: `src/world/globe/quadtree*`, `src/world/globe/far*`, `src/world/chunks`, `src/world/mesh`, `src/world/ground.wesl`, `src/render/ranges.rs`.
- Geomorphing: each vertex blends between its position at this level and at the parent level by distance, so a split or merge is invisible. Normals and colours blend the same way.
- Split distances follow screen-space error, continuous with height, with hysteresis so nothing flickers at a boundary.
- No extra meshes and no extra draw calls: the morph runs in the vertex shader from data already in the mesh, or one added attribute.
- Tests: the morph factor is 0 at the near edge of a level and 1 at the far edge; a vertex at factor 1 equals the parent vertex.

### 11. ci: green again (lead)

CI on `main` is red since 2026-11-20. `ship::tests::aloft::the_gear_flies_and_hands_back_to_walking_and_swimming` fails the same way every run (no ground under the strip). The voyage tests time out at 120 s waiting for the world on a loaded runner. The lead fixes these on `next-0.14`, since it needs a compiler.

## Merge order

4, 1, 3, 8, 10, 9, 2, 7, 6, 5. Small and isolated first; the three streams that share `src/craft` last, with 5 on top of 6.

## Release

Version 0.14.0. Protocol and save versions move only if streams 6 or 7 need it. Full gate, release dry run, `staging`, `main`, tag.

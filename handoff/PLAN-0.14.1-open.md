# Plan: the open items after the 0.14.0 playtest

Base: branch `fix-caves-leaves` (on top of `main` at `f0326276`). It already fixes the cave placement, the
cave walls, the entry glow, the crowns, the grass shape, the hit lean, the stomp dust, the boss leg
colliders and the stomp reach. Four items stay open. Each is one track, one agent, one worktree, one
branch. The tracks touch different areas, so they merge in any order.

Agents follow `AGENTS.md`: no `cargo build`, `check`, `clippy`, `test` or `run`. Read the code and the Bevy
0.20 sources in `~/.cargo/registry/src/*/bevy*-0.20*`, write the change and its tests as if you could not
compile, run `cargo fmt --all` and `filet check .`, commit, and report. The lead compiles, runs the tests
and merges.

## Track A: cave creatures are real animals

**Owner report.** "Creature in a cave had no name and no collisions. There were bioluminescent creatures."

**Cause.** `src/world/caves/fauna.rs` spawns `CaveCritter`, a separate, stripped-down creature: a mesh and
a wander loop. Everything that makes an animal real keys off `fauna::beast::Beast`: the name and lock-on
(`player/camera/lock.rs`), the body colliders (`fauna/bulk.rs`), fading (`fauna/fade.rs`), harm and death,
the field guide. So a cave creature has none of them.

**Goal.** A creature in a cave is a `Beast` like any other: named, solid, aimable, it can be hurt and
killed, and it shows in the field guide. It stays inside its cave: on the cave floor, under the cave roof,
inside `CaveBound`.

**Trap.** The surface animal walk places feet and bodies on the terrain height field (`fauna/sunk.rs`,
`fauna/motion`, `fauna/collide`). A cave floor lies under that surface. A naive switch puts every cave
creature on the hill above its cave. Find every place a `Beast` reads the terrain height and give a cave
beast its cave floor there instead (the plan has `chamber_floor_y`, the spine floors, `CaveBound`).

**Layering.** `world` sits under `fauna`. `world/caves/fauna.rs` importing `crate::fauna` is an upward
import that already exists. Prefer moving cave creature spawning into `fauna` (which may read
`world::caves` plans) and deleting `CaveCritter`, so there is one kind of animal.

**Done when.** Tests show: a cave beast spawns with `Beast` and `Creature`, stands on its cave floor and not
on the surface, stays inside its `CaveBound` over many steps, gets a body collider near the robot, and
despawns with its cave. `CaveCritter` and its systems are gone. Report the probe stage or seed the lead
can use to see one.

## Track B: creatures look alike

**Owner report.** "The creatures look too much the same: a circle for the body, long necks, legs attached.
It's like all variants of a weird giraffe 90% of the time. It's really boring."

**Where.** `src/life/body/` builds a body from a species (`Plan` in `src/life/kinds.rs`: Skeletal,
Amorphous, Radial, Segmented, Colonial, Crystalline; `ShapeKind` Block, Taper, Ball, Fan, Spike;
`skeletal.rs`, `trunk.rs`, `leg.rs`, `head.rs`, `make.rs`, `rules.rs`, `kit/`).

**Goal.** First measure, then widen. Write a test that draws the species of many seeds and reports the
share of each body plan, torso shape, neck length against body length, leg count and stance. Find why
the long-necked round-torso quadruped dominates (plan odds, torso shape always `Ball`, neck rules, leg
rules). Then add real variety drawn from Earth's animal body plans: long low bodies (lizard, crocodile,
weasel), compact heavy ones (rhino, boar, bear), tall-legged short-necked ones (deer, antelope), upright
bipeds (bird, raptor), six-legged and eight-legged bodies (insect, spider), shells and plates (tortoise,
armadillo), segmented crawlers, and much rarer giraffe necks. Torsos take shapes other than a ball: a long
barrel, a wedge, a tapered teardrop, a humped back.

**Keep.** Physics first: sizes follow the planet (gravity, air) as the existing rules do. Animation, gait,
attack reach (`fauna/attack/touch.rs`) and the colliders read the body, so every new shape must still
walk, strike and collide. Bosses keep being big.

**Done when.** The distribution test asserts a spread: no single silhouette class above about a third of
species, long necks a minority. The existing body, gait and attack tests still hold. Report which seeds
and probe stages (`zoo`) show the range.

## Track C: a jump or the wingsuit pushes one way

**Owner report.** "When I jump I keep some inertia, as if some speed was stored even when I started walking
again. I jump and I'm boosted in a specific direction. Same for the wingsuit."

**What the lead ruled out by reading.** Air control is ordinary (`player/walk.rs`, `AIR_ACCEL` 3.5 toward
the wish). The gear copies the walking velocity every step while off (`gear/mod.rs` `drive`). The hull
shed clears after one step (`player/ride/mod.rs`). Slide and roll decay (`gear/modes.rs`). Wind acts only
on hull riders on foot, and on the wingsuit through the air, as physics says.

**Leads not yet checked.** `player/controller.rs` `kept`: on the ground it keeps the full length of the
move laid flat, so a step that also moved up or down (a slope, a snap, a step climb, `placed` with its
`jump` term, `motion.lag`) turns that vertical speed into horizontal speed. `finish.rs` `placed` and the
step climb (`stepped` makes the velocity `wanted`). The landing hand-over from gear to walk after a glide
(`touchdown`, `aground`, `Mode::Slide` keeping its own velocity while the player thinks they walk). The
shove from a blow (`avatar/hurt/shove.rs` adds up to 8 m/s to `motion.velocity`).

**Goal.** Find the stored speed with tests that drive the controller headlessly (see the existing player
tests and `src/avatar/tests/life.rs`): walk on a slope then jump, walk over steps then jump, land a glide
then walk then jump, take a shove then walk then jump, leave the ship then jump. Assert that a jump takes
off with the walking velocity of that moment and nothing else, and that a wingsuit opened from a jump
starts from the jump. Fix the cause, not the symptom.

**Done when.** A test fails on the current code for the cause found and passes after the fix. If no cause
reproduces, report exactly which scenarios were tested and what they showed.

## Track D: grass vanishes from afar

**Owner report.** "Sometimes from far away the grass is not shown."

**Where.** `src/world/blades/`: bands of blades per 8 m tile, built off-thread (`flight.rs`: `FLIGHTS` 8,
`LANDS` 3 a frame, `WORKERS` 1), dropped past their reach (`fade.rs`, `tiles.rs`, `LINGER`), drawn to
`END` 50 m where they shrink into the ground colour, with `RELIEF` for a camera above a slope. The cost is
capped by `tests_cost.rs`.

**Goal.** Find when grass is missing where it should stand: a camera that moves fast or teleports (a
respawn, a landing from the ship), a camera high on a slope or looking down a hillside, the queue of
bands starved by `LANDS` and `WORKERS`, tiles dropped and not rebuilt, a band whose culling box (`RISE`,
`SLACK`) is wrong at a distance so the frustum culls it, or the far ground colour not matching the
blades so the grass looks gone. Fix the cause. If it is only the 50 m end, propose a cheaper far layer
inside the cost budget instead of raising `END`.

**Done when.** A test reproduces the missing grass on the current code and passes after the fix, the cost
test still holds, and the report names the probe stage that shows it (`grass-far`, `grass-up`).

## Lead

1. Spawn the four agents in parallel, each in its own worktree from `fix-caves-leaves`.
2. Per finished track: compile, run that area's tests, then the probe stage it names, read the screenshots.
3. Merge into `fix-caves-leaves` one at a time, rerun the touched tests, build a dev binary for the owner.

## Track E: creatures die like toppled statues

**Owner report.** "A creature died and its body just tilted sideways in the most unrealistic way."

**Cause.** `src/fauna/attack/slay.rs` `fall` builds a `Slump` (`attack/slump.rs`) that turns the whole
standing pose rigidly by up to a quarter turn about a pivot at the feet: legs stay straight, the neck stays
up.

**Goal.** Over about a second the legs buckle, the body drops and settles on its side or belly, the neck
and head sag to the ground, the tail drops, the limbs go limp, and every part ends on the ground, never
under it and never floating. Deterministic from the carcass key, so every player sees the same body.
Carving and carcass sync keep working.

**Done when.** Tests show every part of several body kinds ends within a few centimetres above the ground,
the head lower than the torso, the leg joints bent, and the same key gives the same pose.

## Track F: the workshop screen scrolls as one page

**Owner report.** "Only the left list should be scrollable, within a proper container so the texts don't
overlap, and we should always see the recipe at the right without scrolling up to craft."

**Goal.** A fixed two-column layout. Left: the category pills over a recipe list that alone scrolls,
clipped to its glass container, its lines kept inside the column. Right: a fixed glass panel always in
view with the recipe, its requirements and the craft action and key pinned at its bottom; only a long
list of requirements scrolls inside it. Keyboard selection stays in view.

## Track G: weapon attacks are slow

**Owner report.** "Attacks with the weapons are way too slow: the swings and the cooldown between hits.
Attacking feels slow and looks slow."

**Goal.** Research melee timing practice (anticipation, active and recovery phases, cancelling, input
buffer, hit-stop) with cited sources, measure the swing and recovery of each weapon tier in
`src/avatar/strike/`, and bring them to snappy targets: a light swing that reads fast, heavies slower but
crisp, recovery cancelable into the next attack with a buffered click, a short hit-stop on contact. The
trail and body twist follow the faster timing.

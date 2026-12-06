# Collisions: every pair of solid things

This file lists every pair of things in the game that can meet, what should happen when they do, what happens today, which code handles it, and which test checks it. It is the work list of workstream W7 for 0.18.2. It is updated as fixes land.

Read on branch `collide-audit`, from `lead-0.18.1` (d4c6ac1b), on 2026-12-05, and updated as fixes landed the same day. Creature rows are read from `lead-0.18.1`; the creature solver of branch `creature-anatomy` (tail capsules, three passes) replaces part of it and is checked again once pushed. A row marked FIXED names the test that holds it.

## How collisions work today

Physics is avian3d 0.8. Almost nothing is simulated by the solver: the robot, the ship, the animals and the remote ships are kinematic bodies, and each one moves by its own code that asks avian where the solids are.

| Mover | How it meets solids | Code |
| --- | --- | --- |
| Robot (local) | Kinematic capsule. avian `move_and_slide` with a filter that leaves out only itself, so it meets every collider on every layer. | `src/player/controller.rs:134`, `src/player/env.rs:169` |
| Ship (local) | Kinematic compound of convex hulls. A hull shape cast that keeps only static colliders that are not triangle meshes, plus remote hulls. The terrain is a height ray. | `src/ship/hull_cast.rs:91-97` |
| Creatures | Kinematic capsule on layer `ANIMALS`, only within 30 m of the robot, so the robot meets them. The animal itself moves by custom code: one sphere swept at the root, then pushed out, against every collider that is not `ANIMALS` and not ground. | `src/fauna/bulk.rs`, `src/fauna/collide/solid.rs` |
| Flying creatures | A ray along the step, against `NOT_ANIMALS`; no push-out. | `src/fauna/collide/wing.rs` |
| Companion | No body. Its own `move_and_slide` with a sphere, leaving out every player. | `src/companion/solid.rs:40-96` |
| Mining debris | The only dynamic bodies: convex hulls the avian solver moves. | `src/craft/pack/pick/debris/throw.rs:101` |
| Javelin, bullets, arrows | No body. One ray a step against `NOT_ANIMALS`; animals by custom tests on their parts; remote robots by a distance check. | `src/avatar/strike/throw.rs`, `src/craft/gun/ballistics.rs`, `src/craft/gun/robots.rs` |
| Remote robots | No body and no collider: a drawn model only. A patch gives each one `player::puppet_body`, a kinematic capsule on `ANIMALS`, for fangafunk-38 to apply. | `src/net/state/draw/robot.rs:44-53` |

Static solids, all in avian:

| Solid | Collider | Layer | Range |
| --- | --- | --- | --- |
| Terrain | Triangle mesh per chunk | `GROUND` | The 3 by 3 chunks (64 m) around the player |
| Dug voxels | Triangle mesh per brick | `GROUND` | Kept while the brick exists |
| Cave shell: walls, floor, ramp, columns, stalactites, stalagmites, entrance stones | One triangle mesh | `NOT_ANIMALS` (which holds the `GROUND` bit, so creatures treat it as ground) | Within 160 m of the cave |
| Trees and cacti | One upright cylinder each, in a compound per chunk | default | 3 by 3 chunks |
| Rocks, boulders, surface minerals (12 kinds), SmoothRock, Log, Driftwood | The exact mesh, merged per chunk | default | 3 by 3 chunks |
| Grown stalk-and-cap shrooms and crystal lattices | An upright cylinder that holds every part under 70 % of their height, measured from their mesh | default | 3 by 3 chunks |
| Cave crystal spires and giant fungi | One convex hull per spire, stem and cap, under the cave root | `NOT_ANIMALS` | With the cave |
| Cave mineral nodes, voxel crystals | Sphere 0.55 m | `NOT_ANIMALS` | With the cave |
| Base and its door | Compound of boxes; the door a box switched off while open | default | Always |
| Chests and placeables | Box | default | Always |
| Dropped items | Box of the item size | default | Always |
| Ship, remote ships | Compound of convex hulls | default | Remote ones off while hidden |

Solids with no collider at all:

| Thing | Size | Should be |
| --- | --- | --- |
| Grown rosettes (carrier `Bush`), mats, vines and bulbs (carrier `MushroomRing`), kelp (carrier `Sponge`) | 0.06 to 2.2 m, kelp 5 m | Soft on purpose: leaves and blades bend aside |
| Bushes, reef life (corals, anemones, sponges, clams), small mushrooms, grass, flowers, ferns, reeds, leaves | Small, or under water | Soft on purpose; the reasons are listed in `src/world/propmesh/tests_catalogue.rs` |
| Companion | Small drone | Soft to the robot on purpose: it floats beside the player and steers clear (`src/companion/solid.rs`). Creatures still pass through it. |
| Remote robots | Robot size | Solid once the patch for fangafunk-38 lands |

Fixed on 2026-12-05: cave crystal spires and giant fungi (`src/world/caves/flora/solid.rs`), SmoothRock, Log and Driftwood (`src/world/propmesh/collider.rs`), grown stalk-and-cap shrooms and crystal lattices (`src/world/propmesh/grown/bulk.rs`). The catalogue test `world::propmesh::tests_catalogue::every_prop_in_the_way_is_solid` fails when a kind at least 0.45 m high and 0.3 m wide has no collider and no stated reason to be soft.

## What "cleanly" means

Each pair is checked four ways in its test:

1. No overlap: at rest, the two bodies are not inside each other by more than 2 cm.
2. No jitter: a body resting against another moves less than 1 mm a frame.
3. No pop: a push-out never moves a body more than 0.5 m in a frame. A body found inside another is pushed out over a few frames.
4. No stuck: a body driven away from the contact leaves it.

## The matrix

Columns: what should happen, what happens today, the code that handles it, and the test. "avian" means the mover asks avian; "custom" means our own code. Status: OK, GAP (not handled), PART (handled with a known hole), CHECK (not yet confirmed by reading or a test).

### Robot (local) against

| Other | Should | Today | Code | Status | Test |
| --- | --- | --- | --- | --- | --- |
| Terrain | Stand, slide on steep faces | avian on the chunk mesh, bare-ground fallback past it | `player/env.rs`, `player/ground.rs` | OK | player tests |
| Dug voxels | Stand, fall into holes | avian | `world/vox/collide.rs` | OK | none |
| Cave shell and columns | Block, stand | avian | `world/caves/stream.rs` | OK | none |
| Trees, cacti | Block at the trunk, canopy passes | avian cylinder | `world/props.rs:145` | OK | `world::props::tests` |
| Rocks, boulders, surface minerals | Block, climb low ones | avian exact mesh | `world/propmesh/collider.rs` | OK | `world::props::tests` |
| SmoothRock, Log, Driftwood | Block, climb low ones | avian exact mesh | `world/propmesh/collider.rs` | FIXED | `world::propmesh::tests_catalogue` |
| Grown stalk-and-cap shrooms, crystal lattices | Block | avian cylinder sized from the mesh | `world/propmesh/grown/bulk.rs` | FIXED | `world::propmesh::grown::tests_bulk` |
| Grown rosettes, mats, vines, bulbs, kelp | Pass | Pass | none | OK on purpose | none |
| Cave crystal spires, giant fungi | Block | avian convex hulls | `world/caves/flora/solid.rs` | FIXED | `world::caves::flora::tests` |
| Cave mineral nodes, voxel crystals | Block, stay hit by the mining ray | FIXED for cave nodes: the convex hull of the node's own spires, on the node entity, replaces a 0.55 m ball that the spires of an ore lump reached past | `world/caves/node.rs` `node_hull`, `minerals.rs` | `world::caves::node::tests_hull` (2, one the mining ray) |
| Grass, flowers, small plants | Pass | Pass | none | OK on purpose | none |
| Base and door | Block; door passes while open | avian | `home/spawn.rs`, `home/door.rs` | OK | home tests |
| Chests, placeables | Block | avian box | `craft/chest/show.rs:122` | OK | none |
| Dropped items | Step over small, block large | avian box | `craft/ground/show.rs:111` | CHECK | none |
| Mining debris | Push it | avian solver pushes the dynamic chunk; the sweep stops on it | `debris/throw.rs` | CHECK jitter | none |
| Ship, landed | Block, stand, ride | avian, plus `Deck` | `ship/spawn.rs`, `player/ride` | OK | ride tests |
| Remote ship | Block, stand, ride | avian, plus `Deck` | `net/state/draw/ship.rs` | OK | ride tests |
| Remote robot | Block, both ways, never pushed into terrain | Nothing today; with the patch, the robot slides along a kinematic capsule and is never pushed | `player/puppet.rs`, patch for `net/state/draw/robot.rs` | PATCH | `player::tests::robots` (overlap, jitter, pop, stuck) |
| Companion | Pass: it floats beside the player | Passes, by its filter | `companion/solid.rs` | OK on purpose | none |
| Walking creature | Block the robot; push the creature out | avian blocks the robot within 30 m; custom pushes the creature while the robot is on foot | `fauna/bulk.rs`, `fauna/collide/math.rs:203` | PART: the creature is not pushed while the robot is not on foot | `fauna::tests_collide` |
| Flying creature | Same | Same passes | same | PART | none |
| Its own javelin, bullets | Pass | Thrower left out of the ray | `avatar/strike/solid.rs` | OK | none |

### Remote robot against

A remote robot is moved by its own client, which runs the rows above. On this client it is only drawn.

| Other | Should | Today | Code | Status |
| --- | --- | --- | --- | --- |
| Local robot | Block | Nothing; solid with the patch | `player/puppet.rs` | PATCH |
| Remote robot | Each client blocks its own | Nothing; solid on both sides with the patch | `player/puppet.rs` | PATCH |
| Local ship, landed | Stand on it as drawn | Its own client has our ship as a remote hull with a collider, so it stands | `net/state/draw/ship.rs` | OK |
| Local ship, flying | Ship stops or lands on top | With the patch, the hull cast meets its capsule on `ANIMALS` | `ship/hull_cast.rs` | PATCH |
| Creatures | Push the creature; creature blocks | Custom push of the creature; nothing blocks the remote robot here | `fauna/collide/mod.rs:102` | PART |
| Bullets | Hit | Distance check against `PUPPET_RADIUS` | `craft/gun/robots.rs:25` | OK |
| One ship seat | Never two robots in one seat | Seat claims through the server | `net/state/seats.rs` | CHECK |

### Ship (local, flying and landing) against

| Other | Should | Today | Code | Status |
| --- | --- | --- | --- | --- |
| Terrain | Land, never sink | Height ray | `ship/hull_cast.rs:117` | OK |
| Dug voxels | Land on the hole as dug | Triangle meshes are skipped; the height ray reads the analytic terrain | `ship/hull_cast.rs:95` | CHECK |
| Cave shell | Block | Left out as ground (its layer holds the ground bit) | `ship/hull_cast.rs` | GAP, low: the ship rarely enters a cave |
| Trees, cacti, shrooms, lattices | Block | Hull cast meets the cylinders | `ship/hull_cast.rs` | OK |
| Rocks, boulders, surface minerals, SmoothRock, logs | Block, land on top | The hull cast now meets every mesh not on the ground layer | `ship/hull_cast.rs` | FIXED | `ship::tests::meets::the_hull_meets_a_boulder_mesh` |
| Cave nodes, base, chests, items | Block | Static boxes and spheres are met | `ship/hull_cast.rs` | OK |
| Debris | Push it | The avian solver pushes the dynamic chunks | avian | CHECK |
| Local robot | The robot is pushed aside, never left inside | The cast leaves the robot out; the robot's own move and slide pushes it out of the hull | `player/env.rs` | CHECK |
| Remote robot | Same | Met with the patch | `ship/hull_cast.rs` | PATCH |
| Creatures (landing on one) | The ship stops on it, never sinks into it | The hull cast now meets every body on `ANIMALS` | `ship/hull_cast.rs` | FIXED | `ship::tests::meets::the_hull_meets_an_animal` |
| Companion | Pushed aside | No collider | none | GAP |
| Remote ship | Block | Met through `OtherHull` | `ship/hull_cast.rs:96` | OK |

### Creatures against

| Other | Should | Today | Code | Status |
| --- | --- | --- | --- | --- |
| Terrain, dug voxels | Walk on | Skipped as ground; set back on the ground after a push | `fauna/collide/shift.rs:47` | OK |
| Cave shell floor | Walk on | Skipped as ground | `world/layers.rs:20` | OK |
| Cave walls and ceiling | Block; never pushed into the ceiling | Skipped as ground; cave animals clamped by `hold` | `fauna/collide/shift.rs:25` | CHECK |
| Trees, rocks, base, chests, items, ships, nodes | Block | One sphere at the root, swept then pushed out, within 96 m | `fauna/collide/solid.rs` | PART: the nose and tail of a long body go into solids; obstacles lower than the sphere bottom are missed |
| Props that had no collider | Block | Met by the sweep now that they have colliders | `fauna/collide/solid.rs` | FIXED by the colliders |
| Creature of any size | Push apart by mass | Custom capsule against capsule, all pairs, split by inverse mass | `fauna/collide/mod.rs:123` | OK, O(n²) |
| Flyer against walker | Pass over when apart in height | Height bands | `fauna/collide/math.rs:82` | OK |
| Flyer against solids | Block | A ray on the centre line; no push-out once inside | `fauna/collide/wing.rs` | PART |
| Swimmer against solids | Block | Swept like a walker; no height check after a push | `fauna/collide/shift.rs:48` | PART |
| Companion | Block | Creatures pass through it; it stops on them | `companion/solid.rs` | GAP |
| Beyond 96 m or where chunks have no colliders | Stay out of solids | Pushes between creatures apply unswept | `fauna/collide/mod.rs:186` | PART |
| Spawning inside a prop | Pushed out on the first frames | `unstick`, two passes, then a fixed 0.5 m push | `fauna/collide/solid.rs:87` | CHECK |

Creature solver changes belong to fangafunk-58 and go there as exact changes.

### Companion against

| Other | Should | Today | Status |
| --- | --- | --- | --- |
| Terrain, caves, props, base, ships, chests, creatures | Block | Its own `move_and_slide`, which meets them | OK |
| Local robot | Block both ways | Passes through, by its filter | GAP |
| Remote robot | Block | No collider | GAP |

### Items, debris and projectiles

| Pair | Should | Today | Code | Status |
| --- | --- | --- | --- | --- |
| Dropped item against terrain | Rest on the ground | Placed static | `craft/ground` | CHECK |
| Item dropped inside a wall | Laid outside the wall | FIXED: a ray from the robot's head along the drop finds the first solid, and the item stops half its width short of it, at the feet at the closest. The ray starts at head height so a walkable slope rising ahead is no wall | `craft/ground/wall.rs`, `lay.rs` | `craft::ground::tests_wall` (3) |
| Debris against terrain, debris, props | Bounce and rest | avian solver | `debris/throw.rs` | OK |
| Javelin, bullets, arrows against solids | Stop and stick or spark | Ray each step against `NOT_ANIMALS` | `avatar/strike/solid.rs`, `craft/gun/ballistics.rs` | OK, and now stopped by the new prop colliders. Logs throw sparks, as stones do |
| Projectiles against creatures | Hit the parts | Custom part tests | W1, W2 | out of W7 |
| Camera against solids | Stop before them | Cast on `NOT_ANIMALS`, leaving out player, ship and debris | `view/system.rs` | OK |

### Edge cases asked for

| Case | Today | Status |
| --- | --- | --- |
| A creature spawning inside a prop | Pushed out by `unstick` (two passes, then a fixed push) | CHECK |
| The robot landing the ship on a creature | FIXED: the hull meets animal bodies and stops against them, but never takes an animal's back as the floor to settle on (`ship/hull_cast.rs` `top`), tests `ship::tests::meets::the_hull_meets_an_animal`, `an_animal_is_no_floor` |
| A dug voxel hole under a prop | GAP: a crater replants the props over the dug ground, a tunnel or block cut leaves them hanging (see Resting) |
| A remote player standing on the local ship | Works on their client through the remote hull | OK |
| Two robots in one ship seat | Seat claims through the server | CHECK |
| Items dropped inside a wall | FIXED: the item stops half its width short of the wall (`craft/ground/wall.rs`), test `craft::ground::tests_wall` |
| A creature pushed into the cave ceiling | Clamped by `hold` | CHECK |

### Robot against static solids, the four checks

`player::tests::solids` walks the robot for 3 s into a stone mesh, a cave mineral node and a workbench box, and checks no overlap over 2 cm, no move over 0.5 m in a frame, rest within 1 mm a frame (or sliding on past a pointed node), and walking away. It found one bug, FIXED: walking down the far side of a pointed solid, the ground snap pulled the robot 0.4 m down through the solid, 7.9 cm into it, because the snap used the depth a ray from the body's middle found, past the solid's edge (`player/ground.rs` `snap`). The snap now goes only as far as the body's own shape is free, and not at all when the shape has no room under it.

## Resting: every prop sits on what holds it

The owner saw crystals floating in caves. Three causes, all fixed on 2026-12-05:

| Prop | Cause | Fix | Test |
| --- | --- | --- | --- |
| Cave crystal spires, giant fungi, vines | Placed at fixed fractions of the node size, crystals offset along world X instead of across the tube, never reading the rock | Placed across the tube and seated on the faces of the built tubes; a growth whose foot finds no rock within 1.5 m does not grow | `world::caves::flora::tests::the_flora_of_a_cave_rests_on_its_rock` |
| Cave mineral nodes | A node could grow at a ring vertex inside or on the edge of an alcove window, where the main tube has no rock; elsewhere it only sank 12 cm at one vertex while its spire feet reach up to 1.26 m | Window vertices are skipped; each node is seated along its own up so every corner of its feet lies in the shell, and a site where it does not fit within 0.5 m is passed over | `world::caves::minerals::tests_rest::mineral_nodes_rest_on_the_rock` |
| Stalactites, stalagmites, columns | Same fixed fractions as the flora, while the rock noise pushes the vault up to 12.5 % out | Seated on the tube faces the same way | none of their own: they are part of the shell |
| Surface bushes, berry bushes, dead bushes, cacti, logs | Stood on the ground at their middle only, so on a slope the downhill edge of a wide foot hung, up to 38 cm for a bush | A standing prop also sinks to the lowest ground under its feet, read on 16 points of the rim its own mesh gives, grown looks included (`propmesh::foot`, `Relief::under`). It sinks 0.8 m times its scale at most, as before: only at the brink of a steeper drop may an edge still hang | `world::scatter::tests_rest::props_rest_on_the_ground` |

Cave props are measured along each prop's own up, on floors, walls and roofs, for the first caves of three worlds. Surface props are measured at every foot point of their mesh, turned and scaled as drawn, on a 3,000 m and a 40,000 m globe.

Trees, stones and rocks already rested: trees sink under the coarser meshes, stones tilt to the slope and sink by it.

Dug ground:

- A crater dig replants the chunk over the dug heights, so props follow a crater.
- A voxel crystal grows on the dug triangle itself, "a little inside the wall", and goes with the wall at the next mesh (`world/vox/crystal.rs`).
- GAP: a tunnel, shaft or block cut (voxel region) leaves the props of the chunk where they were: a tree or a bush over a carved hole hangs there. The fix lies in `src/world/chunks`, outside W7; it is asked of the supervisor in STATUS.

## Work order

1. Prop catalogue test, and colliders for the props that lack them: cave crystal spires and giant fungi, SmoothRock, the grown carriers above the size threshold.
2. Pair tests and fixes in the W7 paths: companion body, ship cast against triangle meshes and kinematic bodies.
3. Exact changes sent to their holders: remote robot body (`src/net/state/draw`, fangafunk-38); creature solver gaps (`src/fauna/collide`, fangafunk-58).
4. Cost: colliders only within physics range, counted by the debug counters.

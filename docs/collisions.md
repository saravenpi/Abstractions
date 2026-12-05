# Collisions: every pair of solid things

This file lists every pair of things in the game that can meet, what should happen when they do, what happens today, which code handles it, and which test checks it. It is the work list of workstream W7 for 0.18.2. It is updated as fixes land.

Read on branch `collide-audit`, from `lead-0.18.1` (d4c6ac1b), on 2026-12-05. Creature rows are read from `lead-0.18.1`; the creature solver of branch `creature-anatomy` (tail capsules, three passes) replaces part of it and is checked again once pushed.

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
| Remote robots | No body and no collider: a drawn model only. | `src/net/state/draw/robot.rs:44-53` |

Static solids, all in avian:

| Solid | Collider | Layer | Range |
| --- | --- | --- | --- |
| Terrain | Triangle mesh per chunk | `GROUND` | The 3 by 3 chunks (64 m) around the player |
| Dug voxels | Triangle mesh per brick | `GROUND` | Kept while the brick exists |
| Cave shell: walls, floor, ramp, columns, stalactites, stalagmites, entrance stones | One triangle mesh | `NOT_ANIMALS` (which holds the `GROUND` bit, so creatures treat it as ground) | Within 160 m of the cave |
| Trees and cacti | One upright cylinder each, in a compound per chunk | default | 3 by 3 chunks |
| Rocks, boulders, surface minerals (12 kinds) | The exact mesh, merged per chunk | default | 3 by 3 chunks |
| Cave mineral nodes, voxel crystals | Sphere 0.55 m | `NOT_ANIMALS` | With the cave |
| Base and its door | Compound of boxes; the door a box switched off while open | default | Always |
| Chests and placeables | Box | default | Always |
| Dropped items | Box of the item size | default | Always |
| Ship, remote ships | Compound of convex hulls | default | Remote ones off while hidden |

Solids with no collider at all:

| Thing | Size | Should be |
| --- | --- | --- |
| Cave crystal spires (`src/world/caves/flora.rs:137-153`) | 0.28 to 0.52 m wide, 1.5 to 3.6 m long | Solid |
| Giant cave fungi (`src/world/caves/flora.rs:155-170`) | Stem 0.9 to 2.2 m, cap 0.55 to 1.3 m | Solid |
| SmoothRock, the stones of the shallows (`src/world/props.rs:52`) | About 0.9 m a unit of scale | Solid |
| Grown rosettes (carrier `Bush`), vines and bulbs (carrier `MushroomRing`), kelp (carrier `Sponge`) (`src/world/propmesh/grown.rs:59`) | 0.6 to 1.5 m, kelp 4 m | Solid above a size threshold, soft below |
| Log, Driftwood | Lying trunks | Solid, if anything places them |
| Corals, clams, sponges, small mushrooms, grass, flowers, ferns, reeds, leaves | Small | Soft, on purpose |
| Companion | Small drone | Solid to the robot and to creatures |
| Remote robots | Robot size | Solid to the local robot, the ship and creatures |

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
| SmoothRock, grown rosettes, vines, bulbs, kelp | Block above the size threshold | Nothing: walks through | none | GAP | none |
| Cave crystal spires | Block | Nothing: walks through | none | GAP | none |
| Giant cave fungi | Block | Nothing: walks through | none | GAP | none |
| Cave mineral nodes, voxel crystals | Block, stay hit by the mining ray | avian sphere 0.55 m | `world/caves/minerals.rs:128` | CHECK sphere against the mesh | none |
| Grass, flowers, small plants | Pass | Pass | none | OK on purpose | none |
| Base and door | Block; door passes while open | avian | `home/spawn.rs`, `home/door.rs` | OK | home tests |
| Chests, placeables | Block | avian box | `craft/chest/show.rs:122` | OK | none |
| Dropped items | Step over small, block large | avian box | `craft/ground/show.rs:111` | CHECK | none |
| Mining debris | Push it | avian solver pushes the dynamic chunk; the sweep stops on it | `debris/throw.rs` | CHECK jitter | none |
| Ship, landed | Block, stand, ride | avian, plus `Deck` | `ship/spawn.rs`, `player/ride` | OK | ride tests |
| Remote ship | Block, stand, ride | avian, plus `Deck` | `net/state/draw/ship.rs` | OK | ride tests |
| Remote robot | Block, both ways, never pushed into terrain | Nothing: walks through | none | GAP | none |
| Companion | Block | Nothing: walks through | none | GAP | none |
| Walking creature | Block the robot; push the creature out | avian blocks the robot within 30 m; custom pushes the creature while the robot is on foot | `fauna/bulk.rs`, `fauna/collide/math.rs:203` | PART: the creature is not pushed while the robot is not on foot | `fauna::tests_collide` |
| Flying creature | Same | Same passes | same | PART | none |
| Its own javelin, bullets | Pass | Thrower left out of the ray | `avatar/strike/solid.rs` | OK | none |

### Remote robot against

A remote robot is moved by its own client, which runs the rows above. On this client it is only drawn.

| Other | Should | Today | Code | Status |
| --- | --- | --- | --- | --- |
| Local robot | Block | Nothing | none | GAP |
| Remote robot | Each client blocks its own | Nothing on either side | none | GAP |
| Local ship, landed | Stand on it as drawn | Its own client has our ship as a remote hull with a collider, so it stands | `net/state/draw/ship.rs` | OK |
| Local ship, flying | Ship stops or lands on top | The hull cast ignores it | `ship/hull_cast.rs:91` | GAP |
| Creatures | Push the creature; creature blocks | Custom push of the creature; nothing blocks the remote robot here | `fauna/collide/mod.rs:102` | PART |
| Bullets | Hit | Distance check against `PUPPET_RADIUS` | `craft/gun/robots.rs:25` | OK |
| One ship seat | Never two robots in one seat | Seat claims through the server | `net/state/seats.rs` | CHECK |

### Ship (local, flying and landing) against

| Other | Should | Today | Code | Status |
| --- | --- | --- | --- | --- |
| Terrain | Land, never sink | Height ray | `ship/hull_cast.rs:117` | OK |
| Dug voxels | Land on the hole as dug | Triangle meshes are skipped; the height ray reads the analytic terrain | `ship/hull_cast.rs:95` | CHECK |
| Cave shell | Block | Triangle meshes are skipped | `ship/hull_cast.rs:95` | GAP |
| Trees, cacti | Block | Hull cast meets the cylinders | `ship/hull_cast.rs` | OK |
| Rocks, boulders, surface minerals | Block, land on top | Triangle meshes are skipped: the ship sinks into boulders | `ship/hull_cast.rs:95` | GAP |
| Props with no collider | Block above the threshold | Nothing | none | GAP |
| Cave nodes, base, chests, items | Block | Static boxes and spheres are met | `ship/hull_cast.rs` | OK |
| Debris | Push it | The avian solver pushes the dynamic chunks | avian | CHECK |
| Local robot | The robot is pushed aside or the ship lands on top, never inside | The cast ignores kinematic bodies | `ship/hull_cast.rs:95` | GAP |
| Remote robot | Same | No collider | none | GAP |
| Creatures (landing on one) | The creature is pushed out, the ship never sinks into it | The cast ignores kinematic bodies; the creature sweep sees the ship and pushes itself out | `fauna/collide/solid.rs` | PART |
| Companion | Pushed aside | No collider | none | GAP |
| Remote ship | Block | Met through `OtherHull` | `ship/hull_cast.rs:96` | OK |

### Creatures against

| Other | Should | Today | Code | Status |
| --- | --- | --- | --- | --- |
| Terrain, dug voxels | Walk on | Skipped as ground; set back on the ground after a push | `fauna/collide/shift.rs:47` | OK |
| Cave shell floor | Walk on | Skipped as ground | `world/layers.rs:20` | OK |
| Cave walls and ceiling | Block; never pushed into the ceiling | Skipped as ground; cave animals clamped by `hold` | `fauna/collide/shift.rs:25` | CHECK |
| Trees, rocks, base, chests, items, ships, nodes | Block | One sphere at the root, swept then pushed out, within 96 m | `fauna/collide/solid.rs` | PART: the nose and tail of a long body go into solids; obstacles lower than the sphere bottom are missed |
| Props with no collider | Block | Nothing | none | GAP |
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
| Item dropped inside a wall | Laid outside the wall | Not checked | `craft/ground/toss.rs` | CHECK |
| Debris against terrain, debris, props | Bounce and rest | avian solver | `debris/throw.rs` | OK |
| Javelin, bullets, arrows against solids | Stop and stick or spark | Ray each step against `NOT_ANIMALS` | `avatar/strike/solid.rs`, `craft/gun/ballistics.rs` | OK, but they fly through every prop with no collider |
| Projectiles against creatures | Hit the parts | Custom part tests | W1, W2 | out of W7 |
| Camera against solids | Stop before them | Cast on `NOT_ANIMALS`, leaving out player, ship and debris | `view/system.rs` | OK |

### Edge cases asked for

| Case | Today | Status |
| --- | --- | --- |
| A creature spawning inside a prop | Pushed out by `unstick` (two passes, then a fixed push) | CHECK |
| The robot landing the ship on a creature | The ship ignores the creature; the creature pushes itself out | PART |
| A dug voxel hole under a prop | Not read yet | CHECK |
| A remote player standing on the local ship | Works on their client through the remote hull | OK |
| Two robots in one ship seat | Seat claims through the server | CHECK |
| Items dropped inside a wall | Not read yet | CHECK |
| A creature pushed into the cave ceiling | Clamped by `hold` | CHECK |

## Work order

1. Prop catalogue test, and colliders for the props that lack them: cave crystal spires and giant fungi, SmoothRock, the grown carriers above the size threshold.
2. Pair tests and fixes in the W7 paths: companion body, ship cast against triangle meshes and kinematic bodies.
3. Exact changes sent to their holders: remote robot body (`src/net/state/draw`, fangafunk-38); creature solver gaps (`src/fauna/collide`, fangafunk-58).
4. Cost: colliders only within physics range, counted by the debug counters.

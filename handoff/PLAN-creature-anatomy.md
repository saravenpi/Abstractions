# Plan: creature anatomy

Written 2026-12-04 from commit `cf6df1a2` (release 0.17.0), branch `creature-anatomy`. It follows `handoff/PLAN-creature-realism.md`, whose tracks R1 (one skinned hide), R2 (muscle masses) and R3 (region coat) are merged.

## The answer

The hide is continuous, but the skeleton under it is a child's drawing of an animal. A quadruped is one ellipsoid as wide as it is deep, on two-bone legs with no foot, hung under the belly, and every animal stands with the same leg bend. This plan gives the generator the proportions of real animals: a deep chest, three-bone legs in a zigzag, a trunk drawn as a loft, measurement sets taken from real species, feet, landmarks, coat rules and body motion.

The owner decided on 2026-12-04: go for the full real-animal pipeline, and raise `MAX_PARTS`.

## What the evidence is, and one correction

- The code reading of 2026-12-04 stands: see "What exists" below.
- The zoo shots of 2026-12-04 do not show the game's creatures. `examples/probe/zoo/build.rs` draws each part with `fauna::mesh::fine_mesh`, the per-part meshes from before R1. The game draws the hide (`src/fauna/skin`). The eggs, ring seams and gloss in those shots belong to the old part meshes. Track A fixes the zoo first, so that every later track is judged on what the player sees.

## What exists

| Fact | Where |
| --- | --- |
| Quadruped torso: one `Ball` of extent 0.36 wide, 0.34 tall, 0.7 long, times size | `src/life/body/skeletal.rs` `stand` |
| Legs: `bones: [0.48, 0.52, 0.0]`, two bones, no foot; front knee forward, hind knee back | same |
| Hip sockets at 0.3 of the width, 0.3 under the middle | same |
| Rest foot at 0.8 of the leg length under the hip, for every mass | `src/life/body/leg.rs` `REACH` |
| Three-bone legs exist for the two-legged runner and are posed by `ik::three_bone` | `src/life/body/skeletal.rs` `runner`, `src/fauna/motion/pose.rs` |
| Masses are ellipsoids clamped to 15 percent past their part | `src/life/body/feature/masses.rs`, `tune.rs` `BULGE` |
| The hide is a smooth-minimum field of solids (`Ball`, `Block`, `Cone`) meshed by surface nets | `src/life/body/hide/` |
| Parts in a hide are one bit each of a `u64`; Bevy 0.20.1 allows 256 joints | `hide/field.rs`, `bevy_pbr` `MAX_JOINTS` |
| Donors give five shares per archetype | `src/life/body/feature/donor.rs` |

## Rules for every track

- Proportions come from real animals. Each number names its animal or its source in a doc comment.
- A change to what is drawn keeps `fauna::attack::Drawn` and `avatar::strike::touch::rod` in step: both read the plain parts.
- Species are seeded. A change to the builders changes every existing animal. That is accepted (the game is not at 1.0); the changelog says so.
- Every track ends with zoo portraits of seeds 1, 2 and 5 next to the portraits before it.

## Tracks

### A. A zoo that tells the truth

1. `fauna::mesh` gains `hide_meshes(species)` and `hide_binds(species)`, thin public wrappers over `skin::mesh` and `body::hide::grow`.
2. The zoo draws the near hide as a `SkinnedMesh` on its part entities, and the rigid pieces as before.
3. Shots mode adds one side portrait per animal (`portrait-NN.png`): camera level with the body, square to its heading.
4. `ZOO_CLAY=1` draws every animal in one matt grey, to judge form without coat.

Check: `PROBE_STAGES=zoo SMOKE_SEED=1 SMOKE_DIR=<dir> cargo run --features dev --example probe`. The portraits show one skin with no seams at the joints.

### B. Proportions of the skeleton

1. `MAX_PARTS` 24 to 32 (`src/life/body/kit.rs`).
2. Deep chest: the torso of the four-legged archetypes is deeper than wide. Cuyer: the thorax of a quadruped is "flattened laterally" (https://www.gutenberg.org/files/38315/38315-h/38315-h.htm).
3. Three-bone legs for the four-legged archetypes. Hind leg: thigh forward and down, shin back and down, cannon bone down: knee forward, hock back. Front leg: upper arm back and down, forearm down, cannon down: elbow back.
4. Front sockets move to the side of the chest, hind sockets to the pelvis, both higher than today.
5. Posture by mass: `REACH` becomes a function of mass, crouched when small and straight when large, inside the 0.6 to 0.95 the motion model reaches. Biewener: effective mechanical advantage grows as mass to the 0.25 (https://www.sccs.swarthmore.edu/users/08/bblonder/phys120/docs/biewener.pdf).

Files: `src/life/body/skeletal.rs`, `skeletal/*.rs`, `leg.rs`, `kit.rs`, their tests in `src/life/body/tests/`, `src/fauna/motion/fixtures*.rs`.
Check: `cargo test --features dev --lib -- life::body fauna::motion`, then zoo portraits.

### C. The trunk as a loft

1. `Body` gains `trunk: Option<Loft>`: stations along the torso, each with a half width, a top and a bottom.
2. `hide/solid.rs` gains a `Form::Loft` with its distance and bounds; `Field::place` uses it for the torso when the body has one.
3. The builders write stations for chest, withers, ribcage, loin, croup and rump. The plain torso part stays the box that contact and reach read.
4. The belly and girdle masses stay, placed on the loft.

Source: Infinigen builds bodies as a centre line and section profiles (https://ar5iv.labs.arxiv.org/html/2306.09310).
Check: `cargo test --features dev --lib -- life::body::hide`, then clay portraits: back line with withers and croup, belly line with a tuck.

### D. Measurement sets from real animals

1. `Donor` grows from five shares to a full set: chest depth and width, withers and croup height, tuck, the three bone shares of the front and hind legs, neck length and carriage, head length, tail length.
2. One set per real species, 15 to 20 of them, each with its source in the doc comment.
3. An archetype names two to four species. A species of the game draws a convex blend of them from its seed, as Infinigen does with its fitted parts.
4. Shared rigs: per Grant Duncan, antelope, horse and cow share one rig varied by bone scaling (https://www.youtube.com/watch?v=vcEA41eBOGs). The four-legged archetypes read one builder with different sets.

### E. Feet

1. A foot per stance: plantigrade sole, digitigrade paw, unguligrade hoof. Each is a mass on the last leg bone, so it costs no part.
2. The stance comes from the donors: bear and brute plantigrade, cat and wolf digitigrade, deer and bovid unguligrade.

### F. Landmarks and the baby schema

1. Hard points the hide keeps: elbow, hock, withers, point of hip. Small masses with a small blend.
2. Head length grows with mass: larger mammals have longer faces (https://www.nature.com/articles/ncomms3458).
3. Eye size grows slower than the body (https://news.cornell.edu/node/281291).
4. A pass against Lorenz's list (https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11285920/): head size, forehead, eye size and height, limb length and thickness, body roundness. An adult animal of the game fails each item on purpose.

### G. Coat rules

Murray (https://www.math.ttu.edu/~anpeace/files/Math5354Papers/murray_SciAm.pdf): rings on tails and lower legs, a spotted body may carry a striped tail and not the reverse, very small and very large animals are plain. Palettes follow No Man's Sky: no random colour, a lighter underside, markings in a related colour.

### H. Motion of the body

1. Hips, chest and head bob as three balls offset in time (https://gamedeveloper.com/art/animating-four-legged-beasts).
2. The spine flexes at speed (https://www.cs.ubc.ca/~van/papers/2011-TOG-quadruped/paper.pdf).
3. Heavy bodies lumber, thin ones bounce (Duncan, same talk; Hecker et al. 2008, https://www.cse.chalmers.se/edu/year/2011/course/TDA361/Advanced%20Computer%20Graphics/027-hecker%20copy.pdf).

## Order and what blocks what

A first: it is the measuring tool. B before C: the loft is fitted around the new sockets. D after C: the sets fill the stations. E and F after D. G and H touch other files (`fine/coat.rs`, `fauna/motion`) and can run beside D to F.

## Where this meets the combat plan

B, E and F change the plain parts or what the hide draws on them. After each, the lead runs `cargo test --features dev --lib -- fauna::attack avatar::strike`.

## Open

- Spore's skin method (Willmott et al. 2007) was not read.
- Implicit Skinning was read as an abstract only; its cost is unknown. It is the candidate fix if bent joints still pinch after B.
- No source was read on specular at low resolution.

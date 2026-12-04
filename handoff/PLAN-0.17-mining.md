# Mining redesign plan (hybrid voxel ground)

Most of the prior read checks out. Two corrections matter for the design:

- `rocks::mined_vein` (src/world/rocks/veins.rs:122) is not a Perlin field. It is a hash lookup on cells 18 m wide and 1.5 m thick strata. The Perlin bands live in `caves/ore.rs::Ores::closeness`, and they are seeded per cave (`plan.seed`). To make veins continuous, that field has to be seeded from the planet.
- Players already put things down through `craft::ground` and `net::ground::Pile` (heaps with `HEAP`, merged by cell). Dropped ore chunks should use that path.

Two other things in the code shape the plan. `CavePortal::cuts` (caves/plan.rs:79) already cuts whole 2 m cells out of the chunk mesh and collider (build.rs:110). `Aim::rock` already mines any `CaveMineralNode`.

## Data model

- **Lattice in face-chart space**, not in the tangent frame of each chunk. A voxel is indexed by chart x and z plus height y, the same space `Terrain::height(x, z)` uses, and its vertices go through `Embedding` like the chunk mesh does. Neighbouring chunks then share one grid with no seams, "vertical" means radial, and floors follow the height field.
- **Cell size 0.5 m.** A block in block mode is 1 m, which is 2×2×2 cells.
- **Brick of 16³ cells (8 m).** Each cell holds a signed distance as an `i8` in 1/32-cell steps, plus a material `u8`. That is 8 KB raw per loaded brick.
- **Region = one 64 m leaf chunk column**, keyed by `(face, ChunkId leaf)`. Its bricks sit in an 8×8 grid of columns with a sparse vertical index (`i16`).
- **When a region starts:** at the first carve that freeform stamps cannot express. That means a dig deeper than 1.5 m under the original ground, any block or level action, or a carve that hits an existing region. Shallow freeform digs stay as `DigStamp` craters, as today.
- **Base density** is solid below `Drawn::FINE.dug_height`, the 2 m triangles the player sees. Using the drawn triangles rather than the analytic height is what makes the seam exact. Air is carved where `caves::inside` holds, shrunk by 0.25 m so the cave tube wall stays in front. When a region is created, it copies the stamps inside its footprint into its own op log as its first `Crater` ops, so evicting old stamps never changes it.
- **Edits are integer ops** in cell coordinates, about 12 bytes in postcard:
  - `Box { min, max, mode: Carve | Fill }`
  - `Sphere { centre, r_q4 }`
  - `Level { centre, radius, y }`
  - `Crater` (a migrated stamp)

  The same ops in the same order give the same bricks on every machine.

## Cut and stitch

- The **footprint** is the set of 8 m columns that have bricks, plus one column of apron. A height-field cell inside it is dropped with `triangles_kept`, the same rule cave portals use, from both the chunk mesh and its collider.
- Edits are clamped to at least 1 m inside the footprint. When an edit gets close to the edge, the footprint grows and the chunk is re-cut.
- The voxel mesh rebuilds the undug top of its footprint from the base density, which lies exactly on the planes of the 2 m triangles. Its border vertices are snapped onto the cut line, and a 0.25 m skirt (the `mesh/skirt.rs` pattern) hides any sub-millimetre crack.
- Regions are refused within 8 m of a cube face edge. Stamps still work there.

## Meshing

I recommend writing our own **dual contouring**: surface-nets topology (one vertex per cell that changes sign, one quad per crossing edge), with each vertex placed by a 3×3 QEF from finite-difference normals, clamped to its cell and biased toward the mass point. That is about 400 lines and no new dependency. It gives exact planes on box cuts, which means sharp corners, flat floors and true walls.

- `fast-surface-nets` bevels every corner and pulls in `ndshape`.
- `transvoxel` 2.0 is experimental, smooth, and evaluates density many times per cell.

Vertices are shared between triangles. Each vertex carries a material in UV for the tint, as `digs/tint.rs` does.

**LOD:**
- Voxel meshes draw only on detail chunks at `Lod::Near` and the next ring.
- Farther out, each region publishes a 2 m **top-delta grid** (33×33 `i16` cm). Coarse nodes and far chunks subtract it the same way `apply_to_grid` subtracts stamps, so large works can be seen from the air.

## Colliders

- One avian `Collider::trimesh_with_config(FIX_INTERNAL_EDGES)` per brick that has a surface, in the chunk frame, at most 4k triangles.
- Only bricks an op touched are rebuilt. The brick being hit is remeshed in the same frame. Its neighbours are built on the `AsyncComputeTaskPool` and applied in `FixedUpdate` before the physics step, so `SpatialQuery` never sees stale trees (the avian rule in the bevy wiki).

## Save and migration

- New file `ground4.bin` next to `explored3.bin`: zstd of postcard `Vec<(BodyId, Vec<(RegionKey, Vec<Op>)>)>`, written atomically.
- Stamps move out of the TOML save into the same file.
- Migration: old TOML `digs` load as stamps and are written to the binary on the next save. Stamp `dir` is quantised to `f32`, which the wire already uses. Nothing needs converting until a region absorbs the stamps.

## Network

- `PROTOCOL` goes to 11.
- Live edits: `ClientMsg::Carve(CarveOp { body, region, op })`, about 18 bytes, relayed like `DigOp`.
- The server only stores and relays, as the roadmap requires. It never builds ground. It keeps op logs per region, up to 4,096 ops per region and 262,144 per world (about 3 MB). When a limit is reached it refuses with an `Event`, and the HUD says why.
- On joining or arriving on a body, the server sends `ServerMsg::Regions(zstd(postcard))` with the logs of that body in batches of up to 64 KB.
- The server may merge adjacent identical `Box` ops, which is pure integer work.

## Mining tools

- A mode lives on `Held`: `Free | Block | Level`. `R` cycles the modes and the wheel while holding the pick does too. The HUD shows the mode and its key.
- **Free:** carves a sphere. Its radius comes from `dig_power`.
- **Block:** removes the 1 m block behind the hit point (point minus normal × 0.25 m). It takes N hits, from mineral hardness and the pick tier.
- **Level:** the first hit locks the aimed height, snapped to 0.5 m. Each swing levels a column of 1.5 m radius: it carves what is above and fills what is below.
- Gates stay as they are: `refusal(depth, tier, need)` checks each cell removed, and `dig_depth_limit` measures from the original surface.

## Veins and crystals

- Move the Perlin field into `rocks/veins.rs` as `Vein::closeness(planet seed, planet-frame position)`. Caves call it too, so veins run unbroken from caves into dug walls.
- A cell's material:
  - soil above 0.6 m deep;
  - the host surface stone below that;
  - where `closeness > 0`, the `mined_vein` mineral at that depth, measured along the normal as `drawn height - y`.
- When a brick mesh exposes a vein face, nodes are placed by a deterministic hash: at least 2 m apart, with `RockId = hash(body, cell)`. They are spawned with `build_node_mesh`, `node_material` and the `CaveMineralNode` component. The pick mines them one by one through `Aim::rock`, and the `Taken` ledger persists them.

## Feel

- **Cracks:** a `Crack { cell, stage 0..3 }` resource, drawn as a shell that slightly overdraws the aimed block or face with a crack `.wesl`. It resets after 3 s.
- **Hit-stop:** `HitStop.left = 0.03 + 0.006 × Mohs`.
- **Camera kick:** a `Kick` impulse in `view/sway.rs`, scaled by hardness.
- **Debris:** up to 8 dynamic boxes per break, drawn from a pool of 64. They sleep, then despawn after 20 s.
- **Ore drops:** ore chunks are laid as `HEAP` items through `craft::ground` instead of going straight into the pack. The magnet still picks them up.
- **Sound:** new `Outer::{Soil, Stone, Crystal}` values for `Impact`.
- **Sparks:** `strike/feel/spark.rs` fires them when the mineral tier is 3 or more.

## Ground readers to teach about voxels

There will be one API, `world::ground::Solid::floor(chart_xyz)`. Inside a footprint it scans the region density downward; outside, it returns `Drawn::dug_height`. These readers switch to it:

- view/ground.rs (`drawn`), whose camera also gets a ray-cast clamp against walls;
- fauna/ground.rs cache, invalidated per region on each edit;
- `effects::Ground::height`;
- fleck/floor.rs;
- avatar javelin soil.rs and tread/ground.rs;
- player spawn.rs and wake.rs;
- player/lost.rs: a body inside region air is not lost;
- blades/clear.rs, which clears the footprint;
- chunk `Stand`/scatter, which spares props whose foot is in air.

## Budgets (each a test or a probe check)

| What | Budget |
| --- | --- |
| Meshing one brick | ≤ 2 ms in tests, ≤ 0.5 ms release target |
| Brick collider | ≤ 4k triangles |
| Voxel triangles in view | ≤ 60k (new probe line; the coarse 250k budget is unchanged) |
| Loaded bricks | ≤ 256 (2 MB) |
| One op | ≤ 18 B on the wire, 12 B on disk |
| Typical pit region | ≤ 1 KB zstd |
| World | ≤ 3 MB |
| Edit to visible | the same frame for the hit brick |

## Risks

- **Chart distortion near face corners.** Cells there are not perfectly cubic; mitigated by refusing regions near face edges.
- **Seam drift** if `Drawn::FINE` changes.
- **Doubled walls** where a region overlaps a cave tube.
- **QEF vertices folding at thin features.** Clamping to the cell mitigates it; add a test.
- **Avian BVH churn** when many bricks rebuild at once.
- **Gating.** Digging around a gate (the Subnautica lesson). Tier gating per cell must hold.

## Phases (each released alone)

**P1, one ground query (S, ~300 lines).**
- Files: new src/world/ground/solid.rs; change src/view/ground.rs, src/fauna/ground.rs, src/effects/ground.rs, src/avatar/strike/javelin/soil.rs, src/player/spawn.rs, src/player/wake.rs.
- Tests: `solid::tests::floor_in_stamp_matches_drawn`, and a camera test that it does not clip below a dug floor.
- Verify: `cargo test --features dev --lib -- world::ground view:: fauna::ground effects::`. Probe `PROBE_STAGES=foot,herd`: dig a pit and look at the camera and the animals in it.

**P2, voxel tunnels in single player (L, ~2,500 lines).**
- Files: new src/world/vox/{mod,brick,region,op,base,contour,qef,cut,collide,save}.rs; change src/world/chunks/{build,dig}.rs, src/world/digs/map.rs, src/craft/pack/pick/dig.rs, src/player/lost.rs, src/saves/model.rs and capture.rs.
- In a session, digging falls back to stamps.
- Tests:
  - `contour::box_cut_has_flat_floor_and_vertical_wall`
  - `cut::seam_has_no_gap` (border vertices on the drawn triangles within 1 mm)
  - `op::replay_is_deterministic`
  - `region::absorbs_stamps_once`
  - `tests_cost::brick_meshes_in_time`
  - `save::ground4_roundtrip`
- Verify: `-- world::vox world::chunks player::`. New probe stage `play-dig` (examples/probe/playdig.rs plus stages.rs): screenshots of a shaft, a tunnel with an overhang, and the seam seen from 5 m.

**P3, multiplayer and the binary store (M, ~900 lines).**
- Files: crates/net/src/wire/{carve.rs,msg.rs,mod.rs}, crates/net/src/room/carve.rs, crates/net/src/store/ground.rs, src/net/digs/mod.rs; add `zstd` to crates/net/Cargo.toml.
- Tests: `carve_tests::relayed_not_echoed`, `carve_tests::cap_refuses_with_event`, `store::ground_tests::zstd_roundtrip_and_budget` (a pit region ≤ 1 KB).
- Verify: `cargo test -p abstractions-net -p abstractions-server`. Probe `PROBE_STAGES=mp`: a tunnel dug by one client and seen by the other.

**P4, block and level modes (M, ~700 lines).**
- Files: src/craft/pack/pick/{mode.rs,dig.rs}, src/craft/wield.rs, a src/menus/hud mode line.
- Tests: `mode::block_target_behind_face`, `mode::level_locks_height`, `vox::op::fill_needs_material`.
- Verify with probe `play-dig`: a 3×3 room with stairs, and a level pad.

**P5, veins and embedded crystals (M, ~600 lines).**
- Files: src/world/rocks/veins.rs, src/world/caves/ore.rs, src/world/vox/nodes.rs, src/world/caves/minerals.rs.
- Tests: `tests_veins::closeness_continuous_across_cave_and_dig`, `nodes::sites_spaced_and_stable`. The test for the cave vein look must be rewritten on purpose, because caves change seed; say so in the report.
- Verify: `-- world::rocks world::caves world::vox`. Probe: crystals in a dug wall at 6 m.

**P6, feel (M, ~700 lines).**
- Files: src/craft/pack/pick/{crack.rs,debris.rs}, a crack `.wesl`, src/view/sway.rs, src/audio/impact/ground.rs, src/avatar/strike/feel/spark.rs, src/craft/ground/lay.rs.
- Tests: `crack::stages_advance_by_hardness`, `pick::hitstop_scales_with_mohs`, `debris::pool_capped`, `dig::ore_laid_as_heap`.
- Verify: probe `play-dig` mid-swing. The owner judges the feel.

**P7, large works from far (S, ~400 lines).**
- Files: src/world/vox/top.rs, src/world/mesh/coarser.rs, src/world/chunks/far.rs, examples/probe/perfcount.rs (voxel-triangle line).
- Tests: `top::delta_matches_region_surface`, `tests_cost` unchanged.
- Verify: probe `PROBE_STAGES=air,perf`: a pit seen from 500 m, budgets PASS.

## Open questions for the owner

1. Where does fill material come from in level mode and fill: from the pack (soil and rock carried), or free?
2. Shallow digs stay smooth stamps and only deep, block or level digs become voxels: accepted?
3. Is a block target preview allowed in the world (a darkened block, no outline), given the "nothing is decoration" rule?
4. Caves change their vein pattern so veins run continuously into dug walls: accepted?
5. Server limits of 4,096 ops per region and 262,144 per world, with a visible refusal when reached?

### Critical files for implementation
- /Users/fangafunk/Code/Sara/Abstractions-fix/src/world/chunks/build.rs
- /Users/fangafunk/Code/Sara/Abstractions-fix/src/world/chunks/dig.rs
- /Users/fangafunk/Code/Sara/Abstractions-fix/src/craft/pack/pick/dig.rs
- /Users/fangafunk/Code/Sara/Abstractions-fix/src/world/caves/ore.rs
- /Users/fangafunk/Code/Sara/Abstractions-fix/crates/net/src/room/terrain.rs

## Owner answers (2026-12-04)

1. Fill material for level and fill comes from the pack: carried soil and rock, refused with a reason when the pack has none.
2. Shallow freeform digs stay stamps; deep, block and level digs become voxel regions: accepted.
3. A block target preview is allowed: a darkened block, no outline.
4. Caves change their vein pattern so veins run unbroken into dug walls: accepted.
5. Server limits 4,096 ops per region and 262,144 per world, with a visible refusal: accepted.

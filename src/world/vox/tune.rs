//! Tuning of the dug ground: the lattice, the rule that starts a region, the seam and the budgets.

/// Edge of one lattice cell, in metres.
pub const CELL: f32 = 0.5;

/// Cells along one edge of a brick: 8 m.
pub const BRICK: i32 = 16;

/// Points one brick stores: one per cell, at its low corner.
pub const BRICK_POINTS: usize = (BRICK * BRICK * BRICK) as usize;

/// Cells along one edge of a region: a 64 m leaf chunk.
pub const REGION: i32 = 128;

/// Brick columns along one edge of a region.
pub const COLUMNS: i32 = REGION / BRICK;

/// Steps of the stored distance per cell: an `i8` holds about four cells either way.
pub const STEPS: i32 = 32;

/// Cells past its shape at which an op still changes the stored distance.
pub const FALLOFF: i32 = 4;

/// Cells past a brick the mesher reads: two neighbouring regions agree on every point this close to an op.
pub const PAD: i32 = 2;

/// Metres under the original ground past which a face counts as dug, and past which no dig beside a
/// cave mouth may go.
pub const START_DEPTH: f32 = 1.5;

/// Metres the skirt of a region hangs under its seam.
pub const SKIRT: f32 = 0.25;

/// Brick columns, 8 m each, kept clear of a cube face edge: no region reaches into them.
pub const EDGE_COLUMNS: i64 = 1;

/// Radius of the hole the depth gate of bare hands counts a freeform dig to cut, over its reach, a
/// ratio.
pub const FREE_REACH: f32 = 1.25;

/// Weight that pulls a vertex toward the mean of its crossings, against their planes.
pub const BIAS: f32 = 0.05;

/// Metres under the ground the region starts from, craters taken out, above which solid ground keeps
/// the colour the chunk mesh gives that ground.
pub const TOPSOIL: f32 = 0.5;

/// Metres under the ground the region starts from above which solid ground is soil, and under which
/// it is stone.
pub const SOIL: f32 = 0.6;

/// Cells a level op clears above its height.
pub const LEVEL_UP: i32 = 16;

/// Cells a level op fills under its height.
pub const LEVEL_DOWN: i32 = 4;

/// Closeness to the middle of a vein, from 0 to 1, from which a dug face lies in its core: crystals
/// grow there.
pub const CORE: f32 = 0.55;

/// One lattice cell in this many of the core of a vein may grow a crystal.
pub const CRYSTAL_ODDS: u64 = 3;

/// Metres two crystals of a brick stand apart at the least.
pub const CRYSTAL_SPACING: f32 = 1.5;

/// The most crystals one brick grows.
pub const CRYSTALS: usize = 4;

/// Scale of the smallest crystal against a mineral node of a cave, and how much more the largest
/// has, both ratios: a cluster 0.4 m to 0.6 m tall.
pub const CRYSTAL_SCALE: (f32, f32) = (0.32, 0.16);

/// Metres a crystal sinks into the wall it grows from, so its foot never floats.
pub const CRYSTAL_SINK: f32 = 0.06;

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

/// Metres under the original ground past which a freeform dig starts a region.
pub const START_DEPTH: f32 = 1.5;

/// Metres the skirt of a region hangs under its seam.
pub const SKIRT: f32 = 0.25;

/// Brick columns, 8 m each, kept clear of a cube face edge: no region reaches into them.
pub const EDGE_COLUMNS: i64 = 1;

/// Radius of a freeform carve over the depth the stroke digs, a ratio.
pub const FREE_REACH: f32 = 1.25;

/// Weight that pulls a vertex toward the mean of its crossings, against their planes.
pub const BIAS: f32 = 0.05;

/// Metres under the original ground above which solid ground keeps the colour of the surface.
pub const TOPSOIL: f32 = 0.5;

/// Metres under the original ground above which solid ground is soil, and under which it is stone.
pub const SOIL: f32 = 0.6;

/// Metres of crater under which a column still counts as undug, for its colour.
pub const UNDUG: f32 = 0.05;

/// Cells a level op clears above its height.
pub const LEVEL_UP: i32 = 16;

/// Cells a level op fills under its height.
pub const LEVEL_DOWN: i32 = 4;

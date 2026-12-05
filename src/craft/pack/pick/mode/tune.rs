//! Tuning of the block and level digs: the block, the column, what a fill costs and the preview.

/// Metres behind the face struck at which the block of a block dig is taken.
pub const BEHIND: f64 = 0.25;

/// Lattice cells along one edge of a block: 1 m.
pub const BLOCK: i32 = 2;

/// Radius of the column a level blow levels, in lattice cells: 1.5 m.
pub const LEVEL_RADIUS: i32 = 3;

/// Units of stone the pack gives for each cubic metre a level blow fills.
pub const FILL_PER_M3: f32 = 2.0;

/// Opacity of the preview of a shaped dig, from 0 to 1: how much it darkens the ground under it.
pub const GHOST_ALPHA: f32 = 0.4;

/// Size of the preview of a block over the block itself, a ratio: its faces stand clear of the
/// ground they darken.
pub const GHOST_GROW: f32 = 1.02;

/// Thickness of the disc that previews a level dig, in metres.
pub const DISC: f32 = 0.04;

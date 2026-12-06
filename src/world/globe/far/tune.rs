//! Tuning of the far ball bake.

/// Depth of a hollow, in texel widths, at which a texel of the ball loses all of [`HOLLOW_GAIN`] of
/// its sky: how far its middle lies under the ring of ground one texel around it. A ring one texel
/// width higher stands about 34 degrees over the middle. A count of texel widths.
pub const HOLLOW_DEPTH: f32 = 1.0;

/// Most of the open sky a texel at the bottom of a hollow loses, the sine squared of a horizon 34
/// degrees up. A share of 1.
pub const HOLLOW_GAIN: f32 = 0.3;

/// How far under sea level the ground of the ball stops, as the coarse nodes of the world draw their
/// flat sea so that the real sea covers it: `SEA_DROP` of `world/mesh/style.rs`, which a test reads.
/// The slopes of the coasts lean the same on the ball as on the ground. Metres.
pub const SEA_DROP: f32 = 1.5;

/// Levels over the leaves from which a coarse node of the world reads the ground at the spacing of
/// [`READ_CELLS`] cells per side, not of its own cells: `READ_LEVEL` of `world/mesh/tune.rs`, which a
/// test reads. The ball reads the ground as the nodes it stands for do. Quadtree levels.
pub const READ_LEVEL: u8 = 4;

/// Most cells per side such a node reads the ground at: `READ_CELLS` of `world/mesh/tune.rs`, which a
/// test reads. Cells.
pub const READ_CELLS: usize = 16;

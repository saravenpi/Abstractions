//! Tuning constants of the weapon catalogue: the costs and budgets no measurement pins down.

/// Most triangles a drawn hand weapon may have, in at most three meshes, one for each finish.
pub const HAND_TRIANGLES: usize = 2000;

/// Most triangles a drawn gun may have, in at most three meshes, one for each finish.
pub const GUN_TRIANGLES: usize = 2000;

/// How far the drawn tip of a hand weapon may lie from its reach, in metres.
pub const REACH_TOLERANCE: f32 = 0.02;

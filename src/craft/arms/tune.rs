//! Tuning constants of the weapon catalogue: the costs and budgets no measurement pins down.

/// Most triangles a drawn hand weapon may have.
pub const HAND_TRIANGLES: usize = 200;

/// Most parts, one draw call each, a drawn hand weapon may have.
pub const HAND_PARTS: usize = 10;

/// Most triangles a drawn gun may have, in one mesh and one draw call.
pub const GUN_TRIANGLES: usize = 400;

/// How far the drawn tip of a hand weapon may lie from its reach, in metres.
pub const REACH_TOLERANCE: f32 = 0.02;

//! Tuning constants of the weapon catalogue: the costs and budgets no measurement pins down.

/// Stamina a light swing of any hand weapon costs, in stamina points out of 100.
pub const STAMINA_BASE: f32 = 8.0;

/// Stamina a light swing costs per kilogram of weapon, in points per kilogram.
pub const STAMINA_PER_KG: f32 = 12.0;

/// Stamina a full draw of the bow costs, in points.
pub const STAMINA_DRAW: f32 = 10.0;

/// Poise a blow breaks per unit of momentum at the head, in points per kilogram metre per second.
pub const POISE_PER_MOMENTUM: f32 = 2.0;

/// Poise a shot breaks per joule it carries, in points per joule.
pub const POISE_PER_JOULE: f32 = 0.08;

/// Most triangles a drawn hand weapon may have.
pub const HAND_TRIANGLES: usize = 200;

/// Most parts, one draw call each, a drawn hand weapon may have.
pub const HAND_PARTS: usize = 10;

/// Most triangles a drawn gun may have, in one mesh and one draw call.
pub const GUN_TRIANGLES: usize = 400;

/// How far the drawn tip of a hand weapon may lie from its reach, in metres.
pub const REACH_TOLERANCE: f32 = 0.02;

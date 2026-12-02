//! Tuning constants of a body that stands on a hull: its grip and what the air pushes on.

/// Friction coefficient of the soles on a hull, with no unit: rubber soled boots on dry painted
/// metal hold between 0.6 and 1.0 times the force that presses them on it. The hull can push the
/// body along itself with no more than this share of that force: beyond it the body slides.
pub const GRIP: f32 = 0.8;

/// Acceleration in metres per second squared the magnets of the soles press the body on a hull
/// with, on top of its weight: a third of the weight at home. It is what holds a body on a hull
/// in free fall, where it weighs nothing, and it is a force like the weight: the grip it gives is
/// [`GRIP`] times it, and a hull that drops away faster than the fall plus this leaves the body.
/// Zero makes the soles plain rubber.
pub const SOLE_CLAMP: f32 = 3.0;

/// Drag area of the standing robot in square metres: its drag coefficient, about 1.0 for an
/// upright body square to the wind, times the 0.7 square metres it shows to it. The force of
/// the wind on it is the dynamic pressure, half the air density times the airspeed squared,
/// times this.
pub const DRAG_AREA: f32 = 0.7;

/// Metres under its soles within which a body that left the deck of a hull, in a jump or thrown
/// up, still moves with that hull: three jumps high. Past it, or with no deck under it, the
/// body is on its own with the velocity it had.
pub const AIR_REACH: f32 = 3.0;

/// Speed over the ground in metres per second past which a body that leaves a hull is handed to
/// the flight gear as a fall, which keeps its speed and lets the air slow it, instead of to the
/// legs, which would stop it in the air: faster than a sprint.
pub const FLUNG: f32 = 12.0;

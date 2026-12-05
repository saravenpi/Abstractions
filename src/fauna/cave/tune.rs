//! Tuning of the animals that live in caves.

/// Most animals one cave holds; each cave holds one to this many.
pub const MOST: u32 = 3;

/// Share of the half-width of the chamber an animal roams within: the floor is level across the
/// middle of the chamber and curves up into the walls past it.
pub const ROOM: f32 = 0.7;

/// Metres of the least radius an animal of a cave roams within.
pub const LEAST: f32 = 2.0;

/// Metres a body keeps under the roof of the chamber.
pub const HEADROOM: f32 = 0.5;

/// Seconds an animal of a cave stays about one place before it heads to the next: it walks there in
/// about two, so it is seldom still for long.
pub const ROAM_EVERY: f64 = 4.0;

/// Share of its radius within which an animal of a cave picks the next place it heads to.
pub const ROAM_REACH: f32 = 0.8;

/// Metres the ground an animal of a cave judges its way on rises per metre past the radius it roams
/// within: a wall its mind turns along instead of pushing into.
pub const WALL_RISE: f32 = 10.0;

/// Salt of the herd identity of the animals of a cave, mixed with the seed of the cave.
pub const CAVE_KEY: u64 = 0xCA7E_F01C;

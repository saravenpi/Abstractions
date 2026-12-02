//! Tuning of the loads that no measurement pins down. Times are seconds, masses kilograms, lengths
//! metres.

/// Rounds one slot of the pack holds, by load in [`super::LOADS`] order: plain rounds stack as
/// every material does, special ones fewer, the explosive fewest.
pub const STACKS: [u16; 7] = [64, 24, 8, 16, 16, 12, 12];

/// Seconds of poison a dose leaves in hide, before the tissue scales it.
pub const POISON_SECONDS: f32 = 14.0;

/// Seconds of burning a dose leaves in hide, before the tissue scales it.
pub const FIRE_SECONDS: f32 = 6.0;

/// Seconds of sleep a dose leaves in hide, before the tissue scales it.
pub const SLEEP_SECONDS: f32 = 18.0;

/// Seconds of stun a dose leaves in hide, before the tissue scales it: about one attack missed.
pub const SHOCK_SECONDS: f32 = 1.6;

/// Share of every ailment the largest animal of a planet keeps, unitless: it shakes them off.
pub const BOSS_RESIST: f32 = 0.5;

/// Most kilograms of an animal a piercing round passes through and flies on.
pub const PIERCE_KG: f32 = 40.0;

/// Share of its damage a piercing round keeps after it passed through an animal, unitless.
pub const PIERCE_KEEP: f32 = 0.6;

/// Metres a piercing round is carried on past the point it entered an animal, so it does not
/// strike the same body again: a small body is shorter than this.
pub const PIERCE_GAP: f32 = 1.0;

/// Radius of the burst of an explosive bullet and of an explosive arrow, in metres.
pub const BURST_RADIUS: [f32; 2] = [1.5, 2.0];

/// Share of the energy of a launcher's blast the burst of an explosive bullet or arrow carries,
/// unitless.
pub const BURST_SHARE: f32 = 0.5;

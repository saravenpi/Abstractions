//! Tuning of the body sounds: the pump near the fall and the hum of the repair station.

/// Seconds between two beats just under the critical health, and at 0.
pub const BEAT_PERIOD: (f32, f32) = (1.3, 0.7);

/// Seconds from a beat to its softer second beat.
pub const BEAT_GAP: f32 = 0.2;

/// Share of the level of the first beat the second one sounds at, unitless.
pub const DUB: f32 = 0.6;

/// Level of a beat just under the critical health, and at 0.
pub const BEAT_LEVEL: (f32, f32) = (0.14, 0.28);

/// Pitch of a thump at its end, in hertz: low, yet high enough for laptop speakers.
pub const THUMP_HZ: f32 = 72.0;

/// Share of [`THUMP_HZ`] the pitch of a thump starts above it, unitless.
pub const THUMP_DROP: f32 = 0.6;

/// Seconds the pitch of a thump takes to fall by two thirds of its drop.
pub const THUMP_SWEEP: f32 = 0.03;

/// Seconds a thump takes to fall to a third of its level.
pub const THUMP_DECAY: f32 = 0.07;

/// Pitch of the hum of the repair station on a robot at 0, in hertz.
pub const HUM_HZ: f32 = 147.0;

/// Share of [`HUM_HZ`] the hum rises by as the robot comes back whole: a fifth.
pub const HUM_RISE: f32 = 0.5;

/// Level of the fifth of the hum against its root, unitless.
pub const HUM_FIFTH: f32 = 0.4;

/// Level of the hum.
pub const HUM_LEVEL: f32 = 0.09;

/// Sways a second of the level of the hum, in hertz.
pub const HUM_SWAY: f32 = 3.0;

/// Share of the level of the hum each sway takes, unitless.
pub const HUM_DEPTH: f32 = 0.3;

/// Seconds the hum takes to swell in or die away.
pub const HUM_SWELL: f32 = 0.25;

/// Seconds the whine of the power going down lasts once the robot falls.
pub const WHINE: f32 = 1.4;

/// Pitch of that whine as it starts and as it dies, in hertz.
pub const WHINE_HZ: (f32, f32) = (420.0, 60.0);

/// Level of that whine as it starts.
pub const WHINE_LEVEL: f32 = 0.12;

/// Health from which the robot counts as whole when the station stops, from 0 to 1.
pub const WHOLE: f32 = 0.99;

/// Pitch of the first note of the chime of a finished repair, in hertz; the second is a fifth up.
pub const CHIME_HZ: f32 = 660.0;

/// Seconds after which the second note of the chime starts, and seconds it takes to fall to a
/// third of its level. The first note falls to a third in the first of the two.
pub const CHIME: (f32, f32) = (0.14, 0.35);

/// Level of the chime.
pub const CHIME_LEVEL: f32 = 0.14;

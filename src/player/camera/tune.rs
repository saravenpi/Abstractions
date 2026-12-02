//! Tuning of the camera in a fight: the shake, the punch of the field of view and the lock-on.
//!
//! The shake follows the trauma model of Squirrel Eiserloh's GDC 2016 talk "Juicing your cameras
//! with math" (https://www.gdcvault.com/play/1023557/Math-for-Game-Programmers-Juicing, members
//! only, so its values come from implementations that cite it, such as
//! https://docs.rs/bevy/0.17.3/src/2d_screen_shake/2d_screen_shake.rs.html and
//! https://kidscancode.org/godot_recipes/3.x/2d/screen_shake/): a blow adds trauma, trauma decays
//! linearly, and the camera turns by trauma squared times a small most angle, along smooth noise.
//! The angles stay a few degrees and the setting starts at Low, as the Xbox accessibility guideline
//! on motion asks (https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/117).

/// Most turn of the camera at full trauma and the Full setting, in radians: yaw, pitch, roll.
pub const MAX_TURN: [f32; 3] = [0.035, 0.035, 0.025];

/// Frequency of the noise the shake follows, in radians per second of its sines.
pub const SHAKE_HZ: f32 = 22.0;

/// Trauma a blow adds by its weight, light, heavy, crushing, on the robot that struck it; the
/// robot struck takes [`STRUCK`] times as much.
pub const TRAUMA: [f32; 3] = [0.15, 0.4, 0.65];

/// How much more a blow shakes the camera of the robot it struck than that of the one that struck.
pub const STRUCK: f32 = 1.3;

/// Seconds the shake of a blow lasts, by its weight: light, heavy, crushing.
pub const SHAKE_SECONDS: [f32; 3] = [0.25, 0.45, 0.7];

/// Narrowing of the field of view on a heavy and on a crushing blow, in radians (2 and 4 degrees),
/// smaller than the 5 to 8 degrees a rule of thumb gives
/// (https://gamejuice.pages.dev/articles/camera-juice-framing-fov-cinematography, read in a search
/// result only) so that it never sickens.
pub const PUNCH: [f32; 2] = [0.035, 0.07];

/// Seconds a punch of the field of view takes to come back.
pub const PUNCH_SECONDS: f32 = 0.3;

/// Farthest an animal can be to be locked on to, in metres.
pub const LOCK_RANGE: f32 = 25.0;

/// Farthest a locked animal can go before the lock lets go, in metres.
pub const LOCK_BREAK: f32 = 35.0;

/// Least cosine between the view and an animal to lock on to it: within about 60 degrees.
pub const LOCK_CONE: f32 = 0.5;

/// Rate at which the view turns toward a locked animal, per second: the share of the angle left
/// closed in a second is `1 - exp(-LOCK_RATE)`.
pub const LOCK_RATE: f32 = 4.0;

/// Least height above the root of an animal the lock looks at, in metres: it looks at the hips of
/// one that stands, which puts the middle of a small animal too near the ground to see.
pub const LOCK_HEIGHT: f32 = 0.3;

/// Speed of a turn of the mouse that breaks the lock, in radians per second: a deliberate flick,
/// 0.12 radians in a frame at 60 frames per second, the same flick at any frame rate.
pub const LOCK_FLICK: f32 = 7.2;

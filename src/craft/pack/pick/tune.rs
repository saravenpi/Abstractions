//! Tuning constants of how breaking stone and ground feels: the cracks, the hit-stop, the kick of
//! the camera, the debris and the sparks.

/// Depth under the first ground above which a dig is in soil, in metres: deeper, it is stone.
pub const SOIL_DEPTH: f32 = 0.6;

/// Mohs hardness of soil, which cracks in few blows.
pub const SOIL_MOHS: f32 = 2.0;

/// Seconds without a blow after which a crack is forgotten.
pub const CRACK_IDLE: f32 = 3.0;

/// Farthest a blow on the ground may land from the crack under way and still work on it, in metres.
pub const FACE_SPAN: f64 = 0.75;

/// Most blows anything takes to break, unitless: the three stages of a crack, then the break.
pub const MOST_BLOWS: u8 = 4;

/// Mohs hardness each further blow to break stands for, unitless.
pub const MOHS_PER_BLOW: f32 = 3.0;

/// Seconds the world pauses after a blow on stone of no hardness, and what each degree of Mohs
/// adds, in seconds.
pub const STOP: (f32, f32) = (0.03, 0.006);

/// How much harder a blow that breaks kicks the camera than one that only cracks, unitless.
pub const KICK_BREAK: f32 = 1.6;

/// Most chunks of debris one break throws, and how many the pool holds at once.
pub const DEBRIS: (usize, usize) = (8, 64);

/// Seconds a chunk of debris lies before it is taken away.
pub const DEBRIS_LIFE: f32 = 20.0;

/// Speed chunks of debris leave the break at, in metres per second.
pub const DEBRIS_SPEED: f32 = 2.8;

/// Smallest and largest side of a chunk of debris, in metres.
pub const DEBRIS_SIZE: (f32, f32) = (0.05, 0.12);

/// Restitution and friction of a chunk of debris on the ground, unitless: stone bounces a little and
/// stays where it rolls.
pub const DEBRIS_BOUNCE: (f32, f32) = (0.3, 0.8);

/// Linear RGB of a clod of soil.
pub const DIRT: [f32; 3] = [0.28, 0.22, 0.16];

/// Half the side of the crack drawn on what is struck, in metres, and how far it stands off the
/// surface toward the eye.
pub const CRACK_SIZE: (f32, f32) = (0.3, 0.02);

/// Depth and radius in metres of the crater one bite of a mining laser leaves: about 1.3 litres,
/// some 4 kg of basalt, which one laser spalls in about a minute and a half up close.
pub const BITE: (f32, f32) = (0.06, 0.15);

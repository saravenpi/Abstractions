//! Tuning of the sounds of mining. Levels run from 0 to 1, sizes are against a person-sized body,
//! densities are in kilograms per cubic metre, hardness on the Mohs scale, masses in kilograms,
//! lengths in metres and times in seconds.

/// Density from which a stone sounds as an ore: denser than any rock of the ground.
pub const ORE_DENSITY: f32 = 3500.0;

/// Hardness from which an ore sounds hard rather than soft.
pub const HARD_ORE: f32 = 5.0;

/// Level of a blow of bare hands.
pub const HAND_LEVEL: f32 = 0.42;

/// Level of a blow of a pick of tier 0, and what each tier above adds: a better pick hits harder.
pub const PICK_LEVEL: (f32, f32) = (0.55, 0.08);

/// Level of the creak of a crack at stage 1 against the blow, and what each later stage adds.
pub const CREAK_LEVEL: (f32, f32) = (0.35, 0.15);

/// Size of the creak of a crack at stage 1, and the share it shrinks by at each later stage: a
/// smaller size sounds higher, so the creak rises as the crack grows.
pub const CREAK_SIZE: (f32, f32) = (1.25, 0.25);

/// Level of the blow that breaks against a blow that only cracks.
pub const BREAK_LEVEL: f32 = 1.15;

/// Level of the debris of a break against the blow that breaks.
pub const DEBRIS_LEVEL: f32 = 0.7;

/// Size of a mineral node of a cave: a body set in the wall of the cave rings lower and longer than
/// a loose rock.
pub const NODE_SIZE: f32 = 1.3;

/// Size of the break of a block dig and of a level dig: more ground comes away than in a round hole.
pub const SHAPED_SIZE: (f32, f32) = (1.5, 1.8);

/// Level of a piece taken into the pack.
pub const PICKUP_LEVEL: f32 = 0.45;

/// Least and most mass in kilograms the pack may gain in one change for it to sound as a piece
/// taken: less is a rounding, more is a load of the world.
pub const PICKUP_KG: (f32, f32) = (0.02, 30.0);

/// Places where this robot struck lately that the sounds of mining remember.
pub const SPOTS: usize = 8;

/// Seconds a place struck is remembered: long enough for the dig that follows the blow a frame
/// later.
pub const KEEP: f32 = 0.3;

/// Metres within which a blow lands on a place remembered: the game sends the same point.
pub const NEAR: f32 = 0.01;

//! Tuning of the impact sounds. Lengths are in metres, masses in kilograms, energies in joules,
//! frequencies in hertz and times in seconds.

/// Voices of the bank of impact sounds: a quake, a hit and a gunshot fit at once, beside the blips
/// of [`crate::audio::cues`], which they never take.
pub const BANK: usize = 16;

/// Most layers of one impact sound.
pub const LAYERS: usize = 6;

/// Mass of a person-sized body, the size 1 every other size is measured against.
pub const PERSON_KG: f32 = 80.0;

/// Smallest and largest size the game asks for: a hand-sized body and a body of about 40 tonnes.
pub const SIZES: (f32, f32) = (0.25, 8.0);

/// Energy of a blow that is heard at its level one metre off: a firm blow of a club. Past it the
/// reach grows as the square root of the energy, as the pressure of a source does.
pub const BLOW_JOULES: f32 = 100.0;

/// Shortest and longest reach of a blow: a tap, and a blow that shakes the ground.
pub const BLOW_REACH: (f32, f32) = (0.5, 12.0);

/// Reach of the far report of a gunshot: a muzzle blast is about 30 dB over a hard blow.
pub const REPORT_REACH: f32 = 25.0;

/// Reach of the mechanism of a gun, a casing and a dodge: the hand and the feet.
pub const HAND_REACH: f32 = 0.6;

/// Reach of a footfall of a body of [`PERSON_KG`]; it grows as the square root of the mass.
pub const FOOT_REACH: f32 = 1.0;

/// Lightest animal whose footfalls are heard here: lighter feet are lost under the wind.
pub const FOOT_MIN_KG: f32 = 150.0;

/// How much farther a stomp of the ground reaches than a footfall of the same animal.
pub const QUAKE_REACH: f32 = 4.0;

/// Reach of a tree that falls: heard across a clearing, well past a blow of the axe.
pub const FELL_REACH: f32 = 30.0;

/// Height of a person in metres, the size 1 the height of a tree is measured against.
pub const PERSON_M: f32 = 1.8;

/// Longest reach of anything here: past it a sound gains no more range.
pub const REACH_MAX: f32 = 80.0;

/// Mass in kilograms at which the sounds of an animal are as loud as they get: a mass a hundred
/// times that of a person.
pub const LOUD_KG: f32 = 8000.0;

/// Share of the energy a weapon puts in the air when it parries or blocks, against a clean blow.
pub const GUARD_SHARE: f32 = 0.5;

/// Seconds of a reload left last frame under which a reload that stops counts as finished rather
/// than broken off: longer than any frame in play.
pub const RELOAD_END: f32 = 0.25;

/// Factor of the pitch and the timing of each variant of a recipe.
pub const VARY: [f32; 4] = [1.0, 1.07, 0.93, 1.13];

/// Lowest and highest factor of the pitch the audio thread draws for each play, besides the variant.
pub const JITTER: (f32, f32) = (0.96, 1.04);

/// Lowest and highest factor of the level the audio thread draws for each play: up to 1 dB down,
/// so a repeat differs in loudness as well as in pitch.
pub const SWAY: (f32, f32) = (0.89, 1.0);

/// Voices the footfalls of big animals may hold at once: two footfalls of three layers. A herd on
/// the horizon never takes the voices of a gunshot or a kill.
pub const FOOT_VOICES: usize = 6;

/// Layers that may wait for their time to sound without holding a voice: the travel of a far
/// sound and the late layers of a recipe.
pub const WAITING: usize = 32;

/// Seconds a voice taken for a louder layer takes to fall silent: short, and still free of a click.
pub const STEAL_FADE: f32 = 0.005;

/// Seconds a layer may sound late when no voice is free in time; past it the layer is dropped.
pub const LATE: f32 = 0.05;

/// Share of its pitch a seeded strike moves up or down as a whole: a pick never lands twice alike.
pub const SEED_PITCH: f32 = 0.03;

/// Share of its pitch each layer of a seeded strike moves on its own, on top of [`SEED_PITCH`].
pub const SEED_SPREAD: f32 = 0.01;

/// Seconds each layer after the first of a seeded strike may start later than written.
pub const SEED_LATE: f32 = 0.008;

/// Least share of its level a layer after the first of a seeded strike keeps.
pub const SEED_FADE: f32 = 0.5;

//! Tuning of the voices of animals: levels, how many sound at once, the shapes of the glottal pulse
//! and the muffling of the water. The air on the way is the spatial path's.

/// Voices of animals that can sound at once.
pub const THROATS: usize = 6;

/// Contact and young calls that may sound at once: past it a chorus becomes a wall, so a new one waits
/// for its turn, as neighbouring animals avoid calling over each other.
pub const CHORUS: usize = 3;

/// Share of its length a call of a species must have sounded before another of the same species may
/// start a contact call: they answer each other instead of calling in unison.
pub const TURN: f32 = 0.6;

/// Level of a call heard beside the head, before its cry and its distance.
pub const LEVEL: f32 = 0.12;

/// Root mean square a voice is brought to before its envelope, against a full scale of 1.
pub const BODY_RMS: f32 = 0.4;

/// Seconds the level follower of a voice takes to hear a change of its root mean square.
pub const FOLLOW: f32 = 0.03;

/// Seconds a voice taken for another call takes to fade out: long enough to leave no click.
pub const HAND: f32 = 0.008;

/// Share of the glottal period the folds take to open, and to close: the Rosenberg pulse.
pub const OPEN: (f32, f32) = (0.45, 0.18);

/// Value of the logistic map in its chaotic range that drives the irregular periods of a rough voice.
pub const CHAOS_R: f32 = 3.91;

/// Roughness, 0 to 1, between which the pulse train doubles its period: subharmonics.
pub const SUBHARMONIC: (f32, f32) = (0.25, 0.65);

/// Roughness between which the period-doubled train breaks into deterministic chaos.
pub const CHAOTIC: (f32, f32) = (0.55, 1.0);

/// Level of the second, unrelated tone of a biphonating voice against the first.
pub const BIPHONIC: f32 = 0.3;

/// Samples between two retunings of the filters that follow the pitch.
pub const RETUNE: u32 = 32;

/// Corner in hertz of the low-pass of a call heard through the surface of the water, and the share
/// of the level it keeps.
pub const MUFFLE: (f32, f32) = (650.0, 0.5);

/// Share of the level the voice of the companion keeps while an animal calls: it ducks under.
pub const BUDDY_UNDER: f32 = 0.5;

/// Factor of the formants of an angry predator that lowers its larynx, lower than the 0.8 of any
/// other animal: the size cheat of a hunter that threatens.
pub const LOWERED_PREDATOR: f32 = 0.68;

/// Roughness, 0 to 1, an angry call adds to the folds: more subharmonics and chaos.
pub const ANGRY_ROUGH: f32 = 0.15;

/// Roughness and share of breath of the calm voice of a predator: a huff and a rumble, not a growl.
pub const CALM_PREDATOR: (f32, f32) = (0.08, 0.55);

/// Pitch factors at the start, middle and end of a note of the calm voice of a predator: low, falling.
pub const CALM_PITCH: [f32; 3] = [0.9, 0.88, 0.7];

/// Masses in kilograms between which a whistle roughens into a screech: big air animals screech,
/// bird-sized ones keep a clean whistle.
pub const SCREECH_KG: (f32, f32) = (5.0, 80.0);

/// Roughness a syrinx of a big animal adds to every note, at full size.
pub const SCREECH_ROUGH: f32 = 0.35;

/// Kilograms from which a breather draws breath before it roars and blows it out after an angry call.
pub const INHALE_KG: f32 = 30.0;

/// Share of the length of a note an inhale lasts, its shortest and longest in seconds, and its level.
pub const INHALE: (f32, f32, f32, f32) = (0.6, 0.18, 0.7, 0.5);

/// Share of the length of the last note the breath after an angry call lasts, and its level.
pub const EXHALE: (f32, f32) = (0.5, 0.35);

/// Roughness the scream adds over the note, 0 to 1: it breaks into chaos before the body does.
pub const SCREAM_ROUGH: f32 = 0.35;

/// Share of breath in the scream.
pub const SCREAM_BREATH: f32 = 0.25;

/// Resonance of the ring of the scream: broad, a strained, open throat.
pub const SCREAM_Q: f32 = 1.2;

/// Share of the scream that passes its ring untouched.
pub const SCREAM_DIRECT: f32 = 0.3;

/// Shares of a note between which the scream swells in: the roar opens low and the scream joins it.
pub const SCREAM_SWELL: (f32, f32) = (0.08, 0.4);

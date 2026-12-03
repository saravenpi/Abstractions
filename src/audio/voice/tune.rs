//! Tuning of what size and strain add to the voices of animals: loudness, sub, buzz and screech.

/// Mass in kilograms of an animal whose call keeps the level `throat::tune::LEVEL` sets.
pub const REF_KG: f32 = 50.0;

/// Exponent of the mass in the gain of a call beside the animal, and the least and most gain. The
/// reach of a call already grows as the cube root of the mass, which carries half the rise in
/// decibels of an elephant over a songbird, about 30 dB over five decades of mass; this exponent
/// carries the rest, so a giant beside the listener is louder than a small animal beside it. A
/// 1 kilogram animal is 6 dB under the reference and 10 tonnes 8 dB over it.
pub const LOUD: (f32, f32, f32) = (1.0 / 6.0, 0.5, 2.5);

/// Masses in kilograms between which the sub under a larynx fades in, none under the first.
pub const SUB_KG: (f32, f32) = (250.0, 4000.0);

/// Level of the sub against the body of the voice, at full.
pub const SUB: f32 = 0.7;

/// Lowest pitch in hertz of the sub: an octave under the note while that stays over it, else the
/// note itself, so the sub stays where headphones and small speakers still play it.
pub const SUB_FLOOR: f32 = 35.0;

/// Rate in hertz of the buzz of a giant and of a small animal: inside the 30 to 150 Hz band of
/// amplitude modulation that makes a scream rough (Arnal et al. 2015).
pub const BUZZ_HZ: (f32, f32) = (40.0, 120.0);

/// Tens logarithms of the masses in kilograms between which the buzz slows from small to giant.
pub const BUZZ_KG: (f32, f32) = (-1.0, 4.0);

/// Depth of the buzz each step of force adds, and the deepest buzz.
pub const BUZZ_FORCE: (f32, f32) = (0.1, 0.6);

/// Index in radians of the phase modulation of a whistle at full roughness, and the ratio of its
/// modulator to the note: off the harmonics, so the sidebands grate into a screech.
pub const SCREECH: (f32, f32) = (3.0, 1.41);

/// Share of the sample rate the highest sideband of a screech stays under: no folding back.
pub const SCREECH_TOP: f32 = 0.4;

/// What each step of force does to a cry: roughness added, gain, and the factor of the length of
/// its notes. A call of its own accord, then a light, a heavy and a crushing push.
pub const STRAIN: [(f32, f32, f32); 4] = [
    (0.0, 1.0, 1.0),
    (0.0, 0.8, 0.8),
    (0.1, 1.0, 1.0),
    (0.25, 1.25, 1.4),
];

/// Mass in kilograms past which an animal is heard farther than the earshot of the hearing, as the
/// cube root of its mass over it: 2.2 times as far at 10 tonnes.
pub const FAR_KG: f32 = 1000.0;

/// Masses in kilograms between which the sub under the larynx of a predator fades in: hunters
/// rumble from a smaller size than grazers, the size cheat of a body that must sound bigger.
pub const SUB_KG_PREDATOR: (f32, f32) = (120.0, 1200.0);

/// Factor of the sub of a predator in an angry call, at most [`SUB`]: it sounds bigger when it threatens.
pub const ANGRY_SUB: f32 = 1.5;

/// Masses in kilograms between which the grit of a growl fades in: none under the first, so small
/// grazers stay soft.
pub const GRIT_KG: (f32, f32) = (3.0, 150.0);

/// Level of the grit against the folds, 0 to 1: in an angry call, in a cry of fear or pain, and in the
/// calm rumble of a predator.
pub const GRIT: (f32, f32, f32) = (0.55, 0.3, 0.2);

/// Masses in kilograms between which the scream over a roar fades in: none under the first.
pub const SCREAM_KG: (f32, f32) = (30.0, 300.0);

/// Level of the scream against the folds of the body: in an angry call, and in pain or death.
pub const SCREAM: (f32, f32) = (0.6, 0.4);

/// Least and most ratio of the pitch of the scream over that of the body, picked by the voice print:
/// the high element layered over a low roar (Rydstrom's T. rex, a baby elephant over a tiger).
pub const SCREAM_RATIO: (f32, f32) = (2.5, 4.0);

/// Hertz of the resonance the scream rings for an animal of [`REF_KG`], and the exponent of the
/// mass in it: a bigger throat rings a little lower.
pub const SCREAM_RING: (f32, f32) = (2600.0, -0.08);

/// Lowest and highest hertz of the resonance of the scream.
pub const SCREAM_RING_SPAN: (f32, f32) = (1400.0, 4000.0);

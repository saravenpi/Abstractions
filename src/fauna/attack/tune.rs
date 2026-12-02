//! Tuning of the attacks and of the dead: wind-ups, reaches, shares of the body that carry a blow,
//! and the fall of a body that died.

/// Seconds of wind-up of an attack by a body of no length.
pub const WIND_BASE: f32 = 0.25;

/// Seconds of wind-up for each square root of a body length over the gravity: the Froude scaling of
/// the gaits, so a 1 m animal on a 22 m/s² world winds up for 0.68 s.
pub const WIND_FROUDE: f32 = 2.0;

/// Recovery after the blow, in wind-ups.
pub const RECOVER: f32 = 1.5;

/// Seconds the blow of a bite, swipe, lunge or sweep takes to arrive.
pub const STRIKE: f32 = 0.18;

/// Seconds a charge or a trample runs.
pub const DASH: f32 = 0.6;

/// Mass in kilograms over which an animal tramples.
pub const TRAMPLE_KG: f32 = 500.0;

/// Neck length over body length over which an animal lunges.
pub const LUNGE_NECK: f32 = 0.6;

/// Body lengths of room a charge needs before the target.
pub const CHARGE_ROOM: f32 = 2.0;

/// Metres past the body length from which an animal charges.
pub const CHARGE_RANGE: f32 = 8.0;

/// Half the angle in radians in front of the animal in which it charges.
pub const CHARGE_CONE: f32 = 0.45;

/// Metres of air between the part that strikes and the body it strikes under which the blow lands:
/// the width of a hand, so a blow lands only where the drawn body reaches.
pub const CONTACT: f32 = 0.15;

/// Seconds after the blow is thrown in which it still lands: a neck and a tail lag on their springs
/// and arrive a little after the beat.
pub const FOLLOW: f32 = 0.12;

/// Metres past half the body a bite is taken to travel in its blow, which sets its speed.
pub const MOUTH: f32 = 0.5;

/// Share of the weight of a running body its feet can push with on soil, unitless: the friction of
/// a hoof or a claw on turf, 0.5 to 0.7. It bounds how fast a charge is after a given run from rest.
pub const GRIP: f32 = 0.6;

/// Share of the mass that moves with each attack, in the order of [`super::kinds::Kind`]: a charge,
/// a sweep, a lunge, a swipe, a bite and a trample.
pub const SHARE: [f32; 6] = [0.5, 0.08, 0.06, 0.1, 0.03, 1.0];

/// Stiffness in gigapascals and mass in kilograms of the plate of the robot that a blow rings: an
/// aluminium alloy, our estimate.
pub const PLATE: (f32, f32) = (70.0, 8.0);

/// Metres from its middle the robot is struck at above its feet: its blows land at the height of
/// the part that struck, within this much of the middle of the body.
pub const SPREAD: f32 = 0.9;

/// Seconds a hit part takes to spring back.
pub const FLINCH: f32 = 0.4;

/// Longest push in body lengths of a hit part.
pub const FLINCH_PUSH: f32 = 0.25;

/// Share of the pace left when every leg is broken.
pub const LAME: f32 = 0.3;

/// Radians the collapse starts leaning at, and its first speed in radians per second.
pub const LEAN: (f32, f32) = (0.12, 0.3);

/// Share of its speed a falling body keeps when it hits the ground.
pub const BOUNCE: f32 = 0.25;

/// Energy in joules, stiffness in gigapascals and mass in kilograms of the flint knife that cuts a
/// part from a carcass, for the sound of the cut.
pub const CARVE: (f32, f32, f32) = (6.0, 30.0, 0.3);

/// Metres from the eyes within which a part of a carcass is cut or a spear pulled.
pub const CUT_RANGE: f32 = 3.5;

/// Metres past the size of a part within which the line of sight cuts it.
pub const CUT_SLACK: f32 = 0.25;

/// How far the hips drop in the wind-up of an attack of full commitment, as a share of the hip height.
pub const CROUCH: f32 = 0.25;

/// Metres of a body length that the weight moves back in the wind-up of an attack of full commitment,
/// and forward again as it is thrown.
pub const WEIGHT: f32 = 0.18;

/// Radians a rearing body pitches nose up in the wind-up of a trample, and of a downward swipe.
pub const REAR: [f32; 2] = [0.6, 0.3];

/// Radians the head end drops in the wind-up of a charge and of a lunge, nose down.
pub const DUCK: [f32; 2] = [0.15, 0.1];

/// Radians a body turns its flank to the target in the wind-up of a tail sweep, and swings its hips
/// back through in the blow.
pub const FLANK: f32 = 0.5;

/// Radians a body is pitched forward, off balance, at the start of its recovery for a full
/// commitment.
pub const OFF_BALANCE: f32 = 0.2;

/// Commitment of each attack, in the order of [`super::kinds::Kind`]: how much of its body goes into
/// it, from 0 to 1. A charge throws the whole weight, a bite only the head.
pub const COMMIT: [f32; 6] = [1.0, 0.3, 0.6, 0.5, 0.4, 0.8];

/// Radians a bite or a lunge draws the neck back about its root in the wind-up, head up and back.
pub const DRAW_BACK: f32 = 0.4;

/// Radians a charge drops the head about the root of the neck, horns forward.
pub const HEAD_DOWN: f32 = 0.35;

/// How high a swipe lifts the forefoot and how far ahead it strikes, as shares of the leg.
pub const PAW: [f32; 2] = [0.45, 0.8];

/// How high a trample lifts the forefeet and how far ahead it stamps them down, as shares of the leg.
pub const STAMP: [f32; 2] = [0.5, 0.25];

/// Radians a tail sweep cocks the tail to one side in the wind-up and sweeps it through to the other.
pub const LASH: f32 = 0.45;

/// Body lengths from the boss the wave of a seismic slam runs before it dies.
pub const WAVE_REACH: f32 = 1.35;

/// Metres per second the wave of a seismic slam runs over the ground.
pub const WAVE_SPEED: f32 = 14.0;

/// Metres from the crest of the wave to each of its two feet on the ground.
pub const WAVE_WIDTH: f32 = 0.9;

/// Metres the crest of the wave stands over the ground: a robot whose soles are higher is passed
/// under and takes nothing.
pub const WAVE_HIGH: f32 = 0.4;

/// Metres the whole wave is lifted off the ground it lies on, so the two do not flicker.
pub const WAVE_LIFT: f32 = 0.06;

/// Segments around the ring of the wave: each of its vertices is laid on the ground under it.
pub const WAVE_SIDES: usize = 96;

/// Energy in joules and momentum in kilogram metres per second of the wave of a seismic slam.
pub const SLAM: (f32, f32) = (420.0, 320.0);

/// Energy in joules and momentum in kilogram metres per second of the body of a charging boss.
pub const RAM: (f32, f32) = (520.0, 420.0);

/// Share of its top speed a boss charges at, seconds the charge runs, and seconds it stands open
/// after it.
pub const RAMPAGE: (f32, f32, f32) = (1.45, 1.5, 1.4);

/// Seconds a boss stays in its slam and in its barrage after the wave or the bolts left it.
pub const AFTER: f32 = 0.5;

/// Radius in metres of a bolt of a barrage, metres per second it flies along the ground, and seconds
/// it lives when it meets nothing.
pub const BOLT: (f32, f32, f32) = (0.32, 24.0, 6.0);

/// Radians between two bolts of one barrage.
pub const BOLT_FAN: f32 = 0.16;

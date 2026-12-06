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

/// Seconds a charge or a trample runs at least.
pub const DASH: f32 = 0.6;

/// Times the seconds a dash takes at top speed to the robot that it runs at most: the walk brakes it
/// over its last metres and the robot may step back.
pub const RUN_SLACK: f32 = 1.5;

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

/// Metres of air between a forefoot and the robot under which a stomp lands: a foot coming down falls
/// farther than [`CONTACT`] between two frames, and a stomp checked to a hand passed through the robot.
pub const TREAD: f32 = 0.5;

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

/// Longest push in body lengths of a body that was hit: every part moves by it, so none leaves its socket.
pub const FLINCH_PUSH: f32 = 0.25;

/// Share of the energy of a blow that moves the body it struck, unitless: the rest bends and breaks
/// tissue.
pub const KNOCK_SHARE: f32 = 0.3;

/// Seconds a blow pushes the body it struck before the flinch springs it back.
pub const KNOCK_TIME: f32 = 0.12;

/// Share of the pace left when every leg is broken.
pub const LAME: f32 = 0.3;

/// Energy in joules, stiffness in gigapascals and mass in kilograms of the flint knife that cuts a
/// part from a carcass, for the sound of the cut.
pub const CARVE: (f32, f32, f32) = (6.0, 30.0, 0.3);

/// Metres from the eyes within which a part of a carcass is cut or a spear pulled.
pub const CUT_RANGE: f32 = 3.5;

/// Metres past the size of a part within which the line of sight cuts it.
pub const CUT_SLACK: f32 = 0.25;

/// How far the hips drop in the wind-up of an attack of full commitment, as a share of the hip height.
pub const CROUCH: f32 = 0.28;

/// Metres of a body length that the weight moves back in the wind-up of an attack of full commitment,
/// and forward again as it is thrown.
pub const WEIGHT: f32 = 0.21;

/// Radians a rearing body pitches nose up in the wind-up of a trample, and of a downward swipe.
pub const REAR: [f32; 2] = [0.7, 0.45];

/// Radians the head end drops in the wind-up of a charge and of a lunge, nose down.
pub const DUCK: [f32; 2] = [0.2, 0.2];

/// Radians a body turns its flank to the target in the wind-up of a tail sweep, and swings its hips
/// back through in the blow.
pub const FLANK: f32 = 0.75;

/// Radians a body is pitched forward, off balance, at the start of its recovery for a full
/// commitment.
pub const OFF_BALANCE: f32 = 0.32;

/// Commitment of each attack, in the order of [`super::kinds::Kind`]: how much of its body goes into
/// it, from 0 to 1. A charge throws the whole weight, a bite only the head.
pub const COMMIT: [f32; 6] = [1.0, 0.55, 0.75, 0.7, 0.6, 0.9];

/// Radians a bite or a lunge draws the neck back about its root in the wind-up, head up and back.
pub const DRAW_BACK: f32 = 0.7;

/// Radians a charge drops the head about the root of the neck, horns forward.
pub const HEAD_DOWN: f32 = 0.5;

/// How high a swipe lifts the forefoot and how far ahead it strikes, as shares of the leg.
pub const PAW: [f32; 2] = [0.7, 0.9];

/// How high a trample lifts the forefeet and how far ahead it stamps them down, as shares of the leg.
pub const STAMP: [f32; 2] = [0.5, 0.25];

/// Radians the tail lifts in the wind-up of an attack the tail does not make, to balance the body,
/// and the share of it the tail whips down past rest as the blow is thrown.
pub const FLICK: (f32, f32) = (0.55, 0.6);

/// Radians a tail sweep cocks the tail to one side in the wind-up and sweeps it through to the other.
pub const LASH: f32 = 0.7;

/// Body lengths from the forefeet the ring of dust of a stomp runs before it dies.
pub const WAVE_REACH: f32 = 1.35;

/// Metres per second the ring of dust of a stomp runs over the ground.
pub const WAVE_SPEED: f32 = 14.0;

/// Metres from the crest of the ring to each of its two feet on the ground.
pub const WAVE_WIDTH: f32 = 0.9;

/// Metres the crest of the ring stands over the ground: a robot whose soles are higher is passed
/// under and takes nothing.
pub const WAVE_HIGH: f32 = 0.4;

/// Metres the whole ring is lifted off the ground it lies on, so the two do not flicker.
pub const WAVE_LIFT: f32 = 0.06;

/// Segments around the ring: each of its vertices is laid on the ground under it.
pub const WAVE_SIDES: usize = 96;

/// Energy in joules and momentum in kilogram metres per second of the shake of the ground at the
/// forefeet of a stomp. Both fall to [`WAVE_LEFT`] of this where the ring dies.
pub const SLAM: (f32, f32) = (420.0, 320.0);

/// Share of the shake of a stomp left at the far end of its ring, unitless.
pub const WAVE_LEFT: f32 = 0.25;

/// Wind-up and rest of a stomp, in wind-ups of the body: it rears, then stands over its feet.
pub const STOMP: (f32, f32) = (1.2, 1.0);

/// Shortest and longest seconds the reared front of a body takes to come down on its forefeet: a big
/// body drives them down faster than it would fall.
pub const FALL: (f32, f32) = (0.2, 0.55);

/// Wind-up and rest of a charge, in wind-ups of the body: it lowers its head and scrapes, then stands
/// winded.
pub const CHARGE: (f32, f32) = (1.1, 1.2);

/// Body lengths a charge runs, and the shortest and longest seconds it runs.
pub const CHARGE_RUN: (f32, f32, f32) = (5.0, 1.0, 3.0);

/// Metres past its body length within which the largest animal charges.
pub const CHARGE_FAR: f32 = 28.0;

/// Most radians per second a charging body turns, at any speed: under it the turn is the one the
/// grip of its feet allows, [`GRIP`] of the gravity over its speed.
pub const TURN_MOST: f32 = 1.4;

/// Metres per second under which a body that touches the robot in a charge only leans on it.
pub const RAM_SLOW: f32 = 1.0;

/// How high one forefoot lifts and how far it drags back in a scrape, as shares of the leg, and the
/// scrapes in one wind-up of a charge.
pub const SCRAPE: (f32, f32, f32) = (0.12, 0.3, 2.0);

/// Wind-up, throw and rest of a spit, in wind-ups of the body: it draws a breath, throws its head
/// and shuts its mouth.
pub const SPIT: (f32, f32, f32) = (1.0, 0.12, 0.6);

/// Speed a spit leaves the mouth at, as a Froude number: times the square root of the gravity times
/// the body length. At 2.2 it carries 4.8 body lengths over level ground in still air.
pub const SPIT_FROUDE: f32 = 2.2;

/// Share of the range of its spit from within which an animal spits.
pub const SPIT_NEAR: f32 = 0.85;

/// Radius of a glob of spit as a share of the body length, and the least and the most in metres.
pub const GLOB: (f32, f32, f32) = (0.02, 0.1, 0.3);

/// Seconds a glob of spit flies at most.
pub const GLOB_LIFE: f32 = 8.0;

/// Radians between two globs of one spit.
pub const GLOB_FAN: f32 = 0.12;

/// Share of the energy of a glob of spit that harms what it hits: the rest goes into the splash.
pub const SPLASH: f32 = 0.1;

/// Share of its size the chest swells by with the breath drawn for a spit.
pub const SWELL: f32 = 0.08;

/// Flecks thrown up by the forefeet of a stomp, by one stride of a charge and by a glob of spit that
/// lands. With less motion asked, a third of each.
pub const FLECKS: (usize, usize, usize) = (15, 3, 8);

/// Seconds between two strides of a charge that kick up dust.
pub const STRIDE: f32 = 0.25;

/// Radius in metres of a clod of the dust a foot throws up: a clump that reads as a few pixels of the game
/// picture a stride away, not one square pixel.
pub const CLOD: f32 = 0.12;

/// Seconds between two tellings of an attack of the largest animal to the other players while it
/// lasts: a player who joins or comes near sees it within that time.
pub const RETELL: f32 = 1.0;

/// Seconds two tellings of an attack of the largest animal may differ on when it began and still be
/// the same attack: the clocks of two machines are within a second of each other.
pub const SAME: f32 = 1.0;

/// Load in kilograms on a foot from which its footfall raises dust: a tonne.
pub const PUFF_KG: f32 = 1000.0;

/// Reach in metres of the dust of a footfall of [`PUFF_KG`]; it grows as the cube root of the load.
pub const FOOT_REACH: f32 = 0.6;

/// Emissive share of its colour every glob of spit glows with, unitless, a gland or not.
pub const GLOB_GLOW: f32 = 0.6;

/// Reach of the splash of a glob of spit, in radii of the glob.
pub const SPLASH_REACH: f32 = 6.0;

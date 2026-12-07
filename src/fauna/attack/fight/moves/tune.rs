//! Tuning of the moves: the beat of each, the bodies that make them, and the physics their spans
//! follow. Seconds, metres, kilograms, body lengths and shares, each named below.

use super::super::super::tune::{DASH, RECOVER, STRIKE};

/// Each move in the order of its number on the network: its wind-up in wind-ups of the body, its
/// strike in seconds, its recovery in wind-ups of the body, and its blows. The first six are the
/// attacks animals always made, with the beat they always had. A strike of 0 is set by the physics
/// of the body instead (see `super::beat`): the fall of a slam or a rear, the turn of a spin, the
/// flight of a leap, the run of a rush or a dive.
pub const MOVES: [(f32, f32, f32, u8); 16] = [
    (1.0, DASH, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, DASH, RECOVER, 1),
    (0.6, 0.12, 0.9, 1),
    (1.0, 0.16, 1.6, 2),
    (1.3, 0.24, 2.2, 1),
    (1.2, 0.0, 2.0, 1),
    (1.2, 0.0, 1.8, 1),
    (0.8, 0.0, 1.0, 1),
    (1.0, 0.0, 1.6, 1),
    (0.9, 0.24, 0.8, 1),
    (0.8, 0.0, 1.4, 1),
    (0.9, 0.0, 1.5, 1),
];

/// Body length in metres under which an animal with a mouth also snaps: a quick, light nip.
pub const SNAP_LENGTH: f32 = 2.0;

/// Body lengths the middle of a slamming body is raised before it drops flat: about a third of the
/// hip height of a body on legs as high as half its length.
pub const SLAM_RISE: f32 = 0.15;

/// Body lengths the forequarters of a rearing body are raised on its hind legs.
pub const REAR_RISE: f32 = 0.3;

/// Seconds between the two forefeet of a rear: this share of `sqrt(length / gravity)`, the
/// pendulum time of the body, held between the least and the most.
pub const REAR_GAP: (f32, f32, f32) = (0.5, 0.2, 0.35);

/// Least share of the body length its tail must have for a body to spin.
pub const SPIN_TAIL: f32 = 0.5;

/// Angular push of a spin, unitless: its hips turn the body at this times the gravity over the body
/// length, in radians per second squared, half the turn speeding up and half slowing down. A tail as
/// long as the body has the moment of inertia of a rod about its end, `m l² / 3`, and the hind feet
/// grip with the weight over the half width of the hips.
pub const SPIN_PULL: f32 = 6.0;

/// Froude number of the push of a leap off its crouched hind legs: it leaves at the square root of
/// this times the gravity times its body length.
pub const LEAP_FROUDE: f32 = 6.0;

/// Radians over the ground a leap leaves at.
pub const LEAP_ANGLE: f32 = 0.4;

/// Mass in kilograms under which a hunter leaps.
pub const LEAP_KG: f32 = 400.0;

/// Body lengths a leap may land lower than it left, at most: it does not leap down a cliff.
pub const LEAP_DROP: f32 = 0.5;

/// Froude number of the run of a rush: as fast as a gallop.
pub const RUSH_FROUDE: f32 = 3.0;

/// Least and most body lengths ahead a robot is for a rush, which runs the most.
pub const RUSH_RUN: (f32, f32) = (2.0, 4.0);

/// Least legs of a body that rushes on its legs alone.
pub const RUSH_LEGS: usize = 6;

/// Share of its length under which the hips of a body are so low that it rushes.
pub const RUSH_LOW: f32 = 0.3;

/// Froude number of the dive of a flyer: it falls on its prey faster than it flies.
pub const DIVE_FROUDE: f32 = 4.0;

/// Body lengths a dive runs, and from within which a flyer dives.
pub const DIVE_RUN: f32 = 3.0;

/// Share of the push of a toss that goes up instead of away: the horns throw the robot up.
pub const TOSS_LIFT: f32 = 0.8;

/// Body lengths of the short ring of dust a slam sends out past its torso.
pub const SLAM_RING: f32 = 0.6;

/// Radius of the disc each forefoot of a rear strikes, in body lengths.
pub const REAR_DISC: f32 = 0.15;

/// Metres between two reads of the ground along a run, a leap or the ground a blow travels through.
pub const SAMPLE: f32 = 0.25;

/// Metres the ground may rise or fall between two reads [`SAMPLE`] apart before the way ends at a
/// ledge: a slope of 50 degrees.
pub const LEDGE: f32 = 0.3;

/// Times the radius a cave animal roams within at which the walls of its chamber stand: it roams
/// within 0.7 of the half-width of the chamber.
pub const WALL: f32 = 1.4;

/// Striking parts whose rods of the last frame an attack keeps, so a part that moved far between two
/// frames is swept along its way.
pub const TRAIL: usize = 16;

/// Wind-up, roar and rest of a roar of the largest animal, in wind-ups of the body, in seconds and in
/// wind-ups of the body.
pub const ROAR: (f32, f32, f32) = (1.0, 0.6, 0.8);

/// Body lengths from its mouth a roar staggers the robot within, and the half angle in radians of the
/// blast: a full turn, so the roar denies the ground all round the body, and a robot behind it is not
/// safe. Its answer is to run out of its reach or to put a rock between.
pub const ROAR_REACH: (f32, f32) = (1.5, std::f32::consts::PI);

/// Speed in metres per second the blast of a roar gives the robot: a stagger of about half a second
/// against an unbraced stance, no harm.
pub const ROAR_SHOVE: f32 = 2.9;

/// Mass in kilograms over which the largest animal quakes the ground.
pub const QUAKE_KG: f32 = 2000.0;

/// Wind-up and rest of a quake, in wind-ups of the body: it rears higher than for a stomp.
pub const QUAKE: (f32, f32) = (1.4, 1.2);

/// Seconds between the two rings of a quake, and the share of its reach the second starts out at, so
/// it runs over the robot sooner than the first: a player who rolls on the beat of the first is
/// caught by the second.
pub const QUAKE_RINGS: (f32, f32) = (0.4, 0.25);

/// Wind-up and rest of a pounce of the largest animal, in wind-ups of the body.
pub const POUNCE: (f32, f32) = (1.0, 1.2);

/// Body lengths of the radius of the disc a pounce lands on.
pub const POUNCE_DISC: f32 = 0.4;

/// Body lengths within which the largest animal pounces: about the arc of a leap, [`LEAP_FROUDE`]
/// times the sine of twice [`LEAP_ANGLE`].
pub const POUNCE_FAR: f32 = 4.0;

/// How far a feint throws its strike, as a share of the strike pose, and the least seconds the throw
/// takes when the strike of the move is shorter.
pub const FEINT: (f32, f32) = (0.3, 0.12);

/// Wind-ups in one step of the hold of an attack told on the network: a hold goes out in whole steps,
/// 0 to 3 of them.
pub const HOLD_STEP: f32 = 1.0 / 6.0;

//! Steering: the drive an animal's motion gets from its place in the herd, the herd's own way and its
//! mood.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::hold::hold;
use super::mind::stand::{Stand, keep};
use super::motion::{Detail, Drive, Motion};
use super::react::{Act, Mood};
use super::shore::shore;
use super::shove::aside;
use super::tune::{CAVE_PACE, FLEE_SPEED, FLEE_TOP, GUARD, LOOK, PULL, SETTLE};
use crate::life::body::{Body, Locomotion};

/// Where an animal should be and how fast its herd goes, in the animal's frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    /// Its place now.
    pub place: Vec3,
    /// Velocity of its herd in metres per second.
    pub flow: Vec3,
    /// Alarm the herd itself is in, 0 to 1: hunters on a chase, prey hunted.
    pub excite: f32,
}

/// What the motion of an animal needs besides its aim: the planet's gravity, the animal's top speed
/// and the detail it is worth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pace {
    /// Gravity of the planet in metres per second squared.
    pub gravity: f32,
    /// Top speed of the species in metres per second.
    pub top: f32,
    /// Level of detail.
    pub detail: Detail,
    /// Metres from its root within which its attack reaches what it goes for: where it stops closing.
    pub strike: f32,
    /// Height in its frame of the sea surface where it stands, which a body on the ground keeps out of;
    /// minus infinity on a world without a sea.
    pub sea: f32,
    /// Where the local robot stands in its frame, and whether the animal is lighter than it, so that
    /// the robot pushes it aside when it walks into it.
    pub robot: (Vec3, bool),
}

/// Returns the height in metres a flyer or a swarm of `body` cruises at above the ground: swarms
/// hover low over the plants, flyers circle well over the robot's head.
pub fn cruise(body: &Body) -> f32 {
    match body.locomotion {
        Locomotion::Swarm => (0.6 + 2.0 * body.length).clamp(0.5, 2.0),
        _ => (8.0 + 8.0 * body.length).clamp(8.0, 30.0),
    }
}

/// Returns the velocity that keeps `at` on its herd place `aim`, no faster than `top`.
fn follow(at: Vec3, aim: &Aim, top: f32) -> Vec3 {
    let gap = (aim.place - at).with_y(0.0);
    if gap.length() < SETTLE && aim.flow.length() < 0.05 {
        return Vec3::ZERO;
    }
    (aim.flow.with_y(0.0) + gap * PULL).clamp_length_max(top)
}

/// Returns the point a grazing head looks at: the ground a little ahead of the body.
fn graze(motion: &Motion, body: &Body, ground: &dyn Fn(Vec2) -> f32) -> Vec3 {
    let at = motion.root.at;
    let ahead = at + motion.root.turn * Vec3::NEG_Z * (0.8 * body.length.max(0.1));
    ahead.with_y(ground(ahead.xz()))
}

/// Returns the velocity and the look of `motion` for `body` doing what `mood` calls for, `towards`
/// being the velocity that keeps it on its herd place. An animal that stands its ground goes for a
/// threat that comes within [`GUARD`] metres of its strike; one in a fight keeps where its stand says
/// (see [`keep`]), and looks at the place its attack is committed to once it is. Outside, an alert
/// animal creeps and one that stands its ground stands; one `caved` paces its chamber at
/// [`CAVE_PACE`] of its pull, watching the threat, as a robot in a chamber is always near, and one
/// `caved` that closed on the robot with no turn to attack and no way round circles it at
/// [`CAVE_PACE`] of its top speed instead of standing.
fn motive(
    (motion, body): (&Motion, &Body),
    (towards, mood, caved): (Vec3, &Mood, bool),
    pace: &Pace,
    ground: &dyn Fn(Vec2) -> f32,
) -> (Vec3, Option<Vec3>) {
    let at = motion.root.at;
    let gap = (mood.threat - at).with_y(0.0);
    let look = Some(mood.stand.aim.unwrap_or(mood.threat));
    let pacing = towards * [0.0, CAVE_PACE][usize::from(caved)];
    let idle = caved && !mood.stand.turn && mood.stand.side == 0.0;
    let circling = Stand {
        side: CAVE_PACE,
        ..mood.stand
    };
    let stand = [mood.stand, circling][usize::from(idle)];
    match mood.act() {
        Act::Graze if towards.length() < 0.3 => (towards, Some(graze(motion, body, ground))),
        Act::Graze => (towards, None),
        Act::Alert if caved => (pacing, look),
        Act::Alert => (towards * 0.2, look),
        Act::Threaten if gap.length() > pace.strike + GUARD && !mood.stand.chase => (pacing, look),
        Act::Threaten | Act::Approach => (keep(gap, pace, &stand), look),
        Act::Flee => (flight(gap, pace.top), look),
    }
}

/// Returns the velocity of an animal of top speed `top` metres a second fleeing a threat `gap` away:
/// straight away at [`FLEE_SPEED`] of its top speed, never faster than [`FLEE_TOP`], so a running
/// robot can catch it.
pub fn flight(gap: Vec3, top: f32) -> Vec3 {
    -gap.normalize_or(Vec3::NEG_X) * (top * FLEE_SPEED).min(FLEE_TOP)
}

/// Returns the velocity `motion` of `body` wishes towards `aim` in `mood` over `ground`, before its
/// mind and the ground have their say, and the point its head looks at; `caved` for an animal of a
/// cave.
pub fn wish(
    motion: &Motion,
    body: &Body,
    (aim, mood, caved): (&Aim, &Mood, bool),
    pace: &Pace,
    ground: &dyn Fn(Vec2) -> f32,
) -> (Vec3, Option<Vec3>) {
    let towards = follow(motion.root.at, aim, pace.top);
    motive((motion, body), (towards, mood, caved), pace, ground)
}

/// Returns the drive of `motion` for `body` at the `velocity` it settled on, looking at `look`, roused
/// by `excite`: a flyer climbs to its cruise height over the ground under it and [`LOOK`] seconds
/// ahead of it, so it rises before a hill; a walker is held to ground it can walk and to the shore, and
/// pushed aside by the robot.
pub fn finish(
    (motion, body): (&Motion, &Body),
    (velocity, look): (Vec3, Option<Vec3>),
    (pace, excite): (Pace, f32),
    ground: &dyn Fn(Vec2) -> f32,
) -> Drive {
    let at = motion.root.at;
    let climb = match body.locomotion {
        Locomotion::Fly | Locomotion::Swarm => {
            let ahead = ground(at.xz() + velocity.xz() * LOOK);
            ground(at.xz()).max(ahead) + cruise(body) - at.y
        }
        _ => velocity.y,
    };
    let held = hold(velocity.with_y(climb), at, body, ground);
    let kept = shore(held, at, body, ground, pace.sea);
    Drive {
        velocity: aside(kept, at, pace.robot, body),
        look,
        gravity: pace.gravity,
        excite,
        detail: pace.detail,
    }
}

/// Returns the drive of `motion` for `body` towards `aim` in `mood`, over `ground`, as a body with no
/// mind takes it: straight for its wish, held by the ground alone. The tests of the hold and of the
/// pursuit drive a body with it.
#[cfg(test)]
pub fn drive(
    motion: &Motion,
    body: &Body,
    (aim, mood): (&Aim, &Mood),
    pace: Pace,
    ground: &dyn Fn(Vec2) -> f32,
) -> Drive {
    let (velocity, look) = wish(motion, body, (aim, mood, false), &pace, ground);
    let excite = mood.alarm.max(aim.excite);
    finish(
        (motion, body),
        (velocity.with_y(0.0), look),
        (pace, excite),
        ground,
    )
}

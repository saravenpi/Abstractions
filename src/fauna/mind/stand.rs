//! Where an animal in a fight keeps itself: at its strike while it holds its turn to attack, on a
//! ring around the robot while it waits, circling and stepping in to feint, and further off while it
//! backs off after an attack. The turns themselves are shared out by the attacks
//! (`crate::fauna::attack`), which write this on the mood of each animal every frame.

use bevy::math::Vec3;

use super::tune::{BACK_SPEED, CIRCLE_BAND};
use crate::fauna::steer::Pace;
use crate::fauna::tune::{APPROACH_SPEED, BRAKE, RUSH};

/// How an animal in a fight places itself this frame. At rest it is an animal that closes to its
/// strike, as one that hunts alone.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stand {
    /// True while it holds a turn to attack the robot.
    pub turn: bool,
    /// True once it attacked in the turn it holds.
    pub swung: bool,
    /// Metres past its strike it keeps from the robot.
    pub hold: f32,
    /// Share of its top speed it circles the robot at, its sign the way round.
    pub side: f32,
    /// True while it plants its feet: it winds up, strikes or recovers where it stands.
    pub still: bool,
    /// Seconds it still backs off after its last attack.
    pub rest: f32,
    /// Seconds it has waited for a turn, or held the one it has.
    pub wait: f32,
    /// The place in its frame its attack is committed to: it stops tracking the robot late in the
    /// wind-up and strikes there, so a late step aside dodges it. A bite or a lunge still bends it a
    /// little toward the robot through its strike.
    pub aim: Option<Vec3>,
    /// Where the robot stood when the attack committed: the bend of the aim is measured from there.
    pub first: Option<Vec3>,
    /// True for an animal that closes on a robot that backs off instead of only standing its ground:
    /// the largest animal of a planet.
    pub chase: bool,
}

/// Returns the velocity that takes a body going as `pace` allows from a robot `gap` away, flat in its
/// frame, to where `stand` keeps it: a stalking walk while far, a run once within [`RUSH`] metres,
/// slowing by [`BRAKE`] over the last metres so that it stops where it keeps instead of running
/// through the robot. It backs off when it is nearer than it keeps, and circles while it is within
/// [`CIRCLE_BAND`] of there, or all the way in while it holds a turn in a pack, so it closes on a
/// curve. A planted body does not move.
pub fn keep(gap: Vec3, pace: &Pace, stand: &Stand) -> Vec3 {
    if stand.still {
        return Vec3::ZERO;
    }
    let (metres, way) = (gap.length(), gap.normalize_or_zero());
    let goal = pace.strike + stand.hold;
    let radial = if metres > goal {
        let share = if metres < RUSH { 1.0 } else { APPROACH_SPEED };
        (pace.top * share).min(BRAKE * (metres - goal))
    } else if stand.hold > 0.0 {
        -(pace.top * BACK_SPEED).min(BRAKE * (goal - metres))
    } else {
        0.0
    };
    let curve = stand.turn && !stand.chase;
    let near = f32::from(u8::from(metres < goal + CIRCLE_BAND || curve));
    let around = Vec3::new(-way.z, 0.0, way.x) * stand.side * pace.top * near;
    (way * radial + around).clamp_length_max(pace.top)
}

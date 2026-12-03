//! Which bodies make which moves, and which of their parts strike in each. A move needs the attack of
//! its kind and the build it is thrown from: a heavy long torso slams, a heavy body on front legs
//! rears, a long tail spins, a light hunter leaps, horns toss, a low or many-legged body rushes and a
//! flyer dives.

use super::super::super::anatomy::tail;
use super::super::super::kinds::Kind;
use super::super::super::limbs::Broken;
use super::super::super::touch::carries;
use super::Move;
use super::tune::{LEAP_KG, RUSH_LEGS, RUSH_LOW, SNAP_LENGTH, SPIN_TAIL};
use crate::fauna::senses::stance::hunter;
use crate::fauna::senses::tune::ROBOT_KG;
use crate::life::Species;
use crate::life::body::{Body, Locomotion};

/// Returns true when `body`, its parts broken as `broken`, walks on whole legs.
fn walks(body: &Body, broken: Broken) -> bool {
    body.locomotion == Locomotion::Walk && broken.lame(body) == 0.0
}

/// Returns true when `body` is built to rush: it slithers, or walks on [`RUSH_LEGS`] legs or more,
/// or on hips under [`RUSH_LOW`] of its length.
fn low(body: &Body, broken: Broken) -> bool {
    let many = body.legs.len() >= RUSH_LEGS;
    let short = !body.legs.is_empty() && body.height < RUSH_LOW * body.length;
    body.locomotion == Locomotion::Slither || (walks(body, broken) && (many || short))
}

/// Returns true when part `index` of `body` is a bone of one of its legs.
fn leg(body: &Body, index: usize) -> bool {
    let bone = |b: &u8| usize::from(*b) == index;
    body.legs.iter().any(|l| l.bones.iter().any(bone))
}

impl Move {
    /// Returns true when the body of `species`, its parts broken as `broken`, makes the move: it has
    /// the attack of its kind, and the build the move is thrown from. A snap is for bodies under
    /// [`SNAP_LENGTH`], a grab for hunters and the largest animals heavier than a robot, a slam for a
    /// trampler longer than it is tall, a rear for a trampler on front legs, a spin for a tail of
    /// [`SPIN_TAIL`] of the body, a leap for a walking hunter under [`LEAP_KG`], a toss for horns,
    /// a rush for a low or many-legged body and a dive for a flyer.
    pub fn can(self, species: &Species, broken: Broken) -> bool {
        self.kind().can(species, broken) && self.built(species, broken)
    }

    /// Returns true when the body of `species`, its parts broken as `broken`, has the build the move
    /// is thrown from, past the attack of its kind.
    fn built(self, species: &Species, broken: Broken) -> bool {
        let (body, mass) = (&species.body, species.history.mass);
        let hunts = hunter(species.role.guild);
        match self {
            Move::Snap => body.length < SNAP_LENGTH,
            Move::Grab => mass > ROBOT_KG && (species.boss || hunts),
            Move::Slam => body.length > body.height,
            Move::Rear => body.legs.iter().any(|leg| leg.rank == 0),
            Move::Spin => tail(body) >= SPIN_TAIL * body.length,
            Move::Leap => walks(body, broken) && hunts && mass < LEAP_KG,
            Move::Rush => low(body, broken),
            Move::Dive => body.locomotion == Locomotion::Fly,
            _ => true,
        }
    }

    /// Returns true when part `index` of `body` carries the blow of this move: the parts of its kind
    /// (see [`carries`]), but the forefeet alone for a rear, the jaws and the forefeet for a leap,
    /// and the jaws and every foot for a dive.
    pub fn carries(self, body: &Body, index: usize) -> bool {
        let head = carries(Kind::Bite, body, index);
        match self {
            Move::Rear => carries(Kind::Swipe, body, index),
            Move::Leap => head || carries(Kind::Swipe, body, index),
            Move::Dive => head || leg(body, index),
            _ => carries(self.kind(), body, index),
        }
    }
}

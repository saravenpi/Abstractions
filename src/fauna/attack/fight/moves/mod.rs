//! The moves of an animal. Each is an attack of one part of its body, a [`Kind`], with its own beat:
//! the six plain attacks animals always made, a quick snap of the jaws, a rake of two swipes of the
//! claws, a grab that seizes the robot in the jaws and hauls it in, and the moves of bodies built
//! for more: a slam of the whole torso, a rear onto the forefeet, a spin of a long tail, a leap of a
//! light hunter, a toss of the horns, a rush of a low or many-legged body and the dive of a flyer.
//! The bodies that make them ([`body`]), their beats from physics ([`beat`]), where the robot must be
//! ([`place`]) and the ground they need ([`fits`]) each have their own file.

pub mod beat;
pub mod body;
pub mod fits;
pub mod place;
#[cfg(test)]
pub mod rig;
#[cfg(test)]
mod tests_moves;
pub mod tune;

use super::super::kinds::Kind;
use tune::MOVES;

/// One move an animal makes, in the order of its number on the network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Move {
    /// The body brought down on the robot.
    Trample,
    /// The tail swept at what is behind.
    Sweep,
    /// A forelimb swung at the robot.
    Swipe,
    /// The head thrown out on a long neck.
    Lunge,
    /// A bite.
    Bite,
    /// A run at the robot, horns first.
    Charge,
    /// A short, quick bite with little wind-up and little recovery.
    Snap,
    /// Two swipes, the second hard on the first.
    Rake,
    /// A slow bite that seizes the robot and hauls it toward the body.
    Grab,
    /// The torso raised, then dropped flat on the ground beside it.
    Slam,
    /// The forequarters raised on the hind legs, then the forefeet brought down one after the other.
    Rear,
    /// A full turn about the hips, the tail swept round at the height of its tip.
    Spin,
    /// A leap onto the robot, landing with the jaws and the forefeet.
    Leap,
    /// The horns driven under the robot and thrown up.
    Toss,
    /// A fast straight run of a low or many-legged body, head first.
    Rush,
    /// A flyer falling on the robot, head and feet first.
    Dive,
}

impl Move {
    /// The moves in the order of their numbers on the network: the first six are numbered as the
    /// attacks of [`Kind::ORDER`] always were, and the last seven take 9 to 15, under the first
    /// number of the specials of the largest animal.
    pub const CODES: [Move; 16] = [
        Move::Trample,
        Move::Sweep,
        Move::Swipe,
        Move::Lunge,
        Move::Bite,
        Move::Charge,
        Move::Snap,
        Move::Rake,
        Move::Grab,
        Move::Slam,
        Move::Rear,
        Move::Spin,
        Move::Leap,
        Move::Toss,
        Move::Rush,
        Move::Dive,
    ];

    /// Returns the number of the move on the network.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// Returns the move of number `code`, if there is one.
    pub fn of_code(code: u8) -> Option<Self> {
        Self::CODES.get(usize::from(code)).copied()
    }

    /// Returns the plain move of the attack `kind`.
    pub fn plain(kind: Kind) -> Self {
        match kind {
            Kind::Trample => Move::Trample,
            Kind::Sweep => Move::Sweep,
            Kind::Swipe => Move::Swipe,
            Kind::Lunge => Move::Lunge,
            Kind::Bite => Move::Bite,
            Kind::Charge => Move::Charge,
        }
    }

    /// Returns the attack whose part strikes in this move, which sets the share of the mass behind
    /// the blow, the material that strikes and the wound.
    pub fn kind(self) -> Kind {
        match self {
            Move::Trample | Move::Slam | Move::Rear => Kind::Trample,
            Move::Sweep | Move::Spin => Kind::Sweep,
            Move::Swipe | Move::Rake => Kind::Swipe,
            Move::Lunge => Kind::Lunge,
            Move::Bite | Move::Snap | Move::Grab => Kind::Bite,
            Move::Leap | Move::Rush | Move::Dive => Kind::Bite,
            Move::Charge | Move::Toss => Kind::Charge,
        }
    }

    /// Returns true for the moves that throw the whole body: they hit hardest and leave the longest
    /// opening.
    pub fn heavy(self) -> bool {
        use Move::{Charge, Dive, Grab, Leap, Rear, Slam, Trample};
        matches!(self, Trample | Charge | Grab | Slam | Rear | Leap | Dive)
    }

    /// Returns true when the blow pulls the robot toward the animal instead of pushing it away.
    pub fn pulls(self) -> bool {
        self == Move::Grab
    }

    /// Returns true for the moves in which the whole body travels in its strike: a trample, a charge,
    /// a leap, a rush and a dive. The others strike from where the body stands.
    pub fn dashes(self) -> bool {
        use Move::{Charge, Dive, Leap, Rush, Trample};
        matches!(self, Trample | Charge | Leap | Rush | Dive)
    }

    /// Returns the beat of the move from [`MOVES`]: its wind-up in wind-ups of the body, its strike
    /// in seconds, or 0 where the physics of the body sets it, its recovery in wind-ups of the body,
    /// and its blows.
    pub fn beat(self) -> (f32, f32, f32, u8) {
        MOVES[self as usize]
    }
}

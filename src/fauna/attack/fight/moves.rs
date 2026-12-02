//! The moves of an animal. Each is an attack of one part of its body, a [`Kind`], with its own beat:
//! the six plain attacks animals always made, a quick snap of the jaws, a rake of two swipes of the
//! claws, and a grab that seizes the robot in the jaws and hauls it in. The part that strikes and
//! the hit are those of its kind; only the beat and the push differ.

use super::super::kinds::Kind;
use super::super::limbs::Broken;
use super::tune::{MOVES, SNAP_LENGTH};
use crate::fauna::senses::stance::hunter;
use crate::fauna::senses::tune::ROBOT_KG;
use crate::life::Species;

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
}

impl Move {
    /// The moves in the order of their numbers on the network: the first six are numbered as the
    /// attacks of [`Kind::ORDER`] always were.
    pub const CODES: [Move; 9] = [
        Move::Trample,
        Move::Sweep,
        Move::Swipe,
        Move::Lunge,
        Move::Bite,
        Move::Charge,
        Move::Snap,
        Move::Rake,
        Move::Grab,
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

    /// Returns the attack whose part strikes in this move.
    pub fn kind(self) -> Kind {
        match self {
            Move::Trample => Kind::Trample,
            Move::Sweep => Kind::Sweep,
            Move::Swipe | Move::Rake => Kind::Swipe,
            Move::Lunge => Kind::Lunge,
            Move::Bite | Move::Snap | Move::Grab => Kind::Bite,
            Move::Charge => Kind::Charge,
        }
    }

    /// Returns true when the body of `species`, its parts broken as `broken`, makes the move: it has
    /// the attack of its kind, a snap is for bodies under [`SNAP_LENGTH`], and a grab for hunters and
    /// the largest animals heavier than a robot.
    pub fn can(self, species: &Species, broken: Broken) -> bool {
        let base = self.kind().can(species, broken);
        let strong =
            species.history.mass > ROBOT_KG && (species.boss || hunter(species.role.guild));
        match self {
            Move::Snap => base && species.body.length < SNAP_LENGTH,
            Move::Grab => base && strong,
            _ => base,
        }
    }

    /// Returns true for the moves that throw the whole body: they hit hardest and leave the longest
    /// opening.
    pub fn heavy(self) -> bool {
        matches!(self, Move::Trample | Move::Charge | Move::Grab)
    }

    /// Returns true when the blow pulls the robot toward the animal instead of pushing it away.
    pub fn pulls(self) -> bool {
        self == Move::Grab
    }

    /// Returns the beat of the move from [`MOVES`]: its wind-up in wind-ups of the body, its strike
    /// in seconds, its recovery in wind-ups of the body, and its blows.
    pub fn beat(self) -> (f32, f32, f32, u8) {
        MOVES[self as usize]
    }
}

//! The combos of the largest animal of a planet: strings of its attacks, each step picked when its
//! turn comes by where the robot is around the body and what the player does (see
//! `super::brain::score`), never the same move three times running. A whole animal strings one or two
//! steps, a wounded or enraged one two or three, and one near death three or four, the waits between
//! them shorter each time. The last step of a combo keeps its whole rest, the opening a player
//! punishes; every step before it cuts its rest short, so the next one follows hard on it.

use self::BossSpecial::{Charge, Crush, Pounce, Quake, Rift, Stomp};
use super::super::boss_mind::BossSpecial;
use super::super::limbs::Broken;
use super::moves::Move;
use super::tune::{BOSS_MOVES, COMBO};
use crate::life::Species;

/// One step of a combo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    /// One of the attacks only the largest animal makes.
    Special(BossSpecial),
    /// An attack any body like its own makes.
    Move(Move),
}

impl Step {
    /// Returns every step, the specials first.
    pub fn all() -> impl Iterator<Item = Step> + Clone {
        let specials = BossSpecial::ORDER.into_iter().map(Step::Special);
        specials.chain(Move::CODES.into_iter().map(Step::Move))
    }

    /// Returns true for the steps after which the animal rests long: its stomp, its charge, its
    /// quake, its pounce, its crush and its rift.
    pub fn big(self) -> bool {
        matches!(
            self,
            Step::Special(Stomp | Charge | Quake | Pounce | Crush | Rift)
        )
    }

    /// Returns true when the body of `species`, its parts broken as `broken`, makes the step.
    pub fn can(self, species: &Species, broken: Broken) -> bool {
        match self {
            Step::Special(special) => special.can(species, broken),
            Step::Move(mv) => mv.can(species, broken),
        }
    }

    /// Returns the number the move or the special of the step has in a swing.
    pub fn code(self) -> u16 {
        match self {
            Step::Special(special) => BOSS_MOVES + u16::from(special.code()),
            Step::Move(mv) => u16::from(mv.code()),
        }
    }
}

/// Returns how fierce the combos of an animal in `phase` are, `angry` or not: 0 whole, 1 wounded
/// or enraged, 2 near death.
pub fn fury(phase: u8, angry: bool) -> u8 {
    phase.saturating_sub(1).max(u8::from(angry))
}

/// Returns how many steps the combo of an animal of `fury` has, 0 whole, 1 wounded or enraged and 2
/// near death, as `roll` from 0 to 1 falls among the counts [`COMBO`] allows it, and the seconds each
/// step after the first waits.
pub fn chain(fury: u8, roll: f32) -> (u8, f32) {
    let (least, most, gap) = COMBO[usize::from(fury.min(2))];
    let span = most - least;
    let extra = ((roll.clamp(0.0, 1.0) * f32::from(span + 1)) as u8).min(span);
    (least + extra, gap)
}

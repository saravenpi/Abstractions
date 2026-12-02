//! An attack of the largest animal as the other machines of a session are told of it: its number on
//! the network, and how a machine that does not steer the animal starts the same attack at the same
//! moment. The attack then runs here from what was told, so it ends the same way if the machine that
//! started it leaves.

use bevy::prelude::*;

use super::boss_mind::{BossMind, BossSpecial};
use super::tune::RETELL;
use crate::fauna::beast::Beast;
use crate::life::Species;

impl BossSpecial {
    /// The attacks in the order of their numbers on the network.
    pub const ORDER: [Self; 3] = [Self::Stomp, Self::Charge, Self::Spit];

    /// Returns the number of the attack on the network.
    pub fn code(self) -> u8 {
        Self::ORDER.iter().position(|s| *s == self).unwrap_or(0) as u8
    }

    /// Returns the attack of number `code`, if there is one.
    pub fn of_code(code: u8) -> Option<Self> {
        Self::ORDER.get(usize::from(code)).copied()
    }
}

/// An attack the machine that steers the animal told of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossTold {
    /// Which attack.
    pub special: BossSpecial,
    /// Seconds since it began, on the clock all machines share.
    pub late: f32,
    /// Gravity of the planet, in metres per second squared.
    pub gravity: f32,
    /// The robot of another player it goes for, or nothing for the robot of this machine.
    pub foe: Option<Entity>,
    /// The middle of that robot in the frame of the animal.
    pub at: Vec3,
}

/// Starts the attack `told` on `beast` of `species`, `told.late` seconds in, and returns true. It
/// returns false and changes nothing when the animal is already in an attack, which is how a second
/// telling of the same attack is dropped, or when the wind-up and the strike are already over.
pub fn boss_hear(mind: &mut BossMind, beast: &Beast, species: &Species, told: &BossTold) -> bool {
    let beat = told.special.beat(species, told.gravity);
    if mind.active.is_some() || told.late >= beat.wind + beat.strike {
        return false;
    }
    let gap = told.at - beast.motion.root.at;
    mind.begin(
        told.special,
        gap.with_y(0.0).normalize_or(Vec3::NEG_Z),
        beat,
    );
    mind.timer = told.late.max(0.0);
    mind.foe = told.foe;
    mind.echo = RETELL;
    true
}

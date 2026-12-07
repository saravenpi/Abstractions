//! An attack of the largest animal as the other machines of a session are told of it: its number on
//! the network, and how a machine that does not steer the animal starts the same attack at the same
//! moment. The attack then runs here from what was told, so it ends the same way if the machine that
//! started it leaves.

use bevy::prelude::*;

use super::boss_mind::{BossMind, BossSpecial};
use super::tune::{RETELL, SAME};
use crate::fauna::beast::Beast;
use crate::life::Species;

impl BossSpecial {
    /// The attacks in the order of their numbers on the network: 0 to 8, sent as 16 to 24.
    pub const ORDER: [Self; 9] = [
        Self::Stomp,
        Self::Charge,
        Self::Spit,
        Self::Roar,
        Self::Quake,
        Self::Pounce,
        Self::Crush,
        Self::Kick,
        Self::Rift,
    ];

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
    /// True when this machine follows the animal: another machine steers it, and what that machine
    /// tells wins over an attack this machine began while it still thought it steered the animal.
    pub follows: bool,
    /// The share the wind-up takes at the level of the "Combat" setting of this player.
    pub grit: f32,
}

/// Returns true when `mind` is already in the attack `told`: the same one, begun within [`SAME`]
/// seconds of it.
fn same(mind: &BossMind, told: &BossTold) -> bool {
    mind.active == Some(told.special) && (mind.timer - told.late).abs() < SAME
}

/// Starts the attack `told` on `beast` of `species`, `told.late` seconds in, and returns true. It
/// returns false and changes nothing when the wind-up and the strike are already over, or when the
/// animal is already in an attack: the same one told again, or its own while this machine steers
/// it. A machine that follows the animal drops an attack of its own for the one it is told: two
/// machines that both began one before they knew who steers the animal end in the same attack, the
/// one of the machine that steers it, which is the player of the lowest number.
pub fn boss_hear(mind: &mut BossMind, beast: &Beast, species: &Species, told: &BossTold) -> bool {
    let beat = told.special.beat(species, told.gravity).paced(told.grit);
    let kept = mind.active.is_some() && (!told.follows || same(mind, told));
    if kept || told.late >= beat.wind + beat.strike {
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

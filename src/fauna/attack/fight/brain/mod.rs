//! The mind of an animal in a fight. It picks the move that fits where the robot is and what the
//! player does ([`pick`]), tracks the robot through the wind-up and commits late with a light blow
//! and early with a big one, holds a blow at its peak or feints ([`vary`]), grows enraged then tired
//! ([`rage`]), reads the dodges, the heavy blows and the stamina of the player ([`read`]), and keeps
//! to ground it can stand on ([`ground`]). It starts the moves of the animals that take turns
//! ([`open`]); the largest animal strings them into combos. Every move is scored by what it covers
//! ([`shape`], [`score`]) against where the robot is around the body ([`zone`]).

pub mod ground;
pub mod open;
pub mod pick;
pub mod rage;
pub mod read;
pub mod score;
pub mod shape;
pub mod tune;
pub mod vary;
pub mod zone;

use bevy::prelude::*;

use self::rage::Rage;
use self::read::Read;
use self::tune::{BEHIND, EARLY_TWICE, RECENT};
use super::super::boss_mind::BossSpecial;
use super::super::timing::Attacking;
use super::moves::Move;
use super::tune::Dial;

/// What an animal in a fight remembers between its attacks.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Brain {
    /// Its last moves, the latest first.
    pub last: [Option<Move>; RECENT],
    /// True when its last attack held at its peak: the next one does not.
    pub held: bool,
    /// Dodges of the player made while it wound up, before its blow came.
    pub early: u8,
    /// Seconds the robot has stood behind it.
    pub behind: f32,
    /// Its rage.
    pub rage: Rage,
}

impl Brain {
    /// Remembers that it began `mv`, held at its peak when `held`.
    pub fn used(&mut self, mv: Move, held: bool) {
        self.last.rotate_right(1);
        self.last[0] = Some(mv);
        self.held = held;
        if held && self.early >= EARLY_TWICE {
            self.early = 0;
        }
    }

    /// Watches the player over a frame of `dt` seconds: the robot at cosine `cos` off its way, and
    /// what `read` saw, while it winds up when `winding`.
    pub fn watch(&mut self, cos: f32, (read, winding): (&Read, bool), dt: f32) {
        self.behind = if cos < BEHIND { self.behind + dt } else { 0.0 };
        if read.fresh && winding {
            self.early = self.early.saturating_add(1);
        }
    }
}

/// How a move goes, which sets when it stops tracking the robot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// A quick blow of the head or a limb: it tracks late.
    Light,
    /// A run at the robot: it commits to its line well before.
    Run,
    /// A big move of the whole body or the tail: it commits early, its tell long.
    Big,
}

/// Where around the body a move strikes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cover {
    /// Ahead of the body.
    Front,
    /// Behind it.
    Behind,
    /// All around it.
    Around,
}

/// Returns how the move `mv` goes.
pub fn class(mv: Move) -> Class {
    match mv {
        Move::Bite | Move::Snap | Move::Lunge | Move::Swipe | Move::Rake | Move::Grab => {
            Class::Light
        }
        Move::Charge | Move::Trample | Move::Rush | Move::Toss | Move::Dive => Class::Run,
        Move::Sweep | Move::Slam | Move::Rear | Move::Spin | Move::Leap => Class::Big,
    }
}

/// Returns where around the body the move `mv` strikes.
pub fn cover(mv: Move) -> Cover {
    match mv {
        Move::Sweep => Cover::Behind,
        Move::Spin | Move::Slam => Cover::Around,
        _ => Cover::Front,
    }
}

/// Returns how a special of the largest animal goes: a spit, a roar and a kick are thrown like a
/// light blow, a charge runs, and a stomp, a quake, a pounce, a crush and a rift throw the whole body.
pub fn special(special: BossSpecial) -> Class {
    match special {
        BossSpecial::Spit | BossSpecial::Roar | BossSpecial::Kick => Class::Light,
        BossSpecial::Charge => Class::Run,
        BossSpecial::Stomp | BossSpecial::Quake | BossSpecial::Pounce => Class::Big,
        BossSpecial::Crush | BossSpecial::Rift => Class::Big,
    }
}

/// Returns the radians a move may still turn after it committed at `dial`: a bite and a lunge
/// follow the robot a little through their strike, nothing else does.
pub fn bend(mv: Move, dial: &Dial) -> f32 {
    match mv {
        Move::Bite | Move::Snap | Move::Lunge => dial.bend,
        _ => 0.0,
    }
}

/// Returns true once `t` seconds into a wind-up of `wind` seconds a move of `class` is committed at
/// `dial`.
pub fn late(class: Class, (t, wind): (f32, f32), dial: &Dial) -> bool {
    t >= dial.commit[class as usize] * wind
}

/// Returns true once `attack` stopped tracking the robot at `dial`: past the share of its wind-up and
/// its hold its class commits at.
pub fn committed(attack: &Attacking, dial: &Dial) -> bool {
    late(class(attack.mv), (attack.t, attack.thrown()), dial)
}

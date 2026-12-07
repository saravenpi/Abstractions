//! What each move and each special covers, as data: the zones around the body it strikes (see
//! `super::zone`), the band of distance it strikes in, how much of it a jump and a roll aside each
//! avoid, and how much the animal likes it. The pick of a move scores on this alone, so a new move
//! slots in by adding its row. Whether a move really reaches the robot now is still told by the body
//! (`Move::fits`, `Move::room`, `super::super::super::boss_foe::reaches`).

use super::super::combo::Step;
use super::super::moves::Move;
use super::zone::Zone;

/// The front.
const F: u8 = Zone::Front.bit();
/// The flanks.
const S: u8 = Zone::Side.bit();
/// Behind.
const B: u8 = Zone::Behind.bit();
/// Under the belly and between the legs.
const U: u8 = Zone::Under.bit();
/// On the back.
const T: u8 = Zone::Back.bit();
/// Every zone on the ground.
const GROUND: u8 = F | S | B | U;

/// What one move covers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// The zones it strikes, one bit each.
    pub zones: u8,
    /// Least and most body lengths from the root it strikes at.
    pub reach: (f32, f32),
    /// Share of it a jump avoids, from 0 to 1.
    pub jump: f32,
    /// Share of it a roll aside avoids, from 0 to 1.
    pub roll: f32,
    /// How much the animal likes it, before what the fight asks.
    pub weight: f32,
}

impl Shape {
    /// Returns true when it strikes a robot in `zone`.
    pub fn covers(&self, zone: Zone) -> bool {
        self.zones & zone.bit() != 0
    }

    /// Returns true when it strikes a robot `dist` metres off a body `length` metres long.
    pub fn spans(&self, dist: f32, length: f32) -> bool {
        let lengths = dist / length.max(1e-3);
        lengths >= self.reach.0 && lengths <= self.reach.1
    }
}

/// Returns the shape of `zones`, `reach`, the `dodge` a jump and a roll make of it, and `weight`.
const fn shape(zones: u8, reach: (f32, f32), dodge: (f32, f32), weight: f32) -> Shape {
    Shape {
        zones,
        reach,
        jump: dodge.0,
        roll: dodge.1,
        weight,
    }
}

/// The shape of each special in the order of `BossSpecial::ORDER`, its answer as in the kit (see
/// `super::super::super::kit::tune::SPECIALS`): the stomp sends two rings all round, which two jumps
/// clear; the charge, the pounce and the rift go ahead; the spit lands where the robot goes, ahead or
/// aside; the roar staggers all round, a rider too; the wall of the quake clears no jump; the crush
/// covers what is under the belly and the kick what stands by the legs and behind.
const SPECIALS: [Shape; 9] = [
    shape(GROUND, (0.0, 1.35), (0.7, 0.3), 1.0),
    shape(F, (1.0, 4.0), (0.2, 0.8), 1.0),
    shape(F | S, (1.0, 4.5), (0.2, 0.5), 0.9),
    shape(GROUND | T, (0.0, 1.5), (0.0, 0.3), 0.5),
    shape(GROUND, (0.0, 1.35), (0.0, 0.4), 0.9),
    shape(F, (1.0, 4.0), (0.1, 0.6), 0.9),
    shape(U, (0.0, 0.6), (0.0, 0.6), 0.9),
    shape(S | B, (0.3, 1.0), (0.0, 0.5), 1.0),
    shape(F, (1.5, 6.0), (0.0, 0.9), 0.7),
];

/// The shape of each move in the order of [`Move::CODES`]. A trample and a rear come down on what is
/// under the body, a slam on every side, and both buck off what rides it (see the buck of the attack
/// area); a spin sweeps round at the height of the tail; a leap lands where the robot runs, so a roll
/// aside clears less of it; and the low blows of the head and claws go ahead.
const MOVES: [Shape; 16] = [
    shape(F | U, (0.0, 0.8), (0.1, 0.6), 1.0),
    shape(S | B, (0.3, 1.0), (0.6, 0.4), 1.0),
    shape(F | S, (0.2, 0.7), (0.3, 0.6), 1.0),
    shape(F, (0.3, 1.0), (0.2, 0.7), 1.0),
    shape(F, (0.3, 0.8), (0.2, 0.6), 1.0),
    shape(F, (1.0, 4.0), (0.2, 0.8), 1.0),
    shape(F, (0.2, 0.6), (0.2, 0.5), 0.8),
    shape(F | S, (0.2, 0.7), (0.3, 0.4), 1.0),
    shape(F, (0.3, 0.8), (0.1, 0.6), 0.9),
    shape(GROUND | T, (0.0, 0.9), (0.0, 0.5), 1.0),
    shape(F | U | T, (0.0, 0.7), (0.0, 0.6), 1.0),
    shape(F | S | B, (0.0, 1.0), (0.7, 0.2), 1.0),
    shape(F, (0.8, 3.0), (0.1, 0.4), 1.0),
    shape(F, (0.2, 0.7), (0.3, 0.6), 0.9),
    shape(F, (2.0, 4.0), (0.4, 0.7), 1.0),
    shape(F | S, (0.0, 3.0), (0.1, 0.6), 1.0),
];

impl Step {
    /// Returns what the step covers.
    pub fn shape(self) -> Shape {
        match self {
            Step::Special(special) => SPECIALS[usize::from(special.code())],
            Step::Move(mv) => MOVES[usize::from(mv.code())],
        }
    }
}

/// Returns what the move `mv` covers.
pub fn of(mv: Move) -> Shape {
    Step::Move(mv).shape()
}

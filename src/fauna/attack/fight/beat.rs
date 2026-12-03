//! The phases of an attack as the others are told of them, the second blow of a move of two, and
//! the wind-up of an attack of the largest animal at the level of the "Combat" setting.

use bevy::prelude::*;

use super::super::boss_special::Beat;
use super::super::timing::Attacking;
use super::super::tune::FOLLOW;
use super::tune::{CHAIN, WIND_FLOOR};
use crate::combat::{Phase, Swing};

impl Beat {
    /// Returns the beat with its wind-up stretched by `grit`, never under [`WIND_FLOOR`].
    pub fn paced(self, grit: f32) -> Self {
        Self {
            wind: (self.wind * grit).max(WIND_FLOOR),
            ..self
        }
    }
}

impl Attacking {
    /// Returns the phase of the attack: the wind-up and any hold at its peak, the blow while it can
    /// land, then the recovery.
    pub fn phase(&self) -> Phase {
        if self.t < self.thrown() {
            Phase::Windup
        } else if self.lands() {
            Phase::Active
        } else {
            Phase::Recover
        }
    }

    /// Starts the next blow of a move of several once this one can land no more, and returns true:
    /// it winds up for [`CHAIN`] of the first wind-up, from where the blow left the striking part, and
    /// holds no more.
    pub fn chain(&mut self) -> bool {
        let done = self.t >= self.thrown() + self.active + FOLLOW;
        if self.left == 0 || !done {
            return false;
        }
        self.t -= self.thrown() + self.active + FOLLOW;
        self.hold = 0.0;
        self.left -= 1;
        self.carry = 1.0;
        self.wind = (CHAIN * self.wind).max(WIND_FLOOR);
        self.struck = false;
        true
    }

    /// Returns the swing of the animal `by` when the attack entered a phase it has not told yet, and
    /// marks it told.
    pub fn told(&mut self, by: Entity) -> Option<Swing> {
        let phase = self.phase();
        if self.said == Some(phase) {
            return None;
        }
        self.said = Some(phase);
        Some(Swing {
            by,
            move_id: u16::from(self.mv.code()),
            phase,
            heavy: self.mv.heavy(),
            parryable: true,
        })
    }
}

//! The beat of one attack: a wind-up that grows with the size of the body, the blow, and a recovery
//! longer than the wind-up, each stretched or cut by the move (see `super::fight::moves`). The same
//! Froude scaling as the gaits. A move of two blows winds up again from where the first left it.

use bevy::prelude::*;

use super::fight::moves::Move;
use super::fight::tune::{ACTIVE_FLOOR, BOSS_WIND, RECOVER_FLOOR, WIND_FLOOR};
use super::kinds::Kind;
use super::tune::{FOLLOW, WIND_BASE, WIND_FROUDE};
use crate::combat::Phase;

/// The attack an animal is making now.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Attacking {
    /// Which attack: the part that strikes.
    pub kind: Kind,
    /// Which move, which sets the beat.
    pub mv: Move,
    /// Seconds since the blow under way started its wind-up.
    pub t: f32,
    /// Seconds of its wind-up.
    pub wind: f32,
    /// Seconds the blow takes to arrive.
    pub active: f32,
    /// Seconds of its recovery.
    pub recover: f32,
    /// True once the blow has landed or missed.
    pub struck: bool,
    /// Blows still to come after this one.
    pub left: u8,
    /// How far out the last blow left the striking part when this wind-up began, 0 to 1: it is drawn
    /// back from there.
    pub carry: f32,
    /// The phase last told to the others, so each is told once.
    pub said: Option<Phase>,
}

/// Returns the seconds of wind-up of a body `length` metres long under `gravity` metres per second
/// squared: 0.38 s at 0.1 m, 0.68 s at 1 m and 1.1 s at 4 m under 22 m/s².
pub fn wind(length: f32, gravity: f32) -> f32 {
    WIND_BASE + WIND_FROUDE * (length.max(0.0) / gravity.max(1e-3)).sqrt()
}

impl Attacking {
    /// Returns the plain attack of `kind` that just began on a body `length` metres long under
    /// `gravity`, at the Normal level of the "Combat" setting.
    pub fn begin(kind: Kind, length: f32, gravity: f32) -> Self {
        Self::of(Move::plain(kind), (length, false), (gravity, 1.0))
    }

    /// Returns the move `mv` that just began on a body `length` metres long, the largest animal of
    /// its planet when `boss`, under `gravity`, its wind-up stretched by `grit`. The wind-up of the
    /// body times the share of the move is held within [`BOSS_WIND`] for the largest animal, and no
    /// span is shorter than its floor.
    pub fn of(mv: Move, (length, boss): (f32, bool), (gravity, grit): (f32, f32)) -> Self {
        let (winds, active, recovers, blows) = mv.beat();
        let body = wind(length, gravity);
        let held = |s: f32| {
            if boss {
                s.clamp(BOSS_WIND.0, BOSS_WIND.1)
            } else {
                s
            }
        };
        Self {
            kind: mv.kind(),
            mv,
            t: 0.0,
            wind: (held(winds * body) * grit).max(WIND_FLOOR),
            active: active.max(ACTIVE_FLOOR),
            recover: (recovers * held(body)).max(RECOVER_FLOOR),
            struck: false,
            left: blows.saturating_sub(1),
            carry: 0.0,
            said: None,
        }
    }

    /// Returns the seconds the blow itself takes.
    pub fn blow(&self) -> f32 {
        self.active
    }

    /// Returns true while the blow is on its way.
    pub fn striking(&self) -> bool {
        self.t >= self.wind && self.t < self.wind + self.active
    }

    /// Returns true while the blow can land: as it is on its way and for [`FOLLOW`] seconds after.
    pub fn lands(&self) -> bool {
        self.t >= self.wind && self.t < self.wind + self.active + FOLLOW
    }

    /// Returns true once the last blow's recovery is over.
    pub fn over(&self) -> bool {
        self.left == 0 && self.t >= self.wind + self.active + self.recover
    }

    /// Returns how far the attack is thrown, from -1 (drawn all the way back) through 0 (rest) to 1
    /// (all the way out), the pose telegraphs follow.
    pub fn swing(&self) -> f32 {
        let (wind, blow) = (self.wind.max(1e-3), self.active);
        let out = self.t - wind;
        if self.t < wind {
            self.carry * (1.0 - self.t / wind) - self.t / wind
        } else if out < blow {
            -1.0 + 2.0 * out / blow
        } else {
            (1.0 - (out - blow) / self.recover.max(1e-3)).max(0.0)
        }
    }
}

//! The beat of one attack: a wind-up that grows with the size of the body, the blow, and a recovery
//! longer than the wind-up, each stretched or cut by the move (see `super::fight::moves`), and set by
//! physics where the body throws itself (see `super::fight::moves::beat`). The same Froude scaling as
//! the gaits. A move of two blows winds up again from where the first left it. An attack may hold at
//! the peak of its wind-up before it strikes: the strike starts at `wind + hold` and the attack ends at
//! `wind + hold + active + recover`. A feint holds, throws a share of its strike and never strikes.

use bevy::prelude::*;

use super::fight::moves::Move;
use super::fight::moves::tune::FEINT;
use super::fight::tune::{ACTIVE_FLOOR, BOSS_WIND, RECOVER_FLOOR, WIND_FLOOR};
use super::kinds::Kind;
use super::trail::Trail;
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
    /// Seconds held at the peak of the wind-up before the blow: a delayed attack.
    pub hold: f32,
    /// True for a feint: the wind-up and the hold, then the recovery, with no blow.
    pub feint: bool,
    /// The striking parts as they were drawn last frame, so a fast blow is swept along its way.
    pub trail: Trail,
    /// Where the robot was in the frame of the animal last frame, if it was seen.
    pub was: Option<Vec3>,
    /// The way the robot moves over the ground in the frame of the animal, metres per second, eased.
    pub drift: Vec3,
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
    /// body times the share of the move, at least the rise its body makes, is held within
    /// [`BOSS_WIND`] for the largest animal; the strike is the one physics sets where it does; no
    /// span is shorter than its floor.
    pub fn of(mv: Move, (length, boss): (f32, bool), (gravity, grit): (f32, f32)) -> Self {
        let (winds, active, recovers, blows) = mv.beat();
        let body = wind(length, gravity);
        let (least, strike) = mv.spans(length, gravity);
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
            wind: (held((winds * body).max(least)) * grit).max(WIND_FLOOR),
            active: strike.unwrap_or(active).max(ACTIVE_FLOOR),
            recover: (recovers * held(body)).max(RECOVER_FLOOR),
            struck: false,
            left: blows.saturating_sub(1),
            carry: 0.0,
            said: None,
            hold: 0.0,
            feint: false,
            trail: Trail::default(),
            was: None,
            drift: Vec3::ZERO,
        }
    }

    /// Returns the seconds the blow itself takes.
    pub fn blow(&self) -> f32 {
        self.active
    }

    /// Returns true while the blow is on its way. A feint never throws one.
    pub fn striking(&self) -> bool {
        let out = self.t - self.thrown();
        !self.feint && out >= 0.0 && out < self.active
    }

    /// Returns true while the blow can land: as it is on its way and for [`FOLLOW`] seconds after.
    pub fn lands(&self) -> bool {
        let out = self.t - self.thrown();
        !self.feint && out >= 0.0 && out < self.active + FOLLOW
    }

    /// Returns true once the last blow's recovery is over: at `wind + hold + active + recover`, the
    /// strike of a feint lasting at least the [`FEINT`] throw.
    pub fn over(&self) -> bool {
        self.left == 0 && self.t >= self.thrown() + self.throw() + self.recover
    }

    /// Returns how far the attack is thrown, from -1 (drawn all the way back) through 0 (rest) to 1
    /// (all the way out), the pose telegraphs follow: drawn back over the wind-up, held there through
    /// the hold, thrown out by the blow and back to rest over the recovery. A feint throws only
    /// [`FEINT`] of the way out, never to the strike pose, and goes back to rest from there.
    pub fn swing(&self) -> f32 {
        let (wind, blow) = (self.wind.max(1e-3), self.throw());
        let out = self.t - self.thrown();
        let reach = if self.feint { 2.0 * FEINT.0 - 1.0 } else { 1.0 };
        let back = |from: f32| (from / self.recover.max(1e-3)).min(1.0);
        if self.t < wind {
            self.carry * (1.0 - self.t / wind) - self.t / wind
        } else if out < 0.0 {
            -1.0
        } else if out < blow {
            -1.0 + (reach + 1.0) * out / blow.max(1e-3)
        } else {
            reach * (1.0 - back(out - blow))
        }
    }
}

//! The kit of every move, as the brain picks from it: where each reaches from the body, how far it
//! strikes under the belly, how long before it is made again, how long it telegraphs, the one answer a
//! player gets out of it with, and what the body does after it lands. One table each for the moves of
//! every animal and for the attacks of the largest animal ([`tune`]), so no two moves are beaten by the
//! same input. The jump of the robot, which several moves are shaped against, is read from its physics.

mod jump;
pub mod tune;

pub use jump::{airborne, apex};

use bevy::math::Vec3;

use super::boss_mind::BossSpecial;
use super::fight::moves::Move;
use super::fight::tune::{DRIFT, RUN_MOST};
use super::timing::Attacking;
use crate::life::Species;

/// The one way a player gets out of a move. Each move of a body that has several asks for another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Answer {
    /// Jump as it passes under the robot: a low sweep, a ring of dust, a tail at the ankles.
    Jump,
    /// Step across its line late: a charge, a lunge on a line, a spike line, a led throw.
    Sidestep,
    /// Step back out of a short reach, or against the way it led: a bite, a swipe, a leap.
    Backstep,
    /// Leave the area it covers: a crush, a slam, a roar.
    RunOut,
    /// Close in under the body or the neck, where it does not reach: a kick, a lunge, a quake wall.
    GetUnder,
    /// Put a rock or a trunk between: a volley of spit stops on it.
    BreakSight,
}

/// Where a move reaches from the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Range {
    /// Under the body itself.
    Under,
    /// Within a body length of it.
    Close,
    /// A few body lengths off: a run or a leap.
    Mid,
    /// Far off: thrown or sent along the ground.
    Far,
}

/// What the body does once its blow landed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Then {
    /// It stands where it struck through its recovery.
    Stand,
    /// It backs off at once, out of reach: hit and run.
    Retreat,
    /// The blow takes the robot off its feet: it trips it or bowls it over and pins it.
    Fell,
}

/// The kit data of one move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gauge {
    /// Where it reaches from the body.
    pub range: Range,
    /// Least and most body lengths from the root along the ground at which it is made.
    pub band: (f32, f32),
    /// Body lengths from the root it strikes on the ground under the body; 0 where the ground under the
    /// body is safe from it.
    pub under: f32,
    /// Seconds before the same animal makes it again.
    pub cooldown: f32,
    /// The one answer that gets a player out of it.
    pub answer: Answer,
    /// What the body does once it landed.
    pub then: Then,
}

impl BossSpecial {
    /// Returns the kit data of the attack (see [`tune::SPECIALS`]).
    pub fn gauge(self) -> Gauge {
        tune::SPECIALS[usize::from(self.code())]
    }

    /// Returns the seconds the attack telegraphs before it can harm, by a body of `species` under
    /// `gravity` at the Normal level of the "Combat" setting: its wind-up.
    pub fn telegraph(self, species: &Species, gravity: f32) -> f32 {
        self.beat(species, gravity).wind
    }
}

impl Move {
    /// Returns the kit data of the move (see [`tune::MOVES_KIT`]).
    pub fn gauge(self) -> Gauge {
        tune::MOVES_KIT[usize::from(self.code())]
    }

    /// Returns the seconds the move telegraphs before it can harm, by a body `length` metres long, the
    /// largest animal of its planet when `boss`, under `gravity` at the Normal level of the "Combat"
    /// setting: its wind-up, with no hold.
    pub fn telegraph(self, (length, boss): (f32, bool), gravity: f32) -> f32 {
        Attacking::of(self, (length, boss), (gravity, 1.0)).wind
    }
}

impl Attacking {
    /// Keeps the way the robot at `at` in the frame of the animal moves, over a frame of `dt` seconds,
    /// no faster than [`RUN_MOST`], eased as the boss eases it: a leap leads it by its flight.
    pub fn watch(&mut self, at: Vec3, dt: f32) {
        if let Some(seen) = self.was.filter(|_| dt > 0.0) {
            let speed = ((at - seen) / dt).with_y(0.0).clamp_length_max(RUN_MOST);
            self.drift += (speed - self.drift) * (DRIFT * dt).min(1.0);
        }
        self.was = Some(at);
    }

    /// Returns where the robot at `at` will be when the blow under way arrives, by the way it moves:
    /// the place a leap aims at, so it lands where the robot runs to.
    pub fn led(&self, at: Vec3) -> Vec3 {
        at + self.drift * ((self.thrown() - self.t).max(0.0) + self.active)
    }

    /// Returns true while the body backs off after its blow landed: through the recovery of the last
    /// blow of a move that hits and runs (see [`Then::Retreat`]).
    pub fn backs(&self) -> bool {
        let after = self.t >= self.thrown() + self.active;
        self.struck && after && self.left == 0 && self.mv.gauge().then == Then::Retreat
    }
}

//! Where the largest animal is in its combos, the way it has seen the robot move, which it aims the
//! later steps of a combo along, and its mind: its rage, whether its last blow held, and what the
//! level of the "Combat" setting asks of it.

use bevy::math::Vec3;

use super::brain::rage::Rage;
use super::combo::{COMBOS, Step};
use super::tune::{DIALS, DRIFT, Dial, RUN_MOST};

/// Where the largest animal is in its combos, and the way it has seen the robot move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    /// The combo it is in, while a step of it is still to come.
    pub combo: Option<u8>,
    /// The step of that combo that comes next.
    pub step: u8,
    /// The last combo it made, which it does not make again next when another fits.
    pub last: Option<u8>,
    /// Seconds the next step has waited for the robot to come within its reach.
    pub wait: f32,
    /// Where the robot stood at the last frame, in the frame of the animal.
    pub seen: Option<Vec3>,
    /// The way the robot moves along the ground, in metres per second, kept smooth.
    pub drift: Vec3,
    /// Its rage.
    pub rage: Rage,
    /// True when its last move held at its peak: the next one does not.
    pub held: bool,
    /// What the level of the "Combat" setting asks of it, as it last read it.
    pub dial: Dial,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            combo: None,
            step: 0,
            last: None,
            wait: 0.0,
            seen: None,
            drift: Vec3::ZERO,
            rage: Rage::default(),
            held: false,
            dial: DIALS[1],
        }
    }
}

impl Plan {
    /// Returns the step that comes next, and the seconds it waits after the one before.
    pub fn next(&self) -> Option<(Step, f32)> {
        let combo = COMBOS.get(usize::from(self.combo?))?;
        combo.steps.get(usize::from(self.step)).copied().flatten()
    }

    /// Starts the combo of number `combo` at its first step.
    pub fn start(&mut self, combo: u8) {
        (self.combo, self.step, self.wait) = (Some(combo), 0, 0.0);
    }

    /// Goes on to the step after the one that just started, and ends the combo after its last.
    pub fn advance(&mut self) {
        (self.step, self.wait) = (self.step + 1, 0.0);
        if self.next().is_none() {
            self.end();
        }
    }

    /// Ends the combo it is in.
    pub fn end(&mut self) {
        self.last = self.combo.or(self.last);
        (self.combo, self.step, self.wait) = (None, 0, 0.0);
    }

    /// Keeps the way the robot at `at` in the frame of the animal moves, over a frame of `dt` seconds,
    /// no faster than [`RUN_MOST`].
    pub fn watch(&mut self, at: Vec3, dt: f32) {
        if let Some(seen) = self.seen.filter(|_| dt > 0.0) {
            let speed = ((at - seen) / dt).with_y(0.0).clamp_length_max(RUN_MOST);
            self.drift += (speed - self.drift) * (DRIFT * dt).min(1.0);
        }
        self.seen = Some(at);
    }
}

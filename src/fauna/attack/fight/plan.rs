//! Where the largest animal is in its combos, the steps it made last, where the robot is around its
//! body, the way it has seen the robot move, which it aims the later steps of a combo along, and its
//! mind: its rage, whether its last blow held, and what the level of the "Combat" setting asks of it.

use bevy::math::Vec3;

use super::brain::rage::Rage;
use super::brain::tune::RECENT;
use super::brain::zone::Zone;
use super::combo::Step;
use super::tune::{DIALS, DRIFT, Dial, RUN_MOST};

/// Where the largest animal is in its combos, and the way it has seen the robot move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    /// Steps of the combo under way still to come; none between two combos.
    pub chain: u8,
    /// Seconds each later step of the combo waits after the one before.
    pub gap: f32,
    /// Its last steps, the latest first: it never makes one a third time running.
    pub recent: [Option<Step>; RECENT],
    /// Where the robot is around its body.
    pub zone: Zone,
    /// True while no step it has reaches the robot: it moves its body to bring one to bear.
    pub stuck: bool,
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
            chain: 0,
            gap: 0.0,
            recent: [None; RECENT],
            zone: Zone::Front,
            stuck: false,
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
    /// Returns the seconds the next step of the combo waits after the one before, while one is to
    /// come.
    pub fn next(&self) -> Option<f32> {
        (self.chain > 0).then_some(self.gap)
    }

    /// Returns true while a combo is under way.
    pub fn going(&self) -> bool {
        self.chain > 0
    }

    /// Starts a combo of `steps` steps, each after the first `gap` seconds after the one before.
    pub fn start(&mut self, steps: u8, gap: f32) {
        (self.chain, self.gap, self.wait) = (steps, gap, 0.0);
    }

    /// Goes on past the step that just started, or was dropped, and ends the combo after its last.
    pub fn advance(&mut self) {
        (self.chain, self.wait) = (self.chain.saturating_sub(1), 0.0);
    }

    /// Ends the combo it is in.
    pub fn end(&mut self) {
        (self.chain, self.wait) = (0, 0.0);
    }

    /// Remembers that it made `step`.
    pub fn used(&mut self, step: Step) {
        self.recent.rotate_right(1);
        self.recent[0] = Some(step);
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

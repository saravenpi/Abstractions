//! A voice taken for another call: it fades out over a few milliseconds, then starts the new call,
//! so the call it cuts short ends without a click.

use super::super::plan::Plan;
use super::super::tune::HAND;
use super::Throat;
use crate::audio::spatial::Spot;

/// A call waiting for the voice it took to fall silent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hand {
    /// The call.
    plan: Plan,
    /// How it reaches the ears.
    spot: Spot,
    /// What seeds its chaos.
    seed: f32,
    /// Samples of the fade left, and its whole length.
    left: (f32, f32),
}

impl Throat {
    /// Takes the voice for `plan`, heard as `spot` says, its chaos seeded by `seed`: at once when
    /// the voice is silent, else once what it sounds has faded out.
    pub fn take(&mut self, plan: Plan, spot: &Spot, seed: f32) {
        if self.idle() || self.at < 0.0 {
            self.start(plan, spot, seed);
            return;
        }
        let len = (HAND * self.rate).max(1.0);
        self.hand = Some(Hand {
            plan,
            spot: *spot,
            seed,
            left: (len, len),
        });
    }

    /// Returns true while the voice fades out to hand over to another call.
    pub fn handing(&self) -> bool {
        self.hand.is_some()
    }

    /// Renders one sample: the call, faded while it hands over, and the next call once it has.
    pub fn frame(&mut self) -> f32 {
        let out = self.sound();
        let Some(mut hand) = self.hand else {
            return out;
        };
        hand.left.0 -= 1.0;
        if hand.left.0 > 0.0 && !self.idle() {
            self.hand = Some(hand);
            return out * hand.left.0 / hand.left.1;
        }
        self.start(hand.plan, &hand.spot, hand.seed);
        0.0
    }
}

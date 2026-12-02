//! Deflect: the guard presses of a body, which keep a parry from being spammed. A guard raised less
//! than [`SPAM`] seconds after the one before parries over a shorter window, down to none, as
//! Sekiro shrinks its deflect window from 12 frames to 4 and then none for repeated presses
//! (https://sekiroshadowsdietwice.wiki.fextralife.com/Deflection). The penalty clears once the
//! guard rests for [`SPAM`] seconds, or on a parry that lands. A dodge drops the click kept for
//! the next blow and breaks off a blow that has not landed yet, so no blow lands out of a dodge.

use bevy::prelude::*;

use super::act::{Act, Strike};
use super::tune::{SPAM, SPAM_SHARE};
use crate::combat::Evade;

/// The recent guard presses of a body, on its strike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deflect {
    /// Seconds since the guard last went up.
    pub since: f32,
    /// Presses in a row each made less than [`SPAM`] seconds after the one before.
    pub spam: u8,
}

impl Default for Deflect {
    fn default() -> Self {
        Self {
            since: SPAM,
            spam: 0,
        }
    }
}

impl Deflect {
    /// Steps the presses on by `dt` seconds as the act goes from `was` to `now`: a guard just raised
    /// counts as a press, and one made too soon after the last adds to the penalty.
    pub fn step(&mut self, (was, now): (Act, Act), dt: f32) {
        self.since += dt;
        if self.since >= SPAM {
            self.spam = 0;
        }
        if matches!(now, Act::Guard(_)) && !matches!(was, Act::Guard(_)) {
            self.spam = match self.since < SPAM {
                true => self.spam.saturating_add(1),
                false => 0,
            };
            self.since = 0.0;
        }
    }

    /// Returns the share of the parry window the presses leave, 1 for a guard raised in its own time.
    pub fn share(&self) -> f32 {
        SPAM_SHARE[usize::from(self.spam).min(SPAM_SHARE.len() - 1)]
    }

    /// Clears the penalty after a parry that landed: the next press is a fresh one.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Clears the penalty of every body whose guard parried a blow this frame, and makes every body
/// that dodged drop its kept click and the blow it was winding up or swinging.
pub fn evaded(mut evades: MessageReader<Evade>, mut strikes: Query<&mut Strike>) {
    for evade in evades.read() {
        let (by, parried) = match *evade {
            Evade::Parry { by, .. } => (by, true),
            Evade::Dodge { by } => (by, false),
        };
        let Ok(mut strike) = strikes.get_mut(by) else {
            continue;
        };
        match parried {
            true => strike.deflect.clear(),
            false => dodged(&mut strike),
        }
    }
}

/// Drops the kept click of `strike` and breaks off a blow it winds up or swings.
pub fn dodged(strike: &mut Strike) {
    strike.chain.buffered = false;
    if matches!(strike.act, Act::Windup(_) | Act::Swing(_)) {
        strike.act = Act::Ready;
    }
}

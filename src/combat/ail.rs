//! Ailments: what a special round leaves in an animal besides the blow. Each one is a timer of
//! seconds left: poison and burn drain health while they run, sleep slows and calms, stun stops.
//! The drain is a share of the health of a body of [`AIL_KG`], shrinking past it by the fourth root
//! of the mass, so it is absolute joules that grow slower than the body: a slot of fire rounds
//! wears a boss down, never burns it out alone.
//! A new dose of the same ailment sets its timer to the longer of the two and never adds up, as a
//! fire arrow of Horizon Forbidden West does
//! (https://www.gamepressure.com/horizon-forbidden-west/states-status-effects/z9f739).

use bevy::prelude::*;

use super::tune::{AIL_KG, BURN_DRAIN, POISON_DRAIN, POISON_PACE, SLEEP_PACE};

/// Returns the share of the drain of an ailment a body of `mass` kilograms takes: all of it up to
/// [`AIL_KG`], then the fourth root of [`AIL_KG`] over its mass.
pub fn size(mass: f32) -> f32 {
    (AIL_KG / mass.max(AIL_KG)).powf(0.25)
}

/// The ailments of one animal, as seconds left of each. The machine that steers the animal reads
/// them for its gait and its attacks; every machine drains its health and draws the marks.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Ailing {
    /// Seconds of poison left: health drains slowly and the animal weakens.
    pub poison: f32,
    /// Seconds of burning left: health drains fast.
    pub burn: f32,
    /// Seconds of sleep left: the animal walks slowly and forgets its grudge.
    pub sleep: f32,
    /// Seconds of stun left: the animal stops and its attack breaks off.
    pub stun: f32,
}

impl Ailing {
    /// Returns the ailments of `self` and `other` together: the longer timer of each.
    pub fn with(self, other: Ailing) -> Ailing {
        Ailing {
            poison: self.poison.max(other.poison),
            burn: self.burn.max(other.burn),
            sleep: self.sleep.max(other.sleep),
            stun: self.stun.max(other.stun),
        }
    }

    /// Runs every timer down by `dt` seconds, never under zero.
    pub fn tick(&mut self, dt: f32) {
        let down = |left: &mut f32| *left = (*left - dt).max(0.0);
        down(&mut self.poison);
        down(&mut self.burn);
        down(&mut self.sleep);
        down(&mut self.stun);
    }

    /// Returns true when no ailment is left.
    pub fn over(&self) -> bool {
        self.poison <= 0.0 && self.burn <= 0.0 && self.sleep <= 0.0 && self.stun <= 0.0
    }

    /// Returns the share of its top speed the animal keeps: none while stunned, [`SLEEP_PACE`]
    /// asleep, [`POISON_PACE`] poisoned, all of it otherwise.
    pub fn pace(&self) -> f32 {
        if self.stun > 0.0 {
            return 0.0;
        }
        let sleep = if self.sleep > 0.0 { SLEEP_PACE } else { 1.0 };
        let poison = if self.poison > 0.0 { POISON_PACE } else { 1.0 };
        sleep.min(poison)
    }

    /// Returns the share of its full health the animal loses each second: [`POISON_DRAIN`] while
    /// poisoned and [`BURN_DRAIN`] while burning, the two together when both run.
    pub fn drain(&self) -> f32 {
        let on = |left: f32| f32::from(u8::from(left > 0.0));
        POISON_DRAIN * on(self.poison) + BURN_DRAIN * on(self.burn)
    }

    /// Returns true while the animal may not attack: stunned or asleep.
    pub fn held(&self) -> bool {
        self.stun > 0.0 || self.sleep > 0.0
    }
}

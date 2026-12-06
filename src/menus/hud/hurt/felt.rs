//! What the hurt layer shows, as plain data: the arcs of the last blows, the red edge of a heavy
//! blow, the low-health edge and the crack of a broken shield, aged by the frame and read by the
//! drawing. Nothing here touches a node, so the tests run it alone.

use bevy::prelude::*;

use super::manner::Manner;
use super::mark::{Mark, apart};
use super::tune::{
    CRACK_CALM, CRACK_LIFE, CRACK_PEAK, LIFE, LOW, LOW_ALPHA, LOW_DEEP, LOW_FADE, LOW_PERIOD,
    LOW_SWING, MERGE, SLOTS, VEIL_FLOOR, VEIL_GAP, VEIL_HEAVY, VEIL_LIFE, VEIL_LOSS, VEIL_PEAK,
};
use crate::combat::Weight;

/// What the layer shows, aged by the frame.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Felt {
    /// The arcs, `None` where a slot is free.
    pub marks: [Option<Mark>; SLOTS],
    /// Strength of the red edge of the last heavy blow, from 1 at its peak to 0.
    pub veil: f32,
    /// Seconds since the red edge of a blow last showed.
    pub since: f32,
    /// Strength of the crack of a broken shield, from 1 to 0.
    pub crack: f32,
    /// How far the low-health edge has come, from 0 to 1.
    pub low: f32,
    /// How near the robot is to ruin, from [`crate::condition::Condition::health`].
    pub peril: f32,
    /// Seconds of the low-health pulse, kept under one period.
    pub clock: f32,
    /// Integrity of the robot when last read, to tell what a blow took.
    pub whole: f32,
    /// Joules of the shield when last read, to tell when it breaks.
    pub shield: f32,
}

impl Default for Felt {
    /// Nothing shows, the robot is whole and a red edge may come at once.
    fn default() -> Self {
        Self {
            marks: [None; SLOTS],
            veil: 0.0,
            since: VEIL_GAP,
            crack: 0.0,
            low: 0.0,
            peril: 1.0,
            clock: 0.0,
            whole: 1.0,
            shield: 0.0,
        }
    }
}

impl Felt {
    /// Shows the arc of a blow from `bearing` of `weight`, `guarded` or not. A blow near the
    /// bearing of an arc of the same kind still showing refreshes it at the heavier weight; else
    /// it takes a free slot, or the one of the oldest arc.
    pub fn mark(&mut self, bearing: f32, weight: Weight, guarded: bool) {
        let near = |mark: &Mark| mark.guarded == guarded && apart(mark.bearing, bearing) < MERGE;
        let found = self.marks.iter().position(|m| m.as_ref().is_some_and(near));
        let free = self.marks.iter().position(Option::is_none);
        let age = |slot: usize| self.marks[slot].map_or(0.0, |mark| mark.age);
        let oldest = (0..SLOTS).max_by(|a, b| age(*a).total_cmp(&age(*b)));
        let slot = found.or(free).or(oldest).unwrap_or(0);
        let heavier = found
            .and_then(|slot| self.marks[slot])
            .map_or(weight, |mark| mark.weight.max(weight));
        self.marks[slot] = Some(Mark {
            bearing,
            weight: heavier,
            guarded,
            age: 0.0,
        });
    }

    /// Starts the red edge of a blow of `weight` that took `lost` of the integrity, scaled by it:
    /// only a heavy or crushing blow that took some, only where `manner` lets a full-screen pulse
    /// show, and never sooner than [`VEIL_GAP`] after the last one.
    pub fn pulse(&mut self, lost: f32, weight: Weight, manner: Manner) {
        let felt = weight != Weight::Light && lost > 0.0;
        if !felt || !manner.flash || manner.strength <= 0.0 || self.since < VEIL_GAP {
            return;
        }
        let scale = [VEIL_HEAVY, 1.0][usize::from(weight == Weight::Crushing)];
        self.veil = (VEIL_FLOOR + lost / VEIL_LOSS).min(1.0) * scale;
        self.since = 0.0;
    }

    /// Shows the crack of a broken shield.
    pub fn crack(&mut self) {
        self.crack = 1.0;
    }

    /// Ages everything by `dt` seconds for a robot at `peril`, frees the arcs past their life,
    /// and brings the low-health edge in under [`LOW`] and out above it, as `manner` allows.
    pub fn step(&mut self, dt: f32, peril: f32, manner: Manner) {
        for slot in &mut self.marks {
            *slot = slot
                .map(|mark| Mark {
                    age: mark.age + dt,
                    ..mark
                })
                .filter(|mark| mark.age < LIFE);
        }
        self.veil = (self.veil - dt / VEIL_LIFE).max(0.0);
        self.crack = (self.crack - dt / CRACK_LIFE).max(0.0);
        self.since += dt;
        self.peril = peril;
        let under = peril < LOW && manner.strength > 0.0;
        let way = [-1.0, 1.0][usize::from(under)];
        self.low = (self.low + way * dt / LOW_FADE).clamp(0.0, 1.0);
        self.clock = (self.clock + dt).rem_euclid(LOW_PERIOD);
    }

    /// Returns whether anything shows or is still to clear.
    pub fn busy(&self) -> bool {
        let marked = self.marks.iter().any(Option::is_some);
        marked || self.veil > 0.0 || self.crack > 0.0 || self.low > 0.0
    }

    /// Returns the opacity of the red edge of the screen in `manner`: the stronger of the edge of
    /// the last heavy blow and the low-health edge, which deepens as the robot nears ruin and
    /// breathes slowly where `manner` lets it.
    pub fn edge(&self, manner: Manner) -> f32 {
        let depth = ((LOW - self.peril) / LOW).clamp(0.0, 1.0);
        let wave = 0.5 - 0.5 * (std::f32::consts::TAU * self.clock / LOW_PERIOD).cos();
        let breath = [1.0, 1.0 - LOW_SWING * wave][usize::from(manner.pulse)];
        let low = self.low * (LOW_ALPHA + LOW_DEEP * depth) * breath;
        (self.veil * VEIL_PEAK).max(low) * manner.strength
    }

    /// Returns the opacity of the crack of a broken shield in `manner`, dimmer with the flashes
    /// reduced.
    pub fn cracked(&self, manner: Manner) -> f32 {
        let calm = [CRACK_CALM, 1.0][usize::from(manner.flash)];
        self.crack * CRACK_PEAK * calm * manner.strength
    }
}

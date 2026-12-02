//! The effects alive: a fixed set of [`SLOTS`] slots, so the marks of a fight never grow past their
//! budget and nothing is allocated. A new effect takes a free slot, or the one nearest its end.

use bevy::prelude::*;

use super::look::{Form, Plan, Spec};
use super::tune::{FLASH_GAP, SLOTS};

/// One effect alive, in the frame of the canvas: positions are render positions less the place of
/// the canvas, which follows anchor rebases.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effect {
    /// What it is.
    pub spec: Spec,
    /// Where it starts.
    pub at: Vec3,
    /// Its axis: the way out of the struck surface, or the up of the ground.
    pub axis: Vec3,
    /// Where the body it follows is now; `at` for an effect that follows nothing.
    pub to: Vec3,
    /// The body it follows, for a dodge.
    pub follow: Option<Entity>,
    /// Seconds since it started.
    pub age: f32,
    /// The roll that shapes it.
    pub seed: u32,
}

impl Effect {
    /// Returns the share of its life spent, 0 to 1.
    pub fn share(&self) -> f32 {
        (self.age / self.spec.life.max(1e-3)).clamp(0.0, 1.0)
    }
}

/// The slots of the effects and the clock of the flashes.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Fx {
    /// The slots, `None` when free.
    pub slots: [Option<Effect>; SLOTS],
    /// Seconds since the last flash over the picture.
    since: f32,
    /// The roll of the next effect.
    seed: u32,
}

impl Default for Fx {
    /// No effect, and a flash allowed at once.
    fn default() -> Self {
        Self {
            slots: [None; SLOTS],
            since: FLASH_GAP,
            seed: 1,
        }
    }
}

/// Returns the slot a new effect takes: a free one, else the one that spent most of its life.
pub fn claim(slots: &[Option<Effect>]) -> usize {
    let mut best = (0, f32::NEG_INFINITY);
    for (slot, effect) in slots.iter().enumerate() {
        let score = effect.map_or(f32::INFINITY, |e| e.share());
        if score > best.1 {
            best = (slot, score);
        }
    }
    best.0
}

/// Run condition: some effect is alive.
pub fn busy(fx: Res<Fx>) -> bool {
    fx.live() > 0
}

impl Fx {
    /// Returns the number of effects alive.
    pub fn live(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    /// Starts every effect of `plan` at `at` along `axis`, following `follow` if any. A flash over
    /// the picture closer than [`FLASH_GAP`] to the last one is left out.
    pub fn place(&mut self, plan: Plan, (at, axis): (Vec3, Vec3), follow: Option<Entity>) {
        for spec in plan.into_iter().flatten() {
            if spec.form == Form::Flash {
                if self.since < FLASH_GAP {
                    continue;
                }
                self.since = 0.0;
            }
            self.seed = self
                .seed
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let slot = claim(&self.slots);
            self.slots[slot] = Some(Effect {
                spec,
                at,
                axis,
                to: at,
                follow,
                age: 0.0,
                seed: self.seed,
            });
        }
    }

    /// Ages every effect by `dt` seconds and frees the ones past their life. While `frozen`, the
    /// hitstop holds the flashes over the picture at their peak: the impact frame lasts the freeze.
    pub fn step(&mut self, dt: f32, frozen: bool) {
        self.since += dt;
        for slot in &mut self.slots {
            let Some(effect) = slot.as_mut() else {
                continue;
            };
            let held = frozen && effect.spec.form == Form::Flash;
            effect.age += if held { 0.0 } else { dt };
            if effect.age >= effect.spec.life {
                *slot = None;
            }
        }
    }
}

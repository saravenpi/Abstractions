//! Stamina: what swings, dodges and blocked blows spend. It comes back after a short rest; spent to
//! nothing, the robot is winded and walks slower until it has some back.

use bevy::prelude::*;

use crate::combat::tune::{
    GUARD_REGEN, STAMINA, STAMINA_REGEN, STAMINA_REST, WINDED_PACE, WINDED_UNTIL,
};

/// The stamina of the local robot.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Stamina {
    /// Stamina left, in points.
    pub now: f32,
    /// Seconds left before it comes back.
    pub rest: f32,
    /// True from when it runs out until it is back over [`WINDED_UNTIL`] of the whole.
    pub winded: bool,
    /// True while a guard is up: stamina comes back at [`GUARD_REGEN`] of its pace.
    pub guarding: bool,
}

impl Default for Stamina {
    /// A rested robot.
    fn default() -> Self {
        Self {
            now: STAMINA,
            rest: 0.0,
            winded: false,
            guarding: false,
        }
    }
}

impl Stamina {
    /// Spends `cost` and returns true when the act may go ahead: any stamina left pays for it, as
    /// in the Souls games, and the act may leave it at nothing.
    pub fn spend(&mut self, cost: f32) -> bool {
        if self.now <= 0.0 {
            return false;
        }
        self.now = (self.now - cost.max(0.0)).max(0.0);
        self.rest = STAMINA_REST;
        self.winded |= self.now <= 0.0;
        true
    }

    /// Runs `dt` seconds: the rest runs out, then stamina comes back at [`STAMINA_REGEN`], slower
    /// behind a guard.
    pub fn tick(&mut self, dt: f32) {
        if self.rest > 0.0 {
            self.rest = (self.rest - dt).max(0.0);
            return;
        }
        let pace = if self.guarding { GUARD_REGEN } else { 1.0 };
        self.now = (self.now + STAMINA_REGEN * pace * dt.max(0.0)).min(STAMINA);
        self.winded &= self.now < WINDED_UNTIL * STAMINA;
    }

    /// Returns the share of the whole left, 0 to 1.
    pub fn share(&self) -> f32 {
        (self.now / STAMINA).clamp(0.0, 1.0)
    }

    /// Returns true while it is whole.
    pub fn full(&self) -> bool {
        self.now >= STAMINA
    }

    /// Returns the share of its walking speed the robot keeps: [`WINDED_PACE`] while winded.
    pub fn pace(&self) -> f32 {
        if self.winded { WINDED_PACE } else { 1.0 }
    }
}

/// Run condition: stamina is not whole.
pub fn tired(stamina: Res<Stamina>) -> bool {
    !stamina.full()
}

/// Lets stamina come back.
pub fn recover(time: Res<Time>, mut stamina: ResMut<Stamina>) {
    stamina.tick(time.delta_secs());
}

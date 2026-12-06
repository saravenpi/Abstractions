//! What the animals read of the player: how often the robot rolled and jumped lately, whether it
//! winds up a heavy blow, and whether its stamina runs low. Every animal this machine steers reads the robot of
//! this machine.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::tune::{JUMP_RISE, READ_WINDOW, SPENT};
use crate::avatar::Own;
use crate::avatar::strike::{Act, Strike};
use crate::combat::Evade;
use crate::combat::tune::STAMINA;
use crate::condition::Stamina;
use crate::player::{Motion, Player};

/// Dodges and jumps of the player kept, the latest first.
const KEPT: usize = 4;

/// What the player did this frame, as the animals see it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Seen {
    /// The robot began a dodge.
    pub dodged: bool,
    /// The robot winds up a heavy blow.
    pub heavy: bool,
    /// The stamina of the robot runs low.
    pub tired: bool,
    /// The robot is off the ground and rising: it jumps.
    pub aloft: bool,
}

/// What the animals have seen the player do lately.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Read {
    /// Seconds since each of the last dodges of the robot, the latest first; infinite for none.
    pub dodges: [f32; KEPT],
    /// True on the frame the robot began a dodge.
    pub fresh: bool,
    /// True while the robot winds up a heavy blow.
    pub heavy: bool,
    /// True while the stamina of the robot runs low.
    pub tired: bool,
    /// Seconds since each of the last jumps of the robot, the latest first; infinite for none.
    pub jumps: [f32; KEPT],
    /// True while the robot is off the ground and rising.
    pub aloft: bool,
}

impl Default for Read {
    fn default() -> Self {
        Self {
            dodges: [f32::INFINITY; KEPT],
            fresh: false,
            heavy: false,
            tired: false,
            jumps: [f32::INFINITY; KEPT],
            aloft: false,
        }
    }
}

/// Ages the `kept` times by `dt` seconds, and starts a new one when it `happened`.
fn age(kept: &mut [f32; KEPT], happened: bool, dt: f32) {
    for age in kept.iter_mut() {
        *age += dt.max(0.0);
    }
    if happened {
        kept.rotate_right(1);
        kept[0] = 0.0;
    }
}

/// Returns how many of the `kept` times are within the last [`READ_WINDOW`] seconds.
fn recent(kept: &[f32; KEPT]) -> usize {
    kept.iter().filter(|age| **age <= READ_WINDOW).count()
}

impl Read {
    /// Keeps what was `seen` over a frame of `dt` seconds.
    /// A jump counts once, as the robot leaves the ground.
    pub fn note(&mut self, seen: Seen, dt: f32) {
        age(&mut self.dodges, seen.dodged, dt);
        age(&mut self.jumps, seen.aloft && !self.aloft, dt);
        (self.fresh, self.heavy, self.tired) = (seen.dodged, seen.heavy, seen.tired);
        self.aloft = seen.aloft;
    }

    /// Returns how many times the robot dodged within the last [`READ_WINDOW`] seconds.
    pub fn dodged(&self) -> usize {
        recent(&self.dodges)
    }

    /// Returns how many times the robot jumped within the last [`READ_WINDOW`] seconds.
    pub fn jumped(&self) -> usize {
        recent(&self.jumps)
    }
}

/// What the animals watch of the robot of this machine.
#[derive(SystemParam)]
pub struct Watch<'w, 's> {
    /// Which body is the robot of this machine.
    own: Own<'w, 's>,
    /// The strike of each body.
    strikes: Query<'w, 's, &'static Strike>,
    /// The stamina of the robot of this machine.
    stamina: Option<Res<'w, Stamina>>,
    /// Dodges and parries.
    evades: MessageReader<'w, 's, Evade>,
    /// How the local robot moves: on the ground or in the air.
    motions: Query<'w, 's, &'static Motion, With<Player>>,
}

impl Watch<'_, '_> {
    /// Returns what the robot of this machine did this frame.
    pub fn look(&mut self) -> Seen {
        let body = self.own.body().map(|(_, body)| body);
        let dodged = self
            .evades
            .read()
            .filter(|evade| matches!(evade, Evade::Dodge { by } if Some(*by) == body))
            .count()
            > 0;
        let strike = body.and_then(|body| self.strikes.get(body).ok());
        let heavy = strike.is_some_and(|s| s.chain.heavy && matches!(s.act, Act::Windup(_)));
        let tired = self
            .stamina
            .as_deref()
            .is_some_and(|s| s.winded || s.now < SPENT * STAMINA);
        let aloft = self
            .motions
            .single()
            .is_ok_and(|m| !m.grounded && m.velocity.y > JUMP_RISE);
        Seen {
            dodged,
            heavy,
            tired,
            aloft,
        }
    }
}

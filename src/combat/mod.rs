//! The shared vocabulary of a fight: what a blow is, how hard it lands, the phase of an attack, a
//! dodge or a parry, and the hit-stop that pauses the world after a hit.
//!
//! The strike of the robot, the attacks of animals, the animation, the effects, the sounds and the
//! network all read and write these messages, so none of them imports another to learn of a hit.
//!
//! Beside the vocabulary it holds the rules every side shares: the capsules of hurtboxes and the
//! sweep of a blade against them ([`shape`], [`sweep`]), poise ([`poise`]), the ailments a special
//! round leaves in an animal ([`ail`]), the weight of a blow with the hit-stop it brings
//! ([`stop`]), and the speed of the dash of a dodge ([`dash`]).

pub mod ail;
pub mod dash;
pub mod poise;
pub mod shape;
pub mod stop;
pub mod sweep;
pub mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_ail;
#[cfg(test)]
mod tests_dash;
#[cfg(test)]
mod tests_stop;
#[cfg(test)]
mod tests_stroke;

use bevy::prelude::*;

pub use ail::Ailing;
pub use poise::Poise;
pub use shape::{Capsule, nearest};
pub use stop::{lengthen, pause_of};
pub use sweep::{Contact, Stroke, sweep, swing};

/// How hard a blow lands, for reactions, hit-stop and effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Weight {
    /// A jab, a nip or a quick slash: a flinch.
    Light,
    /// A full swing or a bite: a stagger when it breaks poise.
    Heavy,
    /// A charge, a slam or a charged swing: a knockdown.
    Crushing,
}

/// What kind of blow it is, for effects, sounds and armour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Blow {
    /// An edge drawn across: a blade, a claw tip.
    Slash,
    /// A point driven in: a spear, a knife thrust, a horn.
    Pierce,
    /// A mass that crushes: a hammer, a fist, a tail, a slam.
    Blunt,
    /// A projectile from a gun or a bow.
    Shot,
    /// An explosion or a shock wave.
    Blast,
    /// Jaws closing.
    Bite,
    /// Claws raking.
    Claw,
    /// A spat or sprayed fluid.
    Spit,
}

impl Blow {
    /// Every kind, in the order of their numbers on the network.
    pub const ALL: [Blow; 8] = [
        Self::Slash,
        Self::Pierce,
        Self::Blunt,
        Self::Shot,
        Self::Blast,
        Self::Bite,
        Self::Claw,
        Self::Spit,
    ];

    /// Returns the number of this kind on the network.
    pub fn code(self) -> u8 {
        Self::ALL.iter().position(|b| *b == self).unwrap_or(0) as u8
    }

    /// Returns the kind numbered `code`, or nothing for a number it has none for.
    pub fn of_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }
}

/// One blow that connected, sent once per target per swing.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// The entity that struck: the robot, a puppet of another player, or an animal.
    pub by: Entity,
    /// The entity that was struck.
    pub on: Entity,
    /// The contact point, in render space.
    pub at: Vec3,
    /// The unit normal out of the struck surface, in render space.
    pub normal: Vec3,
    /// What kind of blow it is.
    pub blow: Blow,
    /// How hard it lands.
    pub weight: Weight,
    /// The energy of the blow, in joules, before armour.
    pub joules: f32,
    /// Whether a guard blocked or parried it.
    pub guarded: bool,
    /// Whether it broke the guard or the poise of the target: a stagger.
    pub broke: bool,
    /// Whether it killed the target.
    pub killed: bool,
}

/// The phase of an attack, so animation, effects and AI read one clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// The anticipation: the attack is told and can be read.
    Windup,
    /// The blow travels and can connect.
    Active,
    /// The follow-through: the attacker is open.
    Recover,
}

/// An attack in progress, by a robot or an animal, sent when its phase changes.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swing {
    /// The entity that attacks.
    pub by: Entity,
    /// Which move of its moveset it is.
    pub move_id: u16,
    /// The phase the attack has just entered.
    pub phase: Phase,
    /// Whether it is a heavy or charged attack.
    pub heavy: bool,
    /// Whether a guard raised in time parries its blow: false for an attack that can only be
    /// blocked or dodged, which the effects warn of with their own sign.
    pub parryable: bool,
}

/// A dodge or a parry, for effects and AI.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evade {
    /// A dash or a roll began.
    Dodge {
        /// The entity that dodges.
        by: Entity,
    },
    /// A guard raised in time turned a blow aside.
    Parry {
        /// The entity that parried.
        by: Entity,
        /// The entity whose blow was parried.
        against: Entity,
    },
}

/// Hit-stop: the world pauses this long after a hit. Read by animation and effects.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct HitStop {
    /// The pause left, in seconds.
    pub left: f32,
}

/// Registers the combat messages and the hit-stop clock, which real time runs down. The hits of a
/// frame start it from `crate::avatar::hurt`, which reads the hitstop setting.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Hit>()
        .add_message::<Swing>()
        .add_message::<Evade>()
        .init_resource::<HitStop>()
        .add_systems(Update, stop::tick.run_if(stop::stopped));
}

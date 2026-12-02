//! Reactions of animals: every blow that lands on an animal jolts its motion by weight and by
//! direction, whoever struck it.

use bevy::prelude::*;

use crate::combat::{Hit, Weight};
use crate::fauna::Beast;
use crate::fauna::motion::jolt::{Jolt, Shock};

/// Returns the shock a blow of `weight` gives an animal: a stagger for a light blow that broke its
/// guard or its poise, else by the weight.
pub fn shock(weight: &Weight, broke: bool) -> Shock {
    match weight {
        Weight::Light if broke => Shock::Stagger,
        Weight::Light => Shock::Flinch,
        Weight::Heavy => Shock::Stagger,
        Weight::Crushing => Shock::Down,
    }
}

/// Returns the push of a blow whose struck surface faces `normal` in render space, on an animal
/// whose root turns `root` and whose heading turns `heading` in its frame: `x` to the right of the
/// heading, `y` ahead of it.
pub fn push(normal: Vec3, root: Quat, heading: Quat) -> Vec2 {
    let local = (root * heading).inverse() * -normal;
    Vec2::new(local.x, -local.z)
}

/// Jolts every living animal a blow landed on. A blow as strong takes the place of a jolt under
/// way, from where the body stands; a weaker one adds nothing.
pub fn jolt(mut hits: MessageReader<Hit>, mut beasts: Query<(&GlobalTransform, &mut Beast)>) {
    for hit in hits.read() {
        let Ok((placed, mut beast)) = beasts.get_mut(hit.on) else {
            continue;
        };
        let shock = shock(&hit.weight, hit.broke);
        let held = beast
            .motion
            .jolt
            .is_some_and(|now| now.shock as u8 > shock as u8);
        if hit.killed || held {
            continue;
        }
        let push = push(hit.normal, placed.rotation(), beast.motion.root.turn);
        let next = match beast.motion.jolt {
            Some(now) => now.then(shock, push),
            None => Jolt::new(shock, push),
        };
        beast.motion.jolt = Some(next);
    }
}

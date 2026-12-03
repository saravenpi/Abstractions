//! Reactions of animals: every blow that lands on an animal jolts its motion by its poise and by
//! direction, whoever struck it. What the body shows follows the rule of the fight: it staggers
//! only when the blow broke its poise, as its attack stops only then.

use bevy::prelude::*;

use super::tune::{DOWN_POISE, DOWN_SHARE};
use crate::combat::{Hit, Poise};
use crate::fauna::Beast;
use crate::fauna::motion::jolt::{Jolt, Shock};

/// Returns the shock a blow of `joules` gives an animal whose whole poise is `poise` joules, when
/// known: a flinch unless it `broke` the poise; then the body buckles when it is small, or when the
/// blow carried [`DOWN_SHARE`] of its poise, and staggers otherwise.
pub fn shock(broke: bool, joules: f32, poise: Option<f32>) -> Shock {
    let down = |max: f32| max < DOWN_POISE || joules >= DOWN_SHARE * max;
    match (broke, poise) {
        (false, _) => Shock::Flinch,
        (true, Some(max)) if down(max) => Shock::Down,
        (true, _) => Shock::Stagger,
    }
}

/// Returns the push of a blow whose struck surface faces `normal` in render space, on an animal
/// whose root turns `root` and whose heading turns `heading` in its frame: `x` to the right of the
/// heading, `y` ahead of it.
pub fn push(normal: Vec3, root: Quat, heading: Quat) -> Vec2 {
    let local = (root * heading).inverse() * -normal;
    Vec2::new(local.x, -local.z)
}

/// Jolts every living animal a blow landed on. A stronger blow takes the place of a jolt under
/// way, from where the body stands; a weaker one adds nothing.
pub fn jolt(
    mut hits: MessageReader<Hit>,
    mut beasts: Query<(&GlobalTransform, &mut Beast, Option<&Poise>)>,
) {
    for hit in hits.read() {
        let Ok((placed, mut beast, poise)) = beasts.get_mut(hit.on) else {
            continue;
        };
        let shock = shock(hit.broke, hit.joules, poise.map(|p| p.max));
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

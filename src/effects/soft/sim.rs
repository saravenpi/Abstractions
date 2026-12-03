//! The motion of the soft sprites: a puff rolls out along its ground, slowed by the air of the planet,
//! lifted a little by it and pulled down by gravity where the air is thin, swelling as it goes; a mark
//! laid on a surface stays where it lies and spreads.

use bevy::prelude::*;

use super::material::Sheet;
use super::pool::{Soft, Sprite};
use super::tune::{DRAG, LIFT, SUNK};
use crate::space::{Anchor, local_gravity};
use crate::wind::Thickness;
use crate::world::Terrain;

/// Returns `sprite` moved `dt` seconds on under the gravity `pull` in air `thick` times as dense as
/// at home, or nothing once it lived its life. In home air the drag and the lift rule; in a vacuum the
/// puff flies as a thrown body.
pub fn advance(mut sprite: Sprite, (pull, thick): (Vec3, f32), dt: f32) -> Option<Sprite> {
    sprite.age += dt;
    if sprite.age >= sprite.life {
        return None;
    }
    let spread = (1.0 - sprite.share()).powi(2);
    sprite.radius += sprite.grow * dt * spread;
    if sprite.lie.is_some() {
        return Some(sprite);
    }
    let (point, up) = sprite.ground;
    let air = thick.clamp(0.0, 1.0);
    let rise = up * LIFT * air + pull * (1.0 - air);
    sprite.velocity = (sprite.velocity + rise * dt) * (-DRAG * thick.max(0.0) * dt).exp();
    sprite.at += sprite.velocity * dt;
    let over = (sprite.at - point).dot(up);
    let least = SUNK * sprite.radius;
    if over < least {
        sprite.at += up * (least - over);
        let into = sprite.velocity.dot(up).min(0.0);
        sprite.velocity -= up * into;
    }
    Some(sprite)
}

/// Moves every sprite one frame and frees the ones past their life.
pub fn step(
    time: Res<Time>,
    (anchor, terrain, air): (Res<Anchor>, Res<Terrain>, Option<Res<Thickness>>),
    mut soft: ResMut<Soft>,
    sheet: Single<&Transform, With<Sheet>>,
) {
    let dt = time.delta_secs();
    let thick = air.map_or(1.0, |air| air.0);
    let origin = sheet.translation;
    for slot in &mut soft.sprites {
        let Some(sprite) = *slot else {
            continue;
        };
        let pull = local_gravity(&anchor, terrain.globe(), origin + sprite.at);
        *slot = advance(sprite, (pull, thick), dt);
    }
}

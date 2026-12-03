//! The motion of the soft sprites: a puff rolls out along its ground, slowed by the air of the planet,
//! lifted a little by it (hot gas more) and pulled down by gravity where the air is thin, swelling as
//! it goes; a mark laid on a surface stays where it lies and spreads; a spark or a drop falls as a
//! dense grain does, a spark skipping off its ground and a drop gone where it meets it. A puff that
//! rolls into a wall, the roof or the floor of the habitat of the base stops against it, so a puff
//! raised outside never shows inside.

use bevy::prelude::*;

use super::Look;
use super::material::Sheet;
use super::pool::{Soft, Sprite};
use super::tune::{DRAG, FALL_DRAG, HOT_LIFT, LIFT, SKIP, SUNK};
use crate::home::{Base, Door, Walls};
use crate::space::{Anchor, local_gravity};
use crate::wind::Thickness;
use crate::world::Terrain;

/// Returns `sprite` moved `dt` seconds on under the gravity `pull` in air `thick` times as dense as
/// at home, or nothing once it lived its life or, for a drop, once it met its ground. In home air the
/// drag and the lift rule a puff; in a vacuum it flies as a thrown body.
pub fn advance(mut sprite: Sprite, (pull, thick): (Vec3, f32), dt: f32) -> Option<Sprite> {
    sprite.age += dt;
    if sprite.age >= sprite.life {
        return None;
    }
    let spread = (1.0 - sprite.share()).powi(2);
    sprite.radius = (sprite.radius + sprite.grow * dt * spread).max(0.0);
    match sprite.look {
        Look::Laid(_) => Some(sprite),
        Look::Spark | Look::Drop(_) => fall(sprite, (pull, thick), dt),
        Look::Gas | Look::Hot => Some(drift(sprite, (pull, thick), dt)),
    }
}

/// Returns puff `sprite` moved `dt` seconds on: lifted by the air, hot gas more, slowed by it, and
/// rolled out along its ground half sunk, never under it.
fn drift(mut sprite: Sprite, (pull, thick): (Vec3, f32), dt: f32) -> Sprite {
    let (point, up) = sprite.ground;
    let air = thick.clamp(0.0, 1.0);
    let lift = if sprite.look == Look::Hot {
        HOT_LIFT
    } else {
        LIFT
    };
    let rise = up * lift * air + pull * (1.0 - air);
    sprite.velocity = (sprite.velocity + rise * dt) * (-DRAG * thick.max(0.0) * dt).exp();
    sprite.at += sprite.velocity * dt;
    let over = (sprite.at - point).dot(up);
    let least = SUNK * sprite.radius;
    if over < least {
        sprite.at += up * (least - over);
        let into = sprite.velocity.dot(up).min(0.0);
        sprite.velocity -= up * into;
    }
    sprite
}

/// Returns spark or drop `sprite` moved `dt` seconds on under gravity, slowed a little by the air: a
/// drop is gone once it meets its ground, a spark skips off it keeping [`SKIP`] of its speed into it.
fn fall(mut sprite: Sprite, (pull, thick): (Vec3, f32), dt: f32) -> Option<Sprite> {
    let (point, up) = sprite.ground;
    sprite.velocity = (sprite.velocity + pull * dt) * (-FALL_DRAG * thick.max(0.0) * dt).exp();
    sprite.at += sprite.velocity * dt;
    let over = (sprite.at - point).dot(up);
    if over >= 0.0 {
        return Some(sprite);
    }
    if sprite.look != Look::Spark {
        return None;
    }
    sprite.at -= up * over;
    let into = sprite.velocity.dot(up).min(0.0);
    sprite.velocity -= up * into * (1.0 + SKIP);
    Some(sprite)
}

/// Returns `sprite`, which moved from `from` in the frame of a sheet at `origin`, stopped against the
/// first face of the habitat `walls` the move met: out of it by as much as it rolls over its ground,
/// with no speed left into it.
pub fn walled(mut sprite: Sprite, from: Vec3, (walls, origin): (&Walls, Vec3)) -> Sprite {
    let Some((hit, normal)) = walls.stop(origin + from, origin + sprite.at) else {
        return sprite;
    };
    sprite.at = hit - origin + normal * (SUNK * sprite.radius).max(0.02);
    sprite.velocity -= normal * sprite.velocity.dot(normal).min(0.0);
    sprite
}

/// The anchor, the terrain, the air, and the base and its door when there is one.
type Around<'w> = (
    Res<'w, Anchor>,
    Res<'w, Terrain>,
    Option<Res<'w, Thickness>>,
    Option<Res<'w, Base>>,
    Option<Res<'w, Door>>,
);

/// Moves every sprite one frame, stops the ones that meet the habitat, and frees the ones past their
/// life.
pub fn step(
    time: Res<Time>,
    (anchor, terrain, air, base, door): Around,
    mut soft: ResMut<Soft>,
    sheet: Single<&Transform, With<Sheet>>,
) {
    let dt = time.delta_secs();
    let thick = air.map_or(1.0, |air| air.0);
    let origin = sheet.translation;
    let walls = base.and_then(|base| base.walls(&anchor, door.as_deref()));
    for slot in &mut soft.sprites {
        let Some(sprite) = *slot else {
            continue;
        };
        let pull = local_gravity(&anchor, terrain.globe(), origin + sprite.at);
        let moved = advance(sprite, (pull, thick), dt);
        *slot = match walls.as_ref() {
            Some(walls) => moved.map(|next| walled(next, sprite.at, (walls, origin))),
            None => moved,
        };
    }
}

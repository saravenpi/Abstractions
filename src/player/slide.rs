//! The crouch slide: the crouch key pressed at a sprint drops the body into a slide that keeps
//! its speed, with a small kick as it starts, the way Titanfall's slide does
//! (https://www.gamedeveloper.com/design/designer-interview-getting-i-titanfall-i-s-controls-just-right),
//! and sheds it to friction. Gravity along the ground carries it on downhill and brakes it uphill,
//! so it lasts longer down a slope. It ends in a crouch once it is slow, when the key is let go or
//! off the ground, and a jump leaves it at its speed. On ground steep enough that gravity beats
//! the friction, a crouching body slides down it from rest.

use bevy::prelude::*;

use super::controller::Motion;
use super::ground::{Ground, slope_velocity};
use super::intent::Intent;

/// Ground speed in metres per second from which crouching starts a slide: over the walk of 5 m/s
/// and under the sprint of 8.5 m/s, so only a sprint slides.
pub(super) const START: f32 = 7.0;

/// Speed a slide gains as it starts, in metres per second.
const KICK: f32 = 1.0;

/// Ground speed in metres per second under which a slide that gravity does not carry on ends.
pub(super) const STOP: f32 = 2.5;

/// Kinetic friction of the robot sliding on its shins and hip, unitless: on flat ground a slide
/// from the sprint stops in about 1.2 s and 7 m, and ground steeper than 31 degrees pulls it on.
pub(super) const FRICTION: f32 = 0.6;

/// Fastest a slide goes, in metres per second.
const CAP: f32 = 14.0;

/// Returns the flat unit way straight down ground of unit normal `normal`, none on level ground.
fn downhill(normal: Vec3) -> Vec3 {
    Vec3::new(normal.x, 0.0, normal.z).normalize_or_zero()
}

/// Returns true when gravity along the flat unit `way` on ground of unit normal `normal` pulls a
/// sliding body harder than the friction holds it.
fn pulled(way: Vec3, normal: Vec3) -> bool {
    -slope_velocity(way, normal).y > FRICTION * normal.y
}

/// Returns the flat velocity of the crouch slide of `motion` this step on `ground`, under
/// `gravity` for `dt` seconds, or nothing when it does not slide. A slide starts while the
/// crouch is held at [`START`] or on ground that pulls it, and goes on along its way while it is
/// faster than [`STOP`] or pulled on.
pub(super) fn flat(
    motion: &mut Motion,
    intent: &Intent,
    ground: Option<Ground>,
    (gravity, dt): (f32, f32),
) -> Option<Vec3> {
    let was = std::mem::take(&mut motion.feet.slide);
    let held = intent.crouch && motion.feet.dash.is_none();
    let normal = ground.filter(|_| held)?.normal;
    let flat = motion.velocity.with_y(0.0);
    let way = flat.try_normalize().unwrap_or(downhill(normal));
    if !was && flat.length() < START && !pulled(downhill(normal), normal) {
        return None;
    }
    let kick = f32::from(u8::from(!was)) * KICK;
    let pull = -slope_velocity(way, normal).y - FRICTION * normal.y;
    let speed = (flat.length() + kick + gravity * pull * dt).clamp(0.0, CAP);
    motion.feet.slide = speed >= STOP || pulled(way, normal);
    motion.feet.slide.then_some(way * speed)
}

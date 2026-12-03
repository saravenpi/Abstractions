//! Where a glob of spit meets something: the ground under it (the drawn terrain or the floor of a cave
//! chamber), or a solid in its way (a rock, a trunk, a cave wall), and which way that surface faces, so
//! the splash leaves it as it would. Everything here is in the flat frame of the animal that spat.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::tune::{REBOUND, SLOPE_SPAN};

/// A surface a glob met: where, and its unit normal, out of the surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Met {
    /// The point met, on the surface.
    pub at: Vec3,
    /// The unit normal of the surface there.
    pub normal: Vec3,
}

/// Returns the unit up of the ground `ground` gives over `at`, from its heights [`SLOPE_SPAN`] round it.
pub fn slope(ground: &dyn Fn(Vec2) -> f32, at: Vec2) -> Vec3 {
    let (dx, dz) = (Vec2::X * SLOPE_SPAN, Vec2::Y * SLOPE_SPAN);
    let rise_x = (ground(at + dx) - ground(at - dx)) / (2.0 * SLOPE_SPAN);
    let rise_z = (ground(at + dz) - ground(at - dz)) / (2.0 * SLOPE_SPAN);
    Vec3::new(-rise_x, 1.0, -rise_z).normalize_or(Vec3::Y)
}

/// Returns where a glob of `radius` metres that flew from `was` to `now` meets the ground `ground`
/// gives over `(x, z)`, if its ball reached it: the point of the ground under it, and the slope there.
pub fn on_ground(
    (was, now): (Vec3, Vec3),
    radius: f32,
    ground: &dyn Fn(Vec2) -> f32,
) -> Option<Met> {
    let floor = ground(now.xz());
    if now.y - radius > floor {
        return None;
    }
    let over = (was.y - ground(was.xz())).max(0.0);
    let under = (floor - now.y).max(0.0);
    let t = over / (over + under).max(1e-6);
    let at = was.lerp(now, t);
    Some(Met {
        at: at.with_y(ground(at.xz())),
        normal: slope(ground, at.xz()),
    })
}

/// Returns where a glob of `radius` metres that flew from `was` to `now` meets the surface of a solid
/// through the point `point` of unit normal `normal`, if its ball reached it from the outside.
pub fn on_solid(
    (was, now): (Vec3, Vec3),
    radius: f32,
    (point, normal): (Vec3, Vec3),
) -> Option<Met> {
    let (before, after) = ((was - point).dot(normal), (now - point).dot(normal));
    if after > radius || before < -radius {
        return None;
    }
    let t = ((before - radius) / (before - after).max(1e-6)).clamp(0.0, 1.0);
    let at = was.lerp(now, t);
    Some(Met {
        at: at - normal * (at - point).dot(normal),
        normal,
    })
}

/// Returns the velocity the spit of a glob flying at `vel` leaves a surface of unit `normal` at: its
/// flight mirrored off the surface, slowed to [`REBOUND`] of it.
pub fn rebound(vel: Vec3, normal: Vec3) -> Vec3 {
    let into = vel.dot(normal).min(0.0);
    (vel - normal * 2.0 * into) * REBOUND
}

//! The hold of the ground: the last guard of a body that walks, after its mind chose its way. Whatever
//! it was asked, it does not go up or down ground steeper than it walks.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use crate::life::body::{Body, slope};

/// Returns the slope of `ground` at `p` as its uphill gradient, rise over run, read over `span` metres.
fn gradient(ground: &dyn Fn(Vec2) -> f32, p: Vec2, span: f32) -> Vec2 {
    let dx = ground(p + Vec2::X * span) - ground(p - Vec2::X * span);
    let dz = ground(p + Vec2::Y * span) - ground(p - Vec2::Y * span);
    Vec2::new(dx, dz) / (2.0 * span)
}

/// Returns `velocity` of a body of `body` at `at` held to the ground it can walk. Where the ground one
/// stride ahead is steeper than [`slope`] allows, the part of the velocity up or down that slope is
/// taken out, so the body follows the foot or the edge of a cliff instead of passing it. A body that
/// already stands on ground too steep may still walk down it, never up.
pub fn hold(velocity: Vec3, at: Vec3, body: &Body, ground: &dyn Fn(Vec2) -> f32) -> Vec3 {
    let limit = slope(body).tan();
    let flat = velocity.xz();
    if !limit.is_finite() || limit <= 0.0 || flat.length() < 1e-4 {
        return velocity;
    }
    let reach = body.height.max(0.1);
    let here = gradient(ground, at.xz(), 0.5 * reach);
    let ahead = gradient(ground, at.xz() + flat.normalize() * reach, 0.5 * reach);
    let kept = match (here.length() > limit, ahead.length() > limit) {
        (true, _) => here
            .try_normalize()
            .map_or(flat, |up| flat - up * flat.dot(up).max(0.0)),
        (false, true) => ahead
            .try_normalize()
            .map_or(flat, |up| flat - up * flat.dot(up)),
        (false, false) => flat,
    };
    Vec3::new(kept.x, velocity.y, kept.y)
}

//! Moving a creature that a collision pushed: its root, its feet and its drawn parts shift together,
//! and a body on the ground is set back on the ground under its new place.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::math::{Parts, grounded};
use crate::fauna::CaveBound;
use crate::fauna::beast::Beast;
use crate::fauna::place::Spot;
use crate::life::body::Body;
use crate::world::Terrain;

/// Applies a net local XZ shift to `beast`, re-grounding grounded locomotion on `terrain` (or
/// clamping to `cave` when subterranean) and shifting its `parts` transforms in lockstep.
pub(super) fn apply_shift(
    (beast, cave): (&mut Beast, Option<&CaveBound>),
    body: &Body,
    terrain: &Terrain,
    mut shift_xz: Vec2,
    parts: &mut Parts,
) {
    if shift_xz.length_squared() <= 1e-8 {
        return;
    }
    let spot = beast.spot;
    if let Some(c) = cave {
        let next = beast.motion.root.at.xz() + shift_xz;
        let off = next - c.center.xz();
        let lim = c.radius.max(0.5);
        if off.length() > lim {
            let clamped = c.center.xz() + off.normalize_or_zero() * lim;
            shift_xz = clamped - beast.motion.root.at.xz();
        }
    }
    let flat = Vec3::new(shift_xz.x, 0.0, shift_xz.y);
    beast.motion.root.at += flat;
    beast.motion.root.place += flat;
    for foot in &mut beast.motion.feet {
        foot.at += flat;
        foot.to += flat;
    }
    let dy = ground_sync((beast, cave), body, terrain, &spot);
    let delta = Vec3::new(shift_xz.x, dy, shift_xz.y);
    for part in beast.parts.iter().flatten() {
        if let Ok(mut place) = parts.get_mut(*part) {
            place.translation += delta;
        }
    }
}

/// Re-grounds a corrected beast on `terrain` (or `cave` floor) when its locomotion uses the surface
/// and returns the vertical root shift applied.
fn ground_sync(
    (beast, cave): (&mut Beast, Option<&CaveBound>),
    body: &Body,
    terrain: &Terrain,
    spot: &Spot,
) -> f32 {
    if !grounded(body.locomotion) {
        return 0.0;
    }
    let base = cave.map_or_else(
        || spot.ground(terrain, beast.motion.root.at.xz()),
        |c| c.floor_y,
    );
    let dy = base - beast.motion.root.floor;
    beast.motion.root.hold.shift(Vec3::X * dy);
    beast.motion.root.floor = base;
    beast.motion.root.at.y = base;
    beast.motion.root.place.y += dy;
    for foot in &mut beast.motion.feet {
        let y = cave.map_or_else(|| spot.ground(terrain, foot.at.xz()), |c| c.floor_y);
        foot.at.y = foot.at.y.max(y);
        foot.to.y = foot.to.y.max(y);
    }
    dy
}

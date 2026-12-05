//! Moving a creature that a collision pushed: its root, its feet, its tail and the other joints of its
//! chains, and its drawn parts shift together, and a body on the ground is set back on the ground under
//! its new place, or on the floor of its cave for one that lives in a cave.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::math::{Parts, grounded};
use crate::fauna::beast::Beast;
use crate::fauna::cave::floor_or;
use crate::life::body::Body;
use crate::world::Terrain;

/// Applies a net local XZ shift to `beast`, re-grounding grounded locomotion on `terrain` (or on the
/// floor of its cave, never pushed out of it) and shifting its `parts` transforms in lockstep.
pub(super) fn apply_shift(
    beast: &mut Beast,
    body: &Body,
    terrain: &Terrain,
    mut shift_xz: Vec2,
    parts: &mut Parts,
) {
    if shift_xz.length_squared() <= 1e-8 {
        return;
    }
    if let Some(c) = beast.cave {
        let from = beast.motion.root.at.xz();
        shift_xz = c.hold(from + shift_xz) - from;
    }
    let flat = Vec3::new(shift_xz.x, 0.0, shift_xz.y);
    beast.motion.root.at += flat;
    beast.motion.root.place += flat;
    slide(beast, flat);
    let dy = ground_sync(beast, body, terrain);
    let delta = Vec3::new(shift_xz.x, dy, shift_xz.y);
    for part in beast.parts.iter().flatten() {
        if let Ok(mut place) = parts.get_mut(*part) {
            place.translation += delta;
        }
    }
}

/// Moves the feet of `beast` and every joint of its strands by `flat`, so its tail goes with its body.
fn slide(beast: &mut Beast, flat: Vec3) {
    for foot in &mut beast.motion.feet {
        foot.at += flat;
        foot.to += flat;
    }
    for strand in &mut beast.motion.strands {
        strand.points.iter_mut().for_each(|p| *p += flat);
    }
}

/// Re-grounds a corrected beast on `terrain` (or the floor of its cave) when its locomotion uses the
/// surface and returns the vertical root shift applied.
fn ground_sync(beast: &mut Beast, body: &Body, terrain: &Terrain) -> f32 {
    if !grounded(body.locomotion) {
        return 0.0;
    }
    let (spot, cave) = (beast.spot, beast.cave);
    let ground = |at: Vec2| floor_or(cave.as_ref(), at, |p| spot.ground(terrain, p));
    let base = ground(beast.motion.root.at.xz());
    let dy = base - beast.motion.root.floor;
    beast.motion.root.hold.shift(Vec3::X * dy);
    beast.motion.root.floor = base;
    beast.motion.root.at.y = base;
    beast.motion.root.place.y += dy;
    for foot in &mut beast.motion.feet {
        let y = ground(foot.at.xz());
        foot.at.y = foot.at.y.max(y);
        foot.to.y = foot.to.y.max(y);
    }
    dy
}

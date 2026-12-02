//! The gusts that roll over the turf: a field of slow noise in chart metres that drifts with the wind. The
//! blades lean further where it is strong and the carpet of the ground brightens there as the blades lie down,
//! both read from the same texel of the light texture, so the waves run on unbroken from the feet to the
//! horizon.

use bevy::prelude::*;

use crate::render::GameCamera;
use crate::space::Anchor;
use crate::wind::Wind;
use crate::world::Terrain;
use crate::world::ground::GUST_AT;
use crate::world::props::PropAssets;

/// Metres after which the gusts repeat: the period of the turf noise, `PERIOD` in `turf.wesl`.
const PERIOD: f32 = 256.0;

/// Share of the strength of the gusts a still day keeps where there is air: the standing breeze.
const BREEZE: f32 = 0.3;

/// Returns the wind of render velocity `velocity` in metres per second along the chart axes of `terrain`, at a
/// camera at render position `eye` and chart position `at` (its `y` the height above the sea).
fn charted(terrain: &Terrain, anchor: &Anchor, (eye, at): (Vec3, Vec3), velocity: Vec3) -> Vec2 {
    let moved = anchor.to_frame(eye + velocity) - anchor.to_frame(eye);
    let base = terrain.embed(at.x, at.y, at.z);
    let x = terrain.embed(at.x + 1.0, at.y, at.z) - base;
    let z = terrain.embed(at.x, at.y, at.z + 1.0) - base;
    let along = |axis: bevy::math::DVec3| (moved.dot(axis) / axis.length_squared()) as f32;
    Vec2::new(along(x), along(z))
}

/// Returns the texel of the gusts: how far they have drifted, `drift`, and how strong `wind` blows them.
fn texel(drift: Vec2, wind: &Wind) -> [u8; 16] {
    let strength = wind.air.min(1.0) * (BREEZE + (1.0 - BREEZE) * wind.strength);
    let mut bytes = [0; 16];
    let numbers = [drift.x, drift.y, strength, 0.0];
    for (slot, number) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(numbers) {
        *slot = number.to_le_bytes();
    }
    bytes
}

/// Drifts the gusts with the wind blowing over the chart at the camera, wrapped to [`PERIOD`], and writes them
/// into their texel of the light texture, in place.
pub fn gust(
    (wind, time): (Res<Wind>, Res<Time>),
    (terrain, anchor): (Res<Terrain>, Res<Anchor>),
    (camera, transforms): (Query<Entity, With<GameCamera>>, TransformHelper),
    (props, mut images): (Res<PropAssets>, ResMut<Assets<Image>>),
    mut drift: Local<Vec2>,
) {
    let pose = camera
        .single()
        .ok()
        .map(|c| transforms.compute_global_transform(c));
    let Some(Ok(pose)) = pose else {
        return;
    };
    let eye = pose.translation();
    let at = terrain.locate(anchor.to_frame(eye));
    let flow = charted(&terrain, &anchor, (eye, at), wind.velocity());
    *drift = (*drift + flow * time.delta_secs()).rem_euclid(Vec2::splat(PERIOD));
    let bytes = texel(*drift, &wind);
    let span = 16 * GUST_AT..16 * (GUST_AT + 1);
    if let Some(mut image) = images.get_mut(&props.place)
        && let Some(slot) = image.data.as_mut().and_then(|data| data.get_mut(span))
    {
        slot.copy_from_slice(&bytes);
    }
}

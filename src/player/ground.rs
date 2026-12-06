//! Ground detection with a shape cast down the local vertical, slope projection and ground snapping.
//!
//! Normals and velocities here are in the upright frame of the body, where +Y is the local up.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{BODY_LENGTH, BODY_RADIUS};
use crate::space::footing;

/// Smallest surface normal height that counts as walkable ground (about 50 degrees), see
/// [`footing::WALKABLE`].
pub(super) const MIN_GROUND_NORMAL: f32 = footing::WALKABLE;

/// Shortest distance below the capsule at which the body still sticks to the ground, see
/// [`footing::SNAP`].
pub(super) const SNAP_DISTANCE: f32 = footing::SNAP;

/// Upward speed above which the body is considered to be leaving the ground.
pub(super) const RISING_SPEED: f32 = 0.5;

/// Gap that is ignored when snapping, so the resting skin never causes motion.
pub(super) const SKIN: f32 = 0.03;

/// Ground found under the capsule.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Ground {
    /// Surface normal at the contact.
    pub(super) normal: Vec3,
    /// Free distance between the capsule and the surface, measured straight down.
    pub(super) gap: f32,
    /// The collider stood on, nothing on the bare ground of the planet.
    pub(super) under: Option<Entity>,
}

/// Casts the capsule down the local vertical and returns the nearest surface within `reach`
/// metres, at least [`SNAP_DISTANCE`].
///
/// When the capsule rests on an edge too steep to stand on, such as the nose of a stair step
/// it walks down from, the ground straight under its centre gives the normal and the gap instead.
/// `tilt` turns the upright frame of the body into render space.
pub(super) fn probe(
    query: &SpatialQuery,
    (collider, transform): (&Collider, &Transform),
    tilt: Quat,
    filter: &SpatialQueryFilter,
    reach: f32,
) -> Option<Ground> {
    let down = Dir3::new(tilt * Vec3::NEG_Y).unwrap_or(Dir3::NEG_Y);
    let hit = query.cast_shape(
        collider,
        transform.translation,
        transform.rotation,
        down,
        &ShapeCastConfig::from_max_distance(reach.max(SNAP_DISTANCE)),
        filter,
    )?;
    let normal = tilt.inverse() * hit.normal1;
    let (normal, gap) = match normal.y < MIN_GROUND_NORMAL || hit.distance <= 1e-4 {
        true => under(query, (transform.translation, tilt), filter, reach)
            .map(|(n, gap)| (n, gap.max(hit.distance)))
            .unwrap_or((normal, hit.distance)),
        false => (normal, hit.distance),
    };
    Some(Ground {
        normal,
        gap,
        under: Some(hit.entity),
    })
}

/// Returns the walkable ground a ray finds straight under the centre `from` of a body that `tilt`
/// turns into render space, within `reach` metres
/// of the soles, with its gap under them: the body that rests on a steep edge stands on it only
/// once its soles reach it, so a slope over a floor never lands it on the floor.
fn under(
    query: &SpatialQuery,
    (from, tilt): (Vec3, Quat),
    filter: &SpatialQueryFilter,
    reach: f32,
) -> Option<(Vec3, f32)> {
    let down = Dir3::new(tilt * Vec3::NEG_Y).unwrap_or(Dir3::NEG_Y);
    let soles = BODY_LENGTH * 0.5 + BODY_RADIUS;
    let ray = query.cast_ray(from, down, soles + reach.max(SNAP_DISTANCE), true, filter)?;
    let normal = tilt.inverse() * ray.normal;
    (normal.y >= MIN_GROUND_NORMAL).then_some((normal, (ray.distance - soles).max(0.0)))
}

/// Keeps the ground only when it is flat enough to stand on and the body is not rising. Ground the
/// body `held` on the last step holds it a few degrees steeper, see [`footing::least`].
pub(super) fn walkable(ground: Option<Ground>, rising: bool, held: bool) -> Option<Ground> {
    let least = footing::least(held);
    ground.filter(|ground| !rising && ground.normal.y >= least)
}

/// Lifts a horizontal velocity straight up or down onto the ground plane of unit `normal` and keeps
/// its speed. The lift keeps the heading seen from above, so laying the result flat again, as the
/// next step does, gives back the same heading: no part of it grows from one step to the next.
pub(super) fn slope_velocity(flat: Vec3, normal: Vec3) -> Vec3 {
    let rise = -(normal.x * flat.x + normal.z * flat.z) / normal.y.max(f32::EPSILON);
    flat.with_y(rise).normalize_or_zero() * flat.length()
}

/// Returns the downward speed that closes a gap to the ground within one step.
pub(super) fn snap_velocity(gap: f32, dt: f32) -> f32 {
    -(gap - SKIN).max(0.0) / dt
}

/// Stops an on-foot collision with an upward-facing slope from converting horizontal speed into
/// extra upward climb: steep unwalkable slopes act as walls when pushed into, and walkable slopes
/// met in the air never lift the body faster than its vertical speed.
pub(super) fn guard_slide(hit: &mut MoveAndSlideHitData, up: Vec3, grounded: bool) {
    let n = *hit.normal;
    let n_up = n.dot(up);
    if n_up <= 0.0 {
        return;
    }
    let v = *hit.velocity;
    let into = v.dot(*n);
    let v_up = v.dot(up);
    let cap = v_up.max(0.0);
    let slide_up = v_up - n_up * into;
    if into >= 0.0 || slide_up <= cap {
        return;
    }
    let n_h = n.reject_from_normalized(up);
    if n_up < MIN_GROUND_NORMAL {
        if let Ok(wall) = Dir3::new(n_h) {
            *hit.normal = wall;
        }
        return;
    }
    let len_sq = n_h.length_squared();
    if !grounded && len_sq > 1e-6 {
        *hit.velocity = v + n_h * ((slide_up - cap) / (n_up * len_sq));
    }
}

/// Returns `at` pulled down to [`SKIN`] above ground that holds a body when a downward cast finds
/// it within `reach` metres, or `None` when the body is already on it, over a drop, or held up by a
/// steep side it touches. The body goes down only as far as its own shape is free to: a centre
/// ray that finds the ground past the steep side of a rock never pulls it through the rock.
pub(super) fn snap(
    query: &SpatialQuery,
    (collider, at, rot): (&Collider, Vec3, Quat),
    tilt: Quat,
    filter: &SpatialQueryFilter,
    reach: f32,
) -> Option<Vec3> {
    let pose = Transform::from_translation(at).with_rotation(rot);
    let ground = probe(query, (collider, &pose), tilt, filter, reach)
        .filter(|g| g.normal.y >= footing::least(true) && g.gap > SKIN && g.gap <= reach)?;
    let down = Dir3::new(tilt * Vec3::NEG_Y).unwrap_or(Dir3::NEG_Y);
    let config = ShapeCastConfig::from_max_distance(ground.gap);
    let free = query.cast_shape(collider, at, rot, down, &config, filter);
    let room = free.map_or(ground.gap, |hit| hit.distance);
    (room > SKIN).then(|| at + down * (room - SKIN))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Slope projection keeps speed, climbs uphill and descends downhill.
    #[test]
    fn slope_projection_keeps_speed() {
        let normal = Vec3::new(-0.5, 0.866, 0.0).normalize();
        let uphill = slope_velocity(Vec3::new(5.0, 0.0, 0.0), normal);
        assert!((uphill.length() - 5.0).abs() < 1e-4);
        assert!(uphill.dot(normal).abs() < 1e-4);
        let downhill = slope_velocity(Vec3::new(-5.0, 0.0, 0.0), normal);
        assert!(uphill.y > 0.0 && downhill.y < 0.0);
        assert_eq!(slope_velocity(Vec3::ZERO, normal), Vec3::ZERO);
    }

    /// Steep ground and rising bodies are never grounded, and tiny gaps need no snap.
    #[test]
    fn walkable_and_snap_rules() {
        let flat = Ground {
            normal: Vec3::Y,
            gap: 0.01,
            under: None,
        };
        let steep = Ground {
            normal: Vec3::new(0.8, 0.6, 0.0),
            gap: 0.0,
            under: None,
        };
        assert!(walkable(Some(flat), false, false).is_some());
        assert!(walkable(Some(flat), true, true).is_none());
        assert!(walkable(Some(steep), false, false).is_none());
        let edge = Ground {
            normal: Vec3::new(0.79, 0.61, 0.0).normalize(),
            ..flat
        };
        assert!(walkable(Some(edge), false, false).is_none());
        assert!(walkable(Some(edge), false, true).is_some());
        assert_eq!(snap_velocity(flat.gap, 0.016), 0.0);
        assert!(snap_velocity(0.3, 0.016) < -10.0);
    }
}

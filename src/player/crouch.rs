//! Crouching: how far the body is down, how slowly it walks there, how far its eyes drop, and
//! the shorter capsule it fits under a low roof with.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::controller::Motion;
use super::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::gear::Gear;

/// Seconds the body takes to go all the way down or all the way up.
const SECONDS: f32 = 0.25;

/// Walking speed of a fully crouched body, as a share of the walking speed standing.
const SPEED_SHARE: f32 = 0.45;

/// Share of the standing height, the capsule from soles to crown, the eyes drop by when fully
/// crouched.
const EYE_SHARE: f32 = 0.35;

/// Returns true when a body may be crouched: it walks on the ground, with no water under it and
/// no flight gear carrying it, so neither swimming, gliding, falling on the boots nor sliding.
pub(super) fn allowed(motion: &Motion, gear: &Gear) -> bool {
    motion.grounded && !motion.swimming && !gear.state.mode.drives()
}

/// Returns how far down a body is after `dt` seconds, `amount` being how far it was, from 0 to
/// 1, when it is `asked` to be down and may be.
pub(super) fn settle(amount: f32, asked: bool, dt: f32) -> f32 {
    let step = dt / SECONDS;
    match asked {
        true => (amount + step).min(1.0),
        false => (amount - step).max(0.0),
    }
}

/// Returns the factor of the walking speed of a body `amount` down, from 0 to 1.
pub(super) fn pace(amount: f32) -> f32 {
    1.0 - (1.0 - SPEED_SHARE) * amount
}

/// Returns how many metres the eyes of a body `amount` down sit under their standing height.
pub(super) fn drop(amount: f32) -> f32 {
    EYE_SHARE * (BODY_LENGTH + 2.0 * BODY_RADIUS) * amount
}

/// Returns the capsule of a body standing, or `low` crouched: as much shorter as the eyes drop,
/// its soles where they were, so it passes under a roof lower than it stands.
pub(super) fn shape(low: bool) -> Collider {
    let shrink = drop(1.0);
    match low {
        false => Collider::capsule(BODY_RADIUS, BODY_LENGTH),
        true => Collider::compound(vec![(
            Vec3::NEG_Y * (0.5 * shrink),
            Quat::IDENTITY,
            Collider::capsule(BODY_RADIUS, BODY_LENGTH - shrink),
        )]),
    }
}

/// Gives a body that crouches the low capsule and one that stands the tall one, and keeps a low
/// body down while the tall one has no room above it: one shape cast a frame, while it is low.
pub(super) fn fit(
    query: SpatialQuery,
    mut commands: Commands,
    mut bodies: Query<(Entity, &Transform, &Collider, &mut Motion), With<Player>>,
) {
    for (entity, transform, collider, mut motion) in &mut bodies {
        let low = collider.shape().as_compound().is_some();
        let filter = SpatialQueryFilter::from_excluded_entities([entity]);
        let config = ShapeCastConfig {
            ignore_origin_penetration: true,
            ..ShapeCastConfig::from_max_distance(drop(1.0))
        };
        let up = Dir3::new(transform.rotation * Vec3::Y).unwrap_or(Dir3::Y);
        let at = (transform.translation, transform.rotation);
        let roofed = low
            && query
                .cast_shape(collider, at.0, at.1, up, &config, &filter)
                .is_some();
        motion.feet.stooped = roofed;
        let want = motion.crouch > 0.0 || roofed;
        if want != low {
            commands.entity(entity).insert(shape(want));
        }
    }
}

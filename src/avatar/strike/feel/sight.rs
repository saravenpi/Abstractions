//! The sight of the local robot: the camera ray through the crosshair, the part of an animal it
//! meets first, and the point a strike aims at. A strike goes where the player points, down to a
//! small animal at the feet, within the reach of the tool; the crosshair reads the same sight.

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

use super::super::super::AvatarPose;
use super::super::super::tune::SOLE_Y;
use super::super::act::{Act, Strike};
use super::super::held::Held;
use super::super::hit::{Bounds, enter};
use super::super::input::Robot;
use super::super::javelin::tune::THROW_SIGHT;
use super::super::javelin::{Planet, far};
use super::super::sense::Parts;
use super::super::solid::Land;
use super::bend::{pivot, reach, shoulder};
use super::body::still;
use super::tune::{AIM_PAD, AIM_SIGHT, GROUND_CLEAR, SURE};
use crate::combat::{Capsule, nearest};
use crate::fauna::Live;
use crate::render::GameCamera;

/// What the crosshair of the local robot points at.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Sight {
    /// The animal and its part under the crosshair, if any.
    pub target: Option<(Entity, Entity)>,
    /// True when that animal is within the reach of the held tool.
    pub reach: bool,
    /// Where a strike aims, in render space, while a tool is held.
    pub point: Option<Vec3>,
}

/// Returns where the ray from `eye` along the unit `dir` leaves the sphere of `radius` about
/// `centre`, or the point of the sphere nearest the ray when the ray misses it ahead.
pub fn exit(eye: Vec3, dir: Vec3, (centre, radius): (Vec3, f32)) -> Vec3 {
    let to = eye - centre;
    let b = to.dot(dir);
    let disc = b * b - (to.length_squared() - radius * radius);
    let far = -b + disc.max(0.0).sqrt();
    if disc >= 0.0 && far > 0.0 {
        return eye + dir * far;
    }
    let near = eye + dir * (-b).max(0.0);
    centre + (near - centre).normalize_or(dir) * radius
}

/// The part of an animal under the crosshair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Under {
    /// The part.
    pub part: Entity,
    /// Its animal.
    pub animal: Entity,
    /// Metres along the ray to where it enters the padded box of the part.
    pub metres: f32,
    /// The point of the hurtbox of the part that faces the ray: where a blow aims.
    pub point: Vec3,
}

/// Returns the point of `capsule` that faces the ray from `eye` along the unit `dir`: on its skin
/// toward the point of the ray nearest its axis, or on its axis when the ray passes through it.
pub fn facing(capsule: &Capsule, (eye, dir): (Vec3, Vec3)) -> Vec3 {
    let far = eye + dir * (capsule.ball().0.distance(eye) + capsule.ball().1);
    let (on_ray, on_axis) = nearest((eye, far), (capsule.from, capsule.to));
    let gap = on_ray - on_axis;
    on_axis + gap.normalize_or(-dir) * gap.length().min(capsule.radius)
}

/// Returns the part among `parts`, each with its animal, placement and box, that the ray from
/// `eye` along the unit `dir` meets first within `far` metres. Each part is padded by `pad` metres,
/// so a small animal near the crosshair is under it, but the blow aims at its hurtbox, not at the
/// padding.
pub fn on_ray<'a>(
    parts: impl Iterator<Item = (Entity, Entity, &'a GlobalTransform, &'a Aabb)>,
    (eye, dir, far): (Vec3, Vec3, f32),
    pad: f32,
) -> Option<Under> {
    let end = eye + dir * far;
    let mut best: Option<(Entity, Entity, f32, GlobalTransform, Aabb)> = None;
    for (part, animal, placed, aabb) in parts {
        if placed.translation().distance(eye) >= far + 2.0 {
            continue;
        }
        let inverse = placed.affine().inverse();
        let scale = placed.scale().abs().max(Vec3::splat(1e-3));
        let bounds = Bounds {
            centre: aabb.center.into(),
            half: aabb.half_extents.into(),
        };
        let (from, to) = (inverse.transform_point3(eye), inverse.transform_point3(end));
        let Some(s) = enter(from, to, &bounds, Vec3::splat(pad) / scale) else {
            continue;
        };
        if best.is_none_or(|(_, _, metres, _, _)| s * far < metres) {
            best = Some((part, animal, s * far, *placed, *aabb));
        }
    }
    best.map(|(part, animal, metres, placed, aabb)| {
        let capsule = Capsule::boxed(&placed, aabb.center.into(), aabb.half_extents.into());
        let point = facing(&capsule, (eye, dir));
        Under {
            part,
            animal,
            metres,
            point,
        }
    })
}

/// Returns the parts of the living animals among `parts`, each with its animal, for [`on_ray`].
fn living<'a>(
    parts: &'a Parts,
    creatures: &'a Query<(), Live>,
) -> impl Iterator<Item = (Entity, Entity, &'a GlobalTransform, &'a Aabb)> {
    parts
        .iter()
        .filter(|(_, _, _, of)| creatures.contains(of.parent()))
        .map(|(part, placed, aabb, of)| (part, of.parent(), placed, aabb))
}

/// Returns true while `act` may still change where a strike aims: before the blow is under way.
fn aiming(act: Act) -> bool {
    matches!(
        act,
        Act::Ready | Act::Windup(_) | Act::Guard(_) | Act::Draw(_)
    )
}

/// Returns the point a strike of `held` in `act` aims at, in the frame of the body placed at
/// `placed`: for a javelin drawn back, the animal `under` the crosshair unless the drawn `land`
/// meets the crosshair ray from `ray` before the ray reaches its padded box, else the point the
/// ray meets on the land; for any other blow, `point`, never into the ground.
fn aimed(
    (held, act): (&Held, Act),
    placed: &GlobalTransform,
    (ray, under, point): ((Vec3, Vec3), Option<(Vec3, f32)>, Vec3),
    (anchor, solid, chunks): &Land,
) -> Vec3 {
    let to_body = placed.affine().inverse();
    if held.thrown() && matches!(act, Act::Draw(_)) {
        let ground = anchor
            .as_deref()
            .zip(solid.as_ref())
            .map(|(anchor, solid)| Planet::new(anchor, solid.solid(), chunks.as_deref()));
        let open = |(_, metres): &(Vec3, f32)| {
            far(ground.as_ref(), ray, Some(*metres)).distance(ray.0) + 0.01 >= *metres
        };
        let thrown = under
            .filter(open)
            .map_or_else(|| far(ground.as_ref(), ray, None), |(at, _)| at);
        return to_body.transform_point3(thrown);
    }
    let local = to_body.transform_point3(point);
    local.with_y(local.y.max(SOLE_Y + GROUND_CLEAR))
}

/// Returns where a blow that reaches `reach` metres from the shoulder aims for an animal at `at`,
/// both in the frame of the body, and whether it surely gets there, within [`SURE`] of the reach:
/// the shoulder is that of the body stooped toward the animal, its legs carrying `still` of the
/// stoop, and an animal out of reach is aimed at as far as the blow goes toward it.
pub fn toward(at: Vec3, reach: f32, still: f32) -> (Vec3, bool) {
    let from = pivot(at, still);
    let gap = at - from;
    (
        from + gap.clamp_length_max(reach),
        gap.length() <= reach * SURE,
    )
}

/// Reads where the crosshair of the local robot points: the animal under it, whether the held tool
/// reaches it, and the point a strike aims at, which the strike of the robot takes until its blow
/// is under way: the hurtbox under the crosshair, or as far toward it as the blow goes. With no
/// animal under it the aim runs along the view to the edge of the reach, so a strike follows the
/// pitch of the camera; it never aims into the ground. A javelin looks for an animal as far as it
/// can be thrown, and drawn back aims as far as the crosshair sees.
pub fn look(
    (robot, camera, land): (Robot, Query<&GlobalTransform, With<GameCamera>>, Land),
    (parts, creatures): (Parts, Query<(), Live>),
    mut bodies: Query<(&GlobalTransform, &mut Strike, &Held, Option<&AvatarPose>)>,
    mut sight: ResMut<Sight>,
) {
    let found = robot.body().and_then(|body| bodies.get_mut(body).ok());
    let (Some((placed, mut strike, held, pose)), Ok(eye)) = (found, camera.single()) else {
        sight.set_if_neq(Sight::default());
        return;
    };
    let reach = reach(held);
    let (origin, dir) = (eye.translation(), eye.forward().as_vec3());
    let sees = [AIM_SIGHT, THROW_SIGHT][usize::from(held.thrown())];
    let target = on_ray(living(&parts, &creatures), (origin, dir, sees), AIM_PAD);
    let to_body = placed.affine().inverse();
    let still = still(&pose.copied().unwrap_or_default());
    let aimed_at = target.map(|under| toward(to_body.transform_point3(under.point), reach, still));
    let point = aimed_at.map_or_else(
        || exit(origin, dir, (placed.transform_point(shoulder()), reach)),
        |(local, _)| placed.transform_point(local),
    );
    sight.set_if_neq(Sight {
        target: target.map(|under| (under.animal, under.part)),
        reach: aimed_at.is_some_and(|(_, reach)| reach),
        point: Some(point),
    });
    if held.out && aiming(strike.act) {
        let ray = (
            (origin, dir),
            target.map(|under| (under.point, under.metres)),
            point,
        );
        strike.aim = Some(aimed((held, strike.act), placed, ray, &land));
    }
}

//! Ranged blows of the reach matrix: a round of each gun or an arrow of the bow, aimed by the
//! crosshair and flown from the muzzle frame by frame as it falls, and a javelin thrown at the point
//! the crosshair picked and flown frame by frame over the ground, in the order the systems of the
//! game take them.

use bevy::prelude::*;

use super::super::super::tune::SOLE_Y;
use super::super::feel::sight::on_ray;
use super::super::feel::tune::AIM_PAD;
use super::super::held::Held;
use super::super::javelin::launch;
use super::super::javelin::tune::THROW_SIGHT;
use super::super::solid::Meets;
use super::super::stage::Plane;
use super::super::throw::{Flown, flown};
use super::stage::Animal;
use crate::combat::{Capsule, sweep};
use crate::craft::gun::GunKind;
use crate::craft::gun::shoot::flight;
use crate::craft::gun::sight::{aimed, lofted, target};

/// Seconds of one frame: sixty a second.
const DT: f32 = 1.0 / 60.0;

/// The pad of a round against the hurtboxes, as the tracer takes it, in metres.
const ROUND_PAD: f32 = 0.14;

/// Where the grip of a javelin drawn back sits, in the frame of the robot.
const DRAWN_GRIP: Vec3 = Vec3::new(0.28, 0.47, 0.22);

/// Returns the flat ground the robot stands on.
fn ground() -> Plane {
    Plane {
        at: Vec3::Y * SOLE_Y,
        normal: Vec3::Y,
    }
}

/// Returns where the segment `(a, b)` first meets one of `boxes` padded by `pad`, nearest `a`.
fn met(boxes: &[Capsule], (a, b): (Vec3, Vec3), pad: f32) -> Option<Vec3> {
    boxes
        .iter()
        .filter_map(|c| sweep([a, b], [a, b], c, pad).map(|contact| contact.at))
        .min_by(|x, y| x.distance(a).total_cmp(&y.distance(a)))
}

/// Returns true when a round of `kind` at full power, fired from `muzzle` with the crosshair of the
/// view `(eye, dir)` on `animal`, strikes it: it leaves raised to fall onto the point the view aims
/// at, as the gun aims it, and flies frame by frame, falling as the tracer does, until it meets the
/// animal or the ground.
pub fn shot(kind: GunKind, view: (Vec3, Vec3), muzzle: Vec3, animal: &Animal) -> bool {
    let boxes = animal.capsules();
    let floor = ground();
    let point = aimed(view, |a, b| {
        let wall = floor.meet(a, b).map(|touch| touch.at);
        met(&boxes, (a, wall.unwrap_or(b)), 0.0).or(wall)
    });
    let (speed, drop) = flight(kind, 1.0);
    let way = lofted(muzzle, target(muzzle, point, view), (speed, drop, Vec3::Y));
    let (mut at, mut velocity) = (muzzle, way * speed);
    for _ in 0..120 {
        velocity -= Vec3::Y * drop * DT;
        let next = at + velocity * DT;
        let end = floor.meet(at, next).map_or(next, |touch| touch.at);
        if met(&boxes, (at, end), ROUND_PAD).is_some() {
            return true;
        }
        if end != next {
            return false;
        }
        at = next;
    }
    false
}

/// Returns the point a drawn javelin aims at with the crosshair of the view `(eye, dir)` on
/// `animal`: the animal under the crosshair, else the ground.
fn sighted((eye, dir): (Vec3, Vec3), animal: &Animal) -> Vec3 {
    let parts = animal
        .parts
        .iter()
        .map(|(placed, aabb)| (Entity::PLACEHOLDER, Entity::PLACEHOLDER, placed, aabb));
    let under = on_ray(parts, (eye, dir, THROW_SIGHT), AIM_PAD).map(|under| under.point);
    let end = under.unwrap_or(eye + dir * THROW_SIGHT);
    ground().meet(eye, end).map_or(end, |touch| touch.at)
}

/// Returns true when the javelin `held`, thrown at full draw with the crosshair of `view` on
/// `animal`, strikes it, flown frame by frame as the game flies it from the hand.
pub fn thrown(held: &Held, view: (Vec3, Vec3), animal: &Animal) -> bool {
    let boxes = animal.capsules();
    let air = (held.throw.launch, Vec3::NEG_Y * 9.81, held.throw.drag);
    let (tip, way) = launch(DRAWN_GRIP, sighted(view, animal), held.build.reach(), air);
    let pad = held.build.head.width() / 2.0;
    let prey = |a: Vec3, b: Vec3| {
        met(&boxes, (a, b), pad).map(|at| (Entity::PLACEHOLDER, Entity::PLACEHOLDER, at))
    };
    let air = (Vec3::NEG_Y * 9.81, held.throw.drag, DT);
    let (mut start, mut at, mut velocity) = (DRAWN_GRIP, tip, way * held.throw.launch);
    for _ in 0..240 {
        match flown([start, at, velocity], air, &ground(), prey) {
            Flown::Animal(..) => return true,
            Flown::Ground(_) => return false,
            Flown::Air(to, next) => (start, at, velocity) = (to, to, next),
        }
    }
    false
}

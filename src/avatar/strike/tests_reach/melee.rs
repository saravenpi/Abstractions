//! A melee blow of the reach matrix: the crosshair picks the aim as the sight of the robot does,
//! then the strike runs frame by frame from the click through the swing, its blade placed through
//! the rig as the drawn tool is, and swept against the hurtboxes of the animal as the sense does.

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

use super::super::super::AvatarPose;
use super::super::super::pose::Pose;
use super::super::super::rig::{Seg, globals};
use super::super::super::tune::{SHOULDER, SOLE_Y};
use super::super::act::{Act, Ask, Strike};
use super::super::feel::bend::{reach, shoulder};
use super::super::feel::sight::{exit, on_ray, toward};
use super::super::feel::tune::{AIM_PAD, AIM_SIGHT, GROUND_CLEAR};
use super::super::held::Held;
use super::super::hit::{Bounds, stroke, touch};
use super::super::layer::{Layer, posed};
use super::super::moves::{Context, advance};
use super::super::show::grip;
use super::super::tune::REACH_PAD;
use super::stage::Animal;

/// Seconds of one frame: sixty a second.
const DT: f32 = 1.0 / 60.0;

/// Returns the point a strike of `held` aims at, in the frame of the robot, with the crosshair of
/// the camera at `eye` looking along `dir` and `animal` ahead, as the sight of the robot picks it,
/// and whether the sight says the tool reaches the animal.
pub fn aim(held: &Held, (eye, dir): (Vec3, Vec3), animal: &Animal) -> (Vec3, bool) {
    let reach = reach(held);
    let parts = animal
        .parts
        .iter()
        .map(|(placed, aabb)| (Entity::PLACEHOLDER, Entity::PLACEHOLDER, placed, aabb));
    let target = on_ray(parts, (eye, dir, AIM_SIGHT), AIM_PAD);
    let (point, near) = target.map_or_else(
        || (exit(eye, dir, (shoulder(), reach)), false),
        |under| toward(under.point, reach, 1.0),
    );
    (point.with_y(point.y.max(SOLE_Y + GROUND_CLEAR)), near)
}

/// Returns the grip and the tip of the tool `held` posed by `layer`, and the right shoulder it
/// swings about, in the frame of the robot.
fn blade(held: &Held, layer: &Layer) -> ([Vec3; 2], Vec3) {
    let bones = globals(&layer.apply(Pose::default()));
    let (at, axis) = grip(&bones, layer, true);
    let shoulder = bones[Seg::Torso as usize].transform_point(Vec3::from_array(SHOULDER));
    ([at, at + axis * held.build.reach()], shoulder)
}

/// Returns the place and the box of every part of `animal`, as the sense reads them.
fn bounds(animal: &Animal) -> Vec<(GlobalTransform, Bounds)> {
    let bounds = |aabb: &Aabb| Bounds {
        centre: aabb.center.into(),
        half: aabb.half_extents.into(),
    };
    animal.parts.iter().map(|(p, a)| (*p, bounds(a))).collect()
}

/// Returns true when the first light blow of `held`, aimed at `aim` by a robot standing still and
/// started by a click as the game starts it, meets `animal` during its swing, swept as the game
/// sweeps it.
pub fn swung(held: &Held, aim: Vec3, animal: &Animal) -> bool {
    let boxes = bounds(animal);
    let pad = (held.build.head.size() / 2.0).max(REACH_PAD);
    let (pose, mut strike) = (AvatarPose::default(), Strike::default());
    strike.aim = Some(aim);
    let mut layer = posed(&strike, held, &pose, (&Layer::default(), DT));
    let (first, shoulder) = blade(held, &layer);
    (strike.blade, strike.shoulder) = ([first; 2], [shoulder; 2]);
    for frame in 0..240 {
        let ask = Ask {
            strike: frame == 0,
            ..default()
        };
        advance(&mut strike, held, &ask, Context::default(), DT);
        layer = posed(&strike, held, &pose, (&layer, DT));
        let (now, shoulder) = blade(held, &layer);
        strike.blade = [now, strike.blade[0]];
        strike.shoulder = [shoulder, strike.shoulder[0]];
        let swept = stroke(&strike, held, &GlobalTransform::IDENTITY);
        let met = |(p, b): &(GlobalTransform, Bounds)| touch(&swept, p, b, pad).is_some();
        match strike.act {
            Act::Swing(_) if boxes.iter().any(met) => return true,
            Act::Recover(_) => return false,
            _ => {}
        }
    }
    false
}

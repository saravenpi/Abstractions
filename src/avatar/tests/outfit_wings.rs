//! The backpack and the wingsuit: the fabric stretched between the arms, the body and the legs
//! never passes through the largest backpack, in flight or on the way into and out of it.

use bevy::prelude::*;

use super::{clocks, scene};
use crate::avatar::blend::pose_of;
use crate::avatar::clock::Clock;
use crate::avatar::mesh::bag;
use crate::avatar::rig::{Seg, globals};
use crate::avatar::tune::FLUTTER;
use crate::avatar::wing::{Panel, fan, rim};
use crate::avatar::{AvatarPose, Mode};
use crate::craft::matter::Bag;
use crate::skin::rig::{inside, pieces};

/// The modes the wings are out in, unfold in or fold in: flight, the falls it starts from and
/// the ground it ends on.
const MODES: [Mode; 8] = [
    Mode::Glide,
    Mode::Fly,
    Mode::Fall,
    Mode::BootFall,
    Mode::Land,
    Mode::Idle,
    Mode::Walk,
    Mode::Run,
];

/// Points per edge a triangle of fabric is sampled at.
const GRAIN: usize = 8;

/// Returns points spread over the triangle `tri`, its corners and edges included.
fn spread([a, b, c]: [Vec3; 3]) -> Vec<Vec3> {
    let step = 1.0 / GRAIN as f32;
    let row = |i: usize| (0..=GRAIN - i).map(move |j| (i as f32 * step, j as f32 * step));
    let grid = (0..=GRAIN).flat_map(row);
    grid.map(|(u, v)| a + (b - a) * u + (c - a) * v).collect()
}

/// Returns points over the three panels of fabric, fully stretched and bulging both ways, of a
/// body in `mode` at the strength `k` and the instant `clock`, in the frame of its torso.
fn cloth(mode: Mode, k: f32, clock: &Clock) -> Vec<Vec3> {
    let input = AvatarPose {
        wings: 1.0,
        ..scene(mode, k)
    };
    let joints = globals(&pose_of(mode, &input, clock));
    let torso = joints[Seg::Torso as usize].compute_affine().inverse();
    let bulges = Panel::ALL
        .into_iter()
        .flat_map(|p| [(p, -FLUTTER.1), (p, FLUTTER.1)]);
    let fabric = bulges.flat_map(|(panel, bulge)| fan(&rim(panel, &joints, 1.0), bulge));
    let points = fabric.flat_map(spread);
    points.map(|p| torso.transform_point3(p)).collect()
}

/// No point of the stretched fabric is inside a shape of the largest backpack, in any mode the
/// wings can be out in, at any strength and instant sampled.
#[test]
fn the_wings_never_cross_the_backpack() {
    let pack = bag(Bag::Expedition);
    let shapes = pieces(&pack);
    let low = pack.points().fold(Vec3::MAX, Vec3::min);
    let high = pack.points().fold(Vec3::MIN, Vec3::max);
    let held = |p: Vec3| {
        let boxed = p.cmpge(low).all() && p.cmple(high).all();
        boxed && shapes.iter().any(|shape| inside(shape, p))
    };
    let instants: Vec<Clock> = clocks().into_iter().step_by(6).collect();
    for (mode, k) in MODES
        .into_iter()
        .flat_map(|m| [0.0, 0.5, 1.0].map(|k| (m, k)))
    {
        for clock in &instants {
            let crossed = cloth(mode, k, clock).into_iter().find(|p| held(*p));
            assert!(
                crossed.is_none(),
                "{mode:?} at {k}: the fabric is inside the backpack at {crossed:?}"
            );
        }
    }
}

//! The marks of an ailment on an animal, a few times a second while it lasts: green drops fall from
//! a poisoned body, orange flecks rise from a burning one, violet motes drift up from a sleeping one
//! and white sparks jump from a stunned one. They are flecks of the pool of `crate::effects`, thrown
//! from the top of a part of the body.

use std::time::Duration;

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use super::Fling;
use crate::combat::Ailing;
use crate::condition::luck;
use crate::screens::playing;

/// Seconds between two marks of the same ailment.
const EVERY: f32 = 0.2;

/// Linear RGB of the drops of poison, the flecks of fire, the motes of sleep and the sparks of shock.
const TINTS: [[f32; 3]; 4] = [
    [0.42, 0.9, 0.12],
    [1.0, 0.25, 0.04],
    [0.62, 0.45, 1.0],
    [0.9, 0.95, 1.0],
];

/// Speed each mark leaves the body at, in metres per second along the up of the body: a drop
/// falls, a fleck rises fast, a mote drifts, a spark jumps.
const SPEEDS: [f32; 4] = [-0.4, 2.2, 0.5, 1.4];

/// Speed each mark spreads sideways at, in metres per second.
const SPREAD: [f32; 4] = [0.2, 0.5, 0.3, 2.5];

/// The ailing animals with the parts they are drawn with.
type Sick<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Ailing,
        &'static GlobalTransform,
        &'static Children,
    ),
>;

/// Registers the marks of ailments: only while an animal has one, a few times a second.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Fling>().add_systems(
        Update,
        mark.run_if(any_with_component::<Ailing>)
            .run_if(on_timer(Duration::from_secs_f32(EVERY)))
            .run_if(playing),
    );
}

/// Returns which of the four marks `ail` shows, in the order of [`TINTS`].
fn shown(ail: &Ailing) -> [bool; 4] {
    [
        ail.poison > 0.0,
        ail.burn > 0.0,
        ail.sleep > 0.0,
        ail.stun > 0.0,
    ]
}

/// Throws one mark of each ailment of every ailing animal from the top of one of its parts, a
/// different part each time.
pub fn mark(
    sick: Sick,
    parts: Query<(&GlobalTransform, &Aabb)>,
    time: Res<Time>,
    mut flings: MessageWriter<Fling>,
) {
    let tick = (time.elapsed_secs() / EVERY) as u32;
    for (entity, ail, body, children) in &sick {
        let seed = entity.index_u32() ^ tick.wrapping_mul(0x9e37_79b9);
        let pick = children.get(seed as usize % children.len().max(1));
        let Some((placed, bounds)) = pick.and_then(|child| parts.get(*child).ok()) else {
            continue;
        };
        let up = body.up().as_vec3();
        let top = placed.transform_point(Vec3::from(bounds.center)) + up * bounds.half_extents.y;
        let (u, v) = up.any_orthonormal_pair();
        for (k, _) in shown(ail).iter().enumerate().filter(|(_, on)| **on) {
            let side = luck(seed ^ k as u32) * std::f32::consts::TAU;
            let across = (u * side.cos() + v * side.sin()) * SPREAD[k];
            flings.write(Fling {
                at: top,
                velocity: up * SPEEDS[k] + across,
                radius: 0.025,
                colour: TINTS[k],
                wet: k == 0,
                tag: None,
                ground: None,
            });
        }
    }
}

//! The stations in the world: which one the robot stands at, the workshop of the home base or a
//! placed workbench, the interact key that opens the workshop screen there, and the mesh of the
//! workbench.

use abstractions_net::chest::PlaceableKind;
use bevy::prelude::*;

use super::open::{Viewers, aimed};
use super::show::PropEntity;
use crate::craft::build::station::{Station, WORKSHOP_REACH, in_reach};
use crate::craft::gun::mesh::{Tri, push_box};
use crate::craft::ui::Workshop;
use crate::home::Base;
use crate::player::{Interact, Player, Verb};
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Frame, Placed};

/// Linear RGB of the top, the legs, the shelf, the vise and the mallet of the workbench.
const TONES: [[f32; 3]; 5] = [
    [0.56, 0.36, 0.17],
    [0.38, 0.22, 0.10],
    [0.46, 0.27, 0.12],
    [0.18, 0.19, 0.22],
    [0.76, 0.58, 0.18],
];

/// The station the robot stands at, as the sweep last found it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Near {
    /// The station in reach, or nothing away from every station.
    pub station: Option<Station>,
    /// True when the interact key asked for the workshop at a station: the screen opens on its
    /// Workshop tab, then clears this.
    pub asked: bool,
}

/// Run condition: the robot stands at a station.
pub(super) fn at_station(near: Res<Near>) -> bool {
    near.station.is_some()
}

/// Returns the flat-shaded triangles of the workbench, `1.10 x 0.85 x 0.60` m around its centre:
/// a plank top on four legs, a shelf, an iron vise and a brass mallet.
pub fn bench_tris() -> Vec<Tri> {
    let mut tris = Vec::with_capacity(96);
    let mut slab = |lo: [f32; 3], hi: [f32; 3], tone: usize| {
        push_box(&mut tris, Vec3::from(lo), Vec3::from(hi), TONES[tone]);
    };
    slab([-0.55, 0.345, -0.30], [0.55, 0.425, 0.30], 0);
    for (x, z) in [(-0.53, -0.28), (0.45, -0.28), (0.45, 0.20), (-0.53, 0.20)] {
        slab([x, -0.425, z], [x + 0.08, 0.345, z + 0.08], 1);
    }
    slab([-0.47, -0.20, -0.24], [0.47, -0.16, 0.24], 2);
    slab([0.30, 0.425, -0.10], [0.46, 0.52, 0.06], 3);
    slab([-0.35, 0.425, 0.05], [-0.20, 0.47, 0.13], 4);
    tris
}

/// Returns true when the frame position `me` stands at the workshop of `base`, which is only
/// read while the anchor is the round surface of its planet.
fn at_home(me: bevy::math::DVec3, anchor: &Anchor, base: Option<&Base>) -> bool {
    base.is_some_and(|base| {
        anchor.frame == Frame::Surface(base.body)
            && !anchor.flat
            && base.at_workshop(me, WORKSHOP_REACH)
    })
}

/// Finds the station the robot stands at and writes it to [`Near`] when it changed.
pub(super) fn sense(
    anchor: Res<Anchor>,
    base: Option<Res<Base>>,
    robot: Query<&Transform, With<Player>>,
    props: Query<(&PropEntity, &Placed)>,
    mut near: ResMut<Near>,
) {
    let found = robot.single().ok().and_then(|at| {
        let me = anchor.to_frame(at.translation);
        let benches = props
            .iter()
            .filter(|(prop, _)| prop.kind == PlaceableKind::Workbench)
            .map(|(_, placed)| placed.pos);
        in_reach(me, at_home(me, &anchor, base.as_deref()), benches)
    });
    if near.station != found {
        near.station = found;
    }
}

/// Offers [`Verb::Open`] on the workshop the robot stands at, or on the workbench it looks at, and
/// opens the workshop screen on its Workshop tab when the interact key is pressed.
pub(super) fn offer(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (camera, player): Viewers,
    props: Query<(&PropEntity, &GlobalTransform)>,
    (mut interact, mut near): (ResMut<Interact>, ResMut<Near>),
    mut next: ResMut<NextState<Workshop>>,
) {
    let Some(station) = near.station else {
        return;
    };
    let (Ok(eye), Ok(me)) = (camera.single(), player.single()) else {
        return;
    };
    let looked = aimed(eye, me.translation, &props, PlaceableKind::Workbench).is_some();
    if station == Station::Workbench && !looked {
        return;
    }
    let thing = station.name();
    interact.offer(Verb::Open, thing);
    let key = settings.controls.keys.ship.board;
    let mine = interact.chosen().is_some_and(|offer| offer.thing == thing);
    if mine && interact.pressed(Verb::Open, &keys, key) {
        near.asked = true;
        next.set(Workshop::Open);
    }
}

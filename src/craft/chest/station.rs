//! The stations in the world: which one the robot aims at, the workshop of the home base or a
//! placed workbench, the interact key that opens the workshop screen there, and the mesh of the
//! workbench.

use abstractions_net::chest::PlaceableKind;
use bevy::prelude::*;

use super::show::PropEntity;
use crate::craft::build::station::Station;
use crate::craft::gun::mesh::{Tri, push_box};
use crate::craft::ui::Workshop;
use crate::home::{Base, Fixture};
use crate::player::{Aimable, Aimed, Interact, Player, Verb};
use crate::settings::{Persistent, Settings};
use crate::space::Anchor;

/// Linear RGB of the top, the legs, the shelf, the vise and the mallet of the workbench.
const TONES: [[f32; 3]; 5] = [
    [0.56, 0.36, 0.17],
    [0.38, 0.22, 0.10],
    [0.46, 0.27, 0.12],
    [0.18, 0.19, 0.22],
    [0.76, 0.58, 0.18],
];

/// The station the robot aims at, as the sweep last found it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Near {
    /// The station aimed at, or nothing when the robot aims at none.
    pub station: Option<Station>,
    /// True when the interact key asked for the workshop at a station: the screen opens on its
    /// Workshop tab, then clears this.
    pub asked: bool,
}

/// Run condition: the robot aims at a station.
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

/// Returns true when the robot stands inside the habitat of the base: the workshop is used from
/// there only, never through a window.
fn indoors(
    anchor: Option<&Anchor>,
    base: Option<&Base>,
    robot: &Query<&Transform, With<Player>>,
) -> bool {
    let (Some(anchor), Some(base), Ok(at)) = (anchor, base, robot.single()) else {
        return false;
    };
    base.shelters(anchor, at.translation)
}

/// Returns the station `thing` is: the workshop of the home base when the robot stands `inside`,
/// a placed workbench, or nothing.
fn station(thing: Entity, (fixtures, props): Stations, inside: bool) -> Option<Station> {
    if fixtures
        .get(thing)
        .is_ok_and(|fixture| *fixture == Fixture::Workshop)
    {
        return inside.then_some(Station::Workshop);
    }
    let bench = props
        .get(thing)
        .ok()
        .filter(|prop| prop.kind == PlaceableKind::Workbench);
    bench.map(|_| Station::Workbench)
}

/// The fixtures of the habitat and the placed props, among which the stations are.
type Stations<'a, 'w, 's> = (
    &'a Query<'w, 's, &'static Fixture>,
    &'a Query<'w, 's, &'static PropEntity>,
);

/// Finds the station the robot aims at and writes it to [`Near`] when it changed. While the
/// workshop screen is open, the station it was opened at stays.
pub(super) fn sense(
    (aimed, screen): (Res<Aimed>, Option<Res<State<Workshop>>>),
    (anchor, base): (Option<Res<Anchor>>, Option<Res<Base>>),
    robot: Query<&Transform, With<Player>>,
    (fixtures, props): (Query<&Fixture>, Query<&PropEntity>),
    mut near: ResMut<Near>,
) {
    if crate::craft::ui::shown(screen) {
        return;
    }
    let inside = indoors(anchor.as_deref(), base.as_deref(), &robot);
    let found = aimed
        .entity
        .and_then(|thing| station(thing, (&fixtures, &props), inside));
    if near.station != found {
        near.station = found;
    }
}

/// Offers [`Verb::Open`] on the workshop or the workbench the robot aims at, and opens the
/// workshop screen on its Workshop tab when the interact key is pressed.
pub(super) fn offer(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (mut interact, mut near): (ResMut<Interact>, ResMut<Near>),
    mut next: ResMut<NextState<Workshop>>,
) {
    let Some(station) = near.station else {
        return;
    };
    interact.offer(Verb::Open, station.name());
    if interact.pressed(Verb::Open, &keys, settings.controls.keys.ship.board) {
        near.asked = true;
        next.set(Workshop::Open);
    }
}

/// Makes each placed chest and workbench a thing to aim at, which opens it. A torch is not.
pub(super) fn aimable(add: On<Add<PropEntity>>, props: Query<&PropEntity>, mut commands: Commands) {
    if props
        .get(add.entity)
        .is_ok_and(|prop| prop.kind != PlaceableKind::Torch)
    {
        commands.entity(add.entity).insert(Aimable::new(Verb::Open));
    }
}

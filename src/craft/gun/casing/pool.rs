//! The pool of casings in the world: made once, thrown at each shot of a gun with a port, the shots
//! of the other players included, and flown over the ground of the planet until they are spent.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::ShotFired;
use super::super::tune::{CASING_SIZE, CASINGS};
use super::fly::{Casing, oldest, spent, step, thrown};
use super::port;
use crate::screens::Screen;
use crate::space::{Anchor, Rebased, altitude, local_gravity, up};
use crate::world::Terrain;

/// How many casings fly or lie now.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Casings {
    /// Casings that fly or lie.
    pub live: usize,
}

/// Run condition: some casing flies or lies.
pub fn lying(casings: Option<Res<Casings>>) -> bool {
    casings.is_some_and(|c| c.live > 0)
}

/// Makes the brass casings when gameplay starts, unless they exist: hidden free entities in render
/// space that follow the rebases of the anchor.
pub fn spawn(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    existing: Query<(), With<Casing>>,
) {
    if !existing.is_empty() {
        return;
    }
    commands.insert_resource(Casings::default());
    let mesh = meshes.add(Cylinder::new(CASING_SIZE.0, CASING_SIZE.1));
    let brass = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.62, 0.42, 0.12),
        metallic: 0.9,
        perceptual_roughness: 0.35,
        ..default()
    });
    for _ in 0..CASINGS {
        commands.spawn((
            Casing::default(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(brass.clone()),
            Transform::default(),
            Visibility::Hidden,
            Rebased,
            NotShadowCaster,
            DespawnOnEnter(Screen::Title),
        ));
    }
}

/// Throws a casing for every round shot from a gun with a port, into a free slot or the oldest.
pub fn eject(
    mut shots: MessageReader<ShotFired>,
    anchor: Option<Res<Anchor>>,
    mut casings: ResMut<Casings>,
    mut slots: Query<(&mut Casing, &mut Transform, &mut Visibility)>,
) {
    for shot in shots.read() {
        let Some(back) = port(shot.kind) else {
            continue;
        };
        let lift = anchor.as_deref().map_or(Vec3::Y, |a| up(a, shot.origin));
        let seed = shot.origin.x.to_bits() ^ shot.dir.y.to_bits();
        let (at, casing) = thrown((shot.origin, shot.dir, lift), back, seed);
        let slot = oldest(slots.iter().map(|(c, ..)| c.live.then_some(c.age)));
        let Some((mut was, mut place, mut shown)) = slots.iter_mut().nth(slot) else {
            continue;
        };
        if !was.live {
            casings.live += 1;
        }
        *was = casing;
        *place = Transform::from_translation(at).looking_to(shot.dir.cross(lift), lift);
        *shown = Visibility::Inherited;
    }
}

/// Returns the up, the gravity and the height over the ground or the sea of the render position
/// `at` of a casing on the planet of `terrain`.
fn ground(anchor: &Anchor, terrain: &Terrain, at: Vec3) -> (Vec3, Vec3, f32) {
    let globe = terrain.globe();
    let chart = terrain.locate(anchor.to_frame(at));
    let floor = terrain.height(chart.x, chart.z).max(globe.sea_level());
    let clearance = altitude(anchor, globe, at) - floor - CASING_SIZE.0;
    (up(anchor, at), local_gravity(anchor, globe, at), clearance)
}

/// Flies and rests every live casing one frame, and lets go of the spent ones.
pub fn roll(
    time: Res<Time>,
    (anchor, terrain): (Res<Anchor>, Res<Terrain>),
    mut casings: ResMut<Casings>,
    mut slots: Query<(&mut Casing, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (mut casing, mut place, mut shown) in &mut slots {
        if !casing.live {
            continue;
        }
        let world = ground(&anchor, &terrain, place.translation);
        step(&mut casing, &mut place, world, dt);
        if spent(&casing) {
            casing.live = false;
            casings.live = casings.live.saturating_sub(1);
            *shown = Visibility::Hidden;
        }
    }
}

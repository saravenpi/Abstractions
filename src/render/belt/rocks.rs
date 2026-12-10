//! The rocks of the belt near the camera: a small pool of entities that takes the rocks the last
//! query found, each at its true place, size and spin, with the look of its kind, its form and
//! the mesh its distance calls for.

use std::f64::consts::TAU;

use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

#[path = "shape.rs"]
pub(super) mod shape;

use super::Field;
use super::cull::{fade, shown};
use super::form::{FORMS, Form};
use super::material::{RockMaterial, SHADES, look, shade};
use super::tune::{COARSE_LEVEL, DOT_ANGLE, LOD_ANGLE, MAGNITUDE_SIZE, MOST_ROCKS, ROCK_LEVEL};
use crate::render::celestial::smoothstep;
use crate::render::moons::phase;
use crate::render::vantage::Scene;
use crate::screens::Screen;
use crate::universe::hash::Rng;
use crate::universe::{AU, Asteroid, AsteroidKind};

/// Seconds a rock takes to turn once, fastest and slowest: a rubble pile cannot spin faster than
/// about 2.2 hours without flying apart (Pravec and Harris 2000), and most rocks over 1 km turn
/// in 2.5 to 12 hours.
const SPIN: (f64, f64) = (9.0e3, 4.3e4);

/// Number of distinct procedural asteroid meshes in the shared pool.
pub(super) const MESHES: usize = 6;

/// One entity of the rock pool, which draws the rock of that rank among those found.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RockSlot(pub usize);

/// The looks and shapes of the asteroids.
#[derive(Resource, Debug, Clone)]
pub struct RockLook {
    /// Materials of carbonaceous, stony and metallic rock, each in every shade of [`SHADES`].
    materials: [[Handle<RockMaterial>; SHADES.len()]; 3],
    /// Pool of seeded procedural craggy asteroid meshes, of the forms of [`FORMS`] in turn.
    meshes: [Handle<Mesh>; MESHES],
    /// The coarse mesh drawn for a rock too small on screen to show its shape.
    coarse: Handle<Mesh>,
}

/// Returns the seed and form of pool mesh `i`: the forms are dealt out in turn, and the seeds
/// differ, so no two meshes of the pool are alike.
pub(super) fn pool_seed(i: usize) -> (u32, Form) {
    (0xA57E_0001 + i as u32 * 97, FORMS[i % FORMS.len()])
}

/// Builds the pool of [`MESHES`] seeded asteroid meshes and the coarse mesh of the pool's first
/// seed.
fn pool_meshes(meshes: &mut Assets<Mesh>) -> ([Handle<Mesh>; MESHES], Handle<Mesh>) {
    let pool = std::array::from_fn(|i| {
        let (seed, form) = pool_seed(i);
        meshes.add(shape::rock(seed, form, ROCK_LEVEL))
    });
    let coarse = meshes.add(shape::rock(pool_seed(0).0, Form::Rounded, COARSE_LEVEL));
    (pool, coarse)
}

/// Replaces the rock pool when the camera enters another system: [`MOST_ROCKS`] hidden entities
/// backed by a pool of seeded procedural craggy asteroid meshes and their coarse mesh.
pub(super) fn spawn(
    mut commands: Commands,
    old: Query<Entity, With<RockSlot>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RockMaterial>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let (pool, coarse) = pool_meshes(&mut meshes);
    let looks = [
        AsteroidKind::Carbon,
        AsteroidKind::Stony,
        AsteroidKind::Metal,
    ]
    .map(|kind| SHADES.map(|brightness| materials.add(look(kind, brightness))));
    for rank in 0..MOST_ROCKS {
        commands.spawn((
            RockSlot(rank),
            Mesh3d(pool[rank % MESHES].clone()),
            MeshMaterial3d(looks[0][0].clone()),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NoAutoAabb,
            DespawnOnEnter(Screen::Title),
        ));
    }
    commands.insert_resource(RockLook {
        materials: looks,
        meshes: pool,
        coarse,
    });
}

/// Returns whether a rock `diameter` metres across, seen from `distance` metres away, subtends
/// less than [`LOD_ANGLE`] radians of its radius, so its coarse mesh serves.
pub(super) fn is_far(diameter: f64, distance: f64) -> bool {
    0.5 * diameter < LOD_ANGLE * distance
}

/// Returns the angular radius in radians a rock at `at` is drawn with at least, seen from `eye`:
/// a dot when its apparent magnitude is within [`super::tune::FAINTEST`], scaled by how much of
/// its lit side it shows and faded out over the last [`super::tune::FADE_BAND`] magnitudes, and
/// nothing past the limit.
fn dot(rock: &Asteroid, at: DVec3, eye: DVec3) -> f64 {
    let albedo = rock.kind.albedo();
    let absolute = 5.0 * (MAGNITUDE_SIZE / (rock.diameter * albedo.sqrt())).log10();
    let seen = absolute + 5.0 * (at.length() / AU * at.distance(eye) / AU).log10();
    let lit = smoothstep(0.1, 0.5, phase(at, eye));
    DOT_ANGLE * f64::from(lit) * fade(seen)
}

/// Static deterministic spin, orientation and triaxial shape cached per visible asteroid.
#[derive(Debug, Clone, Copy)]
pub(super) struct RockSpin {
    /// Unit spin axis in world space.
    axis: DVec3,
    /// Rotation period in seconds.
    period: f64,
    /// Turn of the body off its mesh axes, so each rock of one form lies differently.
    orient: DQuat,
    /// Triaxial scale proportions.
    shape: Vec3,
}

/// Computes the deterministic spin axis, period, orientation and triaxial proportions of `rock`.
pub(super) fn spin_of(rock: &Asteroid) -> RockSpin {
    let mut rng = Rng::new(rock.id.key ^ 0x5EED);
    let axis = DVec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.5).normalize();
    let period = rng.range(SPIN.0, SPIN.1);
    let turned = DVec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    );
    let orient = DQuat::from_axis_angle(turned.normalize_or(DVec3::X), rng.range(0.0, TAU));
    let shape = Vec3::new(1.0, rng.range(0.6, 0.9) as f32, rng.range(0.5, 0.8) as f32);
    RockSpin {
        axis,
        period,
        orient,
        shape,
    }
}

/// Returns the pose of `rock` for the camera of `scene`: at its true place, turned on its own
/// axis, at its true size, stretched into the elongated shape rocks have, or grown to a dot.
/// Nothing when the rock is not [`shown`].
fn pose(rock: &Asteroid, spin: &RockSpin, scene: &Scene) -> Option<Transform> {
    let observer = &scene.vantage.observer;
    let at = rock.orbit.position(scene.clock.seconds);
    let away = at.distance(observer.eye);
    let dotted = dot(rock, at, observer.eye);
    let spans = 0.5 * rock.diameter / away >= DOT_ANGLE;
    if !shown(0.5 * rock.diameter / away, dotted > 0.0) {
        return None;
    }
    let turn = DQuat::from_axis_angle(spin.axis, (scene.clock.seconds / spin.period).fract() * TAU);
    let size = match spans {
        true => (0.5 * rock.diameter).max(dotted * away),
        false => dotted * away,
    };
    let offset = (observer.to_render * (at - observer.eye)).as_vec3();
    Some(
        Transform::from_translation(scene.vantage.camera + offset)
            .with_rotation((observer.to_render * turn * spin.orient).as_quat())
            .with_scale(spin.shape * size as f32),
    )
}

/// The parts of a pool entity [`place`] writes.
type Slot<'a> = (
    &'a RockSlot,
    &'a mut Transform,
    &'a mut GlobalTransform,
    &'a mut Visibility,
    &'a mut Mesh3d,
    &'a mut MeshMaterial3d<RockMaterial>,
);

/// Gives each pool entity its rock among those found, placed for this frame, with the mesh its
/// distance calls for, and hides the rest.
pub(super) fn place(
    scene: Scene,
    field: Res<Field>,
    look: Option<Res<RockLook>>,
    mut slots: Query<Slot>,
) {
    let Some(look) = look else {
        return;
    };
    for (slot, mut transform, mut global, mut visibility, mut mesh, mut material) in &mut slots {
        let found = field.sweep.found.get(slot.0).zip(field.spins.get(slot.0));
        let drawn = found.and_then(|(rock, spin)| Some((rock, pose(rock, spin, &scene)?)));
        let Some((rock, pose)) = drawn else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        super::super::pin(pose, &mut transform, &mut global);
        let away = rock
            .orbit
            .position(scene.clock.seconds)
            .distance(scene.vantage.observer.eye);
        let shape = match is_far(rock.diameter, away) {
            true => &look.coarse,
            false => &look.meshes[(rock.id.key as usize) % MESHES],
        };
        if mesh.0 != *shape {
            mesh.0 = shape.clone();
        }
        let wanted = &look.materials[rock.kind as usize][shade(rock.id.key)];
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
        visibility.set_if_neq(Visibility::Visible);
    }
}

//! The rocks of the belt near the camera: a small pool of entities that takes the rocks the last
//! query found, each at its true place, size and spin, with the look of its kind.

use std::f64::consts::TAU;

use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::Field;
use super::tune::{DOT_ANGLE, FAINTEST, MAGNITUDE_SIZE, MOST_ROCKS};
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

/// Linear tint of carbon-rich, stony and metal rock, times its albedo for the colour.
const TINT: [[f32; 3]; 3] = [[1.0, 0.95, 0.9], [1.0, 0.85, 0.65], [0.9, 0.9, 0.95]];

/// One entity of the rock pool, which draws the rock of that rank among those found.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RockSlot(pub usize);

/// The looks of the three kinds of rock.
#[derive(Resource, Debug, Clone)]
pub struct RockLook([Handle<StandardMaterial>; 3]);

/// Returns the look of rock of `kind`: its albedo as a grey times its tint, rough, and metal for
/// a metal rock.
fn look(kind: AsteroidKind) -> StandardMaterial {
    let tint = Vec3::from_array(TINT[kind as usize]) * kind.albedo() as f32;
    StandardMaterial {
        base_color: Color::linear_rgb(tint.x, tint.y, tint.z),
        perceptual_roughness: 0.95,
        metallic: if kind == AsteroidKind::Metal {
            0.6
        } else {
            0.0
        },
        ..default()
    }
}

/// Replaces the rock pool when the camera enters another system: [`MOST_ROCKS`] hidden entities
/// on one coarse ball.
pub(super) fn spawn(
    mut commands: Commands,
    old: Query<Entity, With<RockSlot>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let ball = meshes.add(Sphere::new(1.0).mesh().uv(7, 5));
    let kinds = [
        AsteroidKind::Carbon,
        AsteroidKind::Stony,
        AsteroidKind::Metal,
    ];
    let looks = kinds.map(|kind| materials.add(look(kind)));
    for rank in 0..MOST_ROCKS {
        commands.spawn((
            RockSlot(rank),
            Mesh3d(ball.clone()),
            MeshMaterial3d(looks[0].clone()),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NoAutoAabb,
            DespawnOnEnter(Screen::Title),
        ));
    }
    commands.insert_resource(RockLook(looks));
}

/// Returns the angular radius in radians a rock at `at` is drawn with at least, seen from `eye`:
/// a dot when its apparent magnitude is within [`FAINTEST`], scaled by how much of its lit side
/// it shows, and nothing otherwise.
fn dot(rock: &Asteroid, at: DVec3, eye: DVec3) -> f64 {
    let albedo = rock.kind.albedo();
    let absolute = 5.0 * (MAGNITUDE_SIZE / (rock.diameter * albedo.sqrt())).log10();
    let seen = absolute + 5.0 * (at.length() / AU * at.distance(eye) / AU).log10();
    let lit = smoothstep(0.1, 0.5, phase(at, eye));
    if seen <= FAINTEST {
        DOT_ANGLE * f64::from(lit)
    } else {
        0.0
    }
}

/// Static deterministic spin and triaxial shape cached per visible asteroid.
#[derive(Debug, Clone, Copy)]
pub(super) struct RockSpin {
    /// Unit spin axis in world space.
    axis: DVec3,
    /// Rotation period in seconds.
    period: f64,
    /// Triaxial scale proportions.
    shape: Vec3,
}

/// Computes the deterministic spin axis, period and triaxial proportions of `rock`.
pub(super) fn spin_of(rock: &Asteroid) -> RockSpin {
    let mut rng = Rng::new(rock.id.key ^ 0x5EED);
    RockSpin {
        axis: DVec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.5).normalize(),
        period: rng.range(SPIN.0, SPIN.1),
        shape: Vec3::new(1.0, rng.range(0.6, 0.9) as f32, rng.range(0.5, 0.8) as f32),
    }
}

/// Returns the pose of `rock` for the camera of `scene`: at its true place, turned on its own
/// axis, at its true size, stretched into the elongated shape rocks have, or grown to a dot.
fn pose(rock: &Asteroid, spin: &RockSpin, scene: &Scene) -> Transform {
    let observer = &scene.vantage.observer;
    let at = rock.orbit.position(scene.clock.seconds);
    let turn = DQuat::from_axis_angle(spin.axis, (scene.clock.seconds / spin.period).fract() * TAU);
    let size = (0.5 * rock.diameter).max(dot(rock, at, observer.eye) * at.distance(observer.eye));
    let offset = (observer.to_render * (at - observer.eye)).as_vec3();
    Transform::from_translation(scene.vantage.camera + offset)
        .with_rotation((observer.to_render * turn).as_quat())
        .with_scale(spin.shape * size as f32)
}

/// The parts of a pool entity [`place`] writes.
type Slot<'a> = (
    &'a RockSlot,
    &'a mut Transform,
    &'a mut GlobalTransform,
    &'a mut Visibility,
    &'a mut MeshMaterial3d<StandardMaterial>,
);

/// Gives each pool entity its rock among those found, placed for this frame, and hides the rest.
pub(super) fn place(
    scene: Scene,
    field: Res<Field>,
    look: Option<Res<RockLook>>,
    mut slots: Query<Slot>,
) {
    let Some(look) = look else {
        return;
    };
    for (slot, mut transform, mut global, mut visibility, mut material) in &mut slots {
        let (Some(rock), Some(spin)) = (field.sweep.found.get(slot.0), field.spins.get(slot.0))
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        super::super::pin(pose(rock, spin, &scene), &mut transform, &mut global);
        let wanted = &look.0[rock.kind as usize];
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
        visibility.set_if_neq(Visibility::Visible);
    }
}

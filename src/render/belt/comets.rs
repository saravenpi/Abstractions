//! The comets of the system: a dark nucleus at its true size, and once it wakes, a coma around it
//! and its two tails, glowing as bright as the light it scatters.

use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::Field;
use super::tails::{Knot, dust, ions, tube};
use super::tune::{COMA, NUCLEUS_ALBEDO, TAIL_EVERY, TAIL_GLOW, TAIL_SIDES};
use crate::render::vantage::Scene;
use crate::screens::Screen;
use crate::universe::{AU, Comet};

/// Linear colour of the ion tail: the blue glow of CO+ ions near 427 nm.
const ION_BLUE: Vec3 = Vec3::new(0.25, 0.45, 1.0);

/// What part of a comet an entity draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The nucleus, a dark ball of ice and dust.
    Nucleus,
    /// The coma, the cloud of gas and dust around an active nucleus.
    Coma,
    /// The straight ion tail.
    Ions,
    /// The curved dust tail.
    Dust,
}

/// One part of comet number `index` of the field.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CometPart {
    /// Rank of the comet in the field.
    pub index: usize,
    /// The part drawn.
    pub part: Part,
}

/// The asset stores the comets are built in.
#[derive(SystemParam)]
pub(super) struct Stores<'w> {
    /// The meshes: the balls and the tails.
    meshes: ResMut<'w, Assets<Mesh>>,
    /// The materials: the nuclei and the glows.
    materials: ResMut<'w, Assets<StandardMaterial>>,
}

/// A tail with no light, which a comet keeps until its first curve is built.
const BLANK: [Knot; 2] = [
    Knot {
        at: Vec3::ZERO,
        radius: 1.0,
        light: 0.0,
    },
    Knot {
        at: Vec3::X,
        radius: 1.0,
        light: 0.0,
    },
];

/// Returns a glow that adds its light to what lies behind, faded by the vertex alpha.
fn glow() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        unlit: true,
        alpha_mode: AlphaMode::Add,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Replaces the comets when the camera enters another system: for each, a nucleus, a coma and
/// two tails, each glow with its own material and each tail with its own mesh.
pub(super) fn spawn(
    mut commands: Commands,
    field: Res<Field>,
    old: Query<Entity, With<CometPart>>,
    mut stores: Stores,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let Stores { meshes, materials } = &mut stores;
    let ball = meshes.add(Sphere::new(1.0).mesh().uv(16, 8));
    let nucleus = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(NUCLEUS_ALBEDO, NUCLEUS_ALBEDO, NUCLEUS_ALBEDO),
        perceptual_roughness: 1.0,
        ..default()
    });
    for index in 0..field.comets.len() {
        let parts = [Part::Nucleus, Part::Coma, Part::Ions, Part::Dust];
        for part in parts {
            let (mesh, material) = match part {
                Part::Nucleus => (ball.clone(), nucleus.clone()),
                Part::Coma => (ball.clone(), materials.add(glow())),
                _ => (meshes.add(tube(&BLANK, TAIL_SIDES)), materials.add(glow())),
            };
            commands.spawn((
                CometPart { index, part },
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::default(),
                Visibility::Hidden,
                (NotShadowCaster, NoFrustumCulling, NoAutoAabb),
                DespawnOnEnter(Screen::Title),
            ));
        }
    }
}

/// Returns how bright the light a comet scatters is at `time`, on the scale of [`TAIL_GLOW`]:
/// its activity times the starlight at its distance, both 1 at 1 AU of light.
fn brightness(comet: &Comet, time: f64) -> f32 {
    let r = comet.orbit.position(time).length();
    let light = (AU * comet.luminosity.sqrt() / r).powi(2);
    TAIL_GLOW * (comet.activity(time) * light) as f32
}

/// Rebuilds the tail curves and the glow of every coma and tail once every [`TAIL_EVERY`]
/// seconds of universe time, and at once for comets just spawned.
pub(super) fn shape(
    scene: Scene,
    field: Res<Field>,
    parts: Query<(Ref<CometPart>, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut stores: Stores,
    mut last: Local<Option<f64>>,
) {
    let now = scene.clock.seconds;
    let fresh = parts.iter().any(|(part, ..)| part.is_added());
    if !fresh && last.is_some_and(|then| (now - then).abs() < TAIL_EVERY) {
        return;
    }
    *last = Some(now);
    let star = scene
        .local
        .0
        .as_ref()
        .map_or(Vec3::ONE, |near| near.system.star.color);
    for (owner, mesh, material) in &parts {
        let Some(comet) = field.comets.get(owner.index) else {
            continue;
        };
        let (knots, tint) = match owner.part {
            Part::Nucleus => continue,
            Part::Coma => (None, star),
            Part::Ions => (Some(ions(comet, now)), ION_BLUE),
            Part::Dust => (Some(dust(comet, now)), star),
        };
        if let (Some(knots), Some(mut drawn)) = (knots, stores.meshes.get_mut(&mesh.0)) {
            *drawn = tube(&knots, TAIL_SIDES);
        }
        if let Some(mut glow) = stores.materials.get_mut(&material.0) {
            let lit = tint * brightness(comet, now);
            glow.base_color = Color::linear_rgb(lit.x, lit.y, lit.z);
        }
    }
}

/// Returns the pose of the part `part` of `comet` for the camera of `scene`, and whether it
/// shows: the nucleus at its true size, the coma at the size its gas reaches, the tails from the
/// nucleus in system axes; the coma and the tails only while the comet is awake.
fn pose(part: Part, comet: &Comet, scene: &Scene) -> (Transform, bool) {
    let (observer, now) = (&scene.vantage.observer, scene.clock.seconds);
    let at = comet.orbit.position(now);
    let offset = (observer.to_render * (at - observer.eye)).as_vec3();
    let pose = Transform::from_translation(scene.vantage.camera + offset);
    let awake = comet.activity(now) > 0.0;
    match part {
        Part::Nucleus => (pose.with_scale(Vec3::splat(comet.radius as f32)), true),
        Part::Coma => {
            let reach = COMA * (at.length() / (AU * comet.luminosity.sqrt())).powi(2);
            (pose.with_scale(Vec3::splat(reach as f32)), awake)
        }
        Part::Ions | Part::Dust => (pose.with_rotation(observer.to_render.as_quat()), awake),
    }
}

/// The parts of a comet entity [`place`] writes.
type Placed<'a> = (
    &'a CometPart,
    &'a mut Transform,
    &'a mut GlobalTransform,
    &'a mut Visibility,
);

/// Places every part of every comet for this frame, and hides the parts of a comet that is gone.
pub(super) fn place(scene: Scene, field: Res<Field>, mut parts: Query<Placed>) {
    for (owner, mut transform, mut global, mut visibility) in &mut parts {
        let Some(comet) = field.comets.get(owner.index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (pose, shown) = pose(owner.part, comet, &scene);
        super::super::pin(pose, &mut transform, &mut global);
        visibility.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

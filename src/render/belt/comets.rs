//! The comets of the system: a dark nucleus at its true size, and once it wakes, a coma around it,
//! jets from its sunlit side and its two tails, glowing as bright as the light it scatters.

use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::Field;
use super::glow::CometMaterial;
use super::look::look;
use super::nucleus;
use super::tails::{Knot, tube};
use super::tune::{COMA, COMA_MIN_ANGLE, NUCLEUS_ALBEDO, TAIL_EVERY, TAIL_SIDES};
use crate::render::vantage::Scene;
use crate::screens::Screen;
use crate::universe::Comet;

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
    /// The jets, narrow streams of gas and dust from the sunlit side of the nucleus.
    Jets,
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
    /// The meshes: the balls, the tails and the jets.
    meshes: ResMut<'w, Assets<Mesh>>,
    /// The opaque materials of comet nuclei.
    nuclei: ResMut<'w, Assets<StandardMaterial>>,
    /// The additive glow materials of comas, tails and jets.
    glows: ResMut<'w, Assets<CometMaterial>>,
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

/// Spawns one comet entity with the given mesh and material.
fn spawn_part<M: Material>(
    commands: &mut Commands,
    owner: CometPart,
    mesh: Handle<Mesh>,
    material: Handle<M>,
) {
    commands.spawn((
        owner,
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::default(),
        Visibility::Hidden,
        (NotShadowCaster, NoFrustumCulling, NoAutoAabb),
        DespawnOnEnter(Screen::Title),
    ));
}

/// Returns the radius in metres of a comet's coma at `activity`.
pub(super) fn coma_reach(activity: f64) -> f64 {
    COMA * activity.clamp(0.0, 4.0).sqrt()
}

/// Returns the handles every comet shares: the nucleus mesh and material, and the coma ball.
fn shared(stores: &mut Stores) -> (Handle<Mesh>, Handle<Mesh>, Handle<StandardMaterial>) {
    let core = stores.meshes.add(nucleus::mesh());
    let coma = stores.meshes.add(Sphere::new(1.0).mesh().uv(24, 12));
    let body = stores.nuclei.add(StandardMaterial {
        base_color: Color::linear_rgb(NUCLEUS_ALBEDO, NUCLEUS_ALBEDO, NUCLEUS_ALBEDO),
        perceptual_roughness: 0.9,
        reflectance: 0.35,
        ..default()
    });
    (core, coma, body)
}

/// Replaces the comets when the camera enters another system: for each, a nucleus, a coma, the
/// jets and two tails, each glow with its own material and each tube with its own mesh.
pub(super) fn spawn(
    mut commands: Commands,
    field: Res<Field>,
    old: Query<Entity, With<CometPart>>,
    mut stores: Stores,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let (core, coma, body) = shared(&mut stores);
    for index in 0..field.comets.len() {
        let owner = |part| CometPart { index, part };
        spawn_part(
            &mut commands,
            owner(Part::Nucleus),
            core.clone(),
            body.clone(),
        );
        for part in [Part::Coma, Part::Ions, Part::Dust, Part::Jets] {
            let mesh = match part {
                Part::Coma => coma.clone(),
                _ => stores.meshes.add(tube(&[BLANK.to_vec()], TAIL_SIDES)),
            };
            let mat = stores.glows.add(CometMaterial::default());
            spawn_part(&mut commands, owner(part), mesh, mat);
        }
    }
}

/// Rebuilds the tubes and the glow of every coma, tail and jet once every [`TAIL_EVERY`] seconds
/// of universe time, and at once for comets just spawned.
pub(super) fn shape(
    scene: Scene,
    field: Res<Field>,
    parts: Query<(Ref<CometPart>, &Mesh3d, &MeshMaterial3d<CometMaterial>)>,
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
        let (tracks, uniform) = look(owner.part, comet, now, star);
        if let (Some(tracks), Some(mut drawn)) = (tracks, stores.meshes.get_mut(&mesh.0)) {
            *drawn = tube(&tracks, TAIL_SIDES);
        }
        if let Some(mut glow) = stores.glows.get_mut(&material.0) {
            glow.glow = uniform;
        }
    }
}

/// Returns the pose of the part `part` of `comet` for the camera of `scene`, and whether it
/// shows: the nucleus at its true size, the coma at the size its gas reaches, the tails and jets
/// from the nucleus in system axes; the coma, the tails and the jets only while the comet is awake.
fn pose(part: Part, comet: &Comet, scene: &Scene) -> (Transform, bool) {
    let (observer, now) = (&scene.vantage.observer, scene.clock.seconds);
    let at = comet.orbit.position(now);
    let offset = (observer.to_render * (at - observer.eye)).as_vec3();
    let pose = Transform::from_translation(scene.vantage.camera + offset);
    let active = comet.activity(now);
    let awake = active > 0.0;
    match part {
        Part::Nucleus => (pose.with_scale(Vec3::splat(comet.radius as f32)), true),
        Part::Coma => {
            let floor = COMA_MIN_ANGLE * active.clamp(0.0, 1.0).sqrt() as f32 * offset.length();
            let reach = (coma_reach(active) as f32).max(floor);
            (pose.with_scale(Vec3::splat(reach)), awake)
        }
        Part::Ions | Part::Dust | Part::Jets => {
            (pose.with_rotation(observer.to_render.as_quat()), awake)
        }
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

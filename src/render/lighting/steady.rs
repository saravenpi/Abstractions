//! Steady shadow cascades for the game camera. Bevy sizes each cascade from the field of view,
//! and the game widens and narrows it with pitch, speed and shake, so every frame the shadow
//! texels changed size and the grid moved under far shadow edges, which flashed. This builds the
//! cascades of the game camera again, right after Bevy, with the size of each rounded up to
//! [`CASCADE_STEPS`] steps an octave; the rest follows Bevy 0.20.1 `calculate_cascade`.

use bevy::camera::Camera;
use bevy::light::cascade::Cascade;
use bevy::light::{CascadeShadowConfig, Cascades, DirectionalLight, DirectionalLightShadowMap};
use bevy::math::{Vec3A, Vec4};
use bevy::prelude::*;

use super::tune::CASCADE_STEPS;
use crate::render::GameCamera;

/// The game cameras the cascades are built for.
type Views<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static GlobalTransform,
        &'static Projection,
        &'static Camera,
    ),
    With<GameCamera>,
>;

/// The lights whose cascades are built again.
type Lights<'w, 's> = Query<
    'w,
    's,
    (
        &'static GlobalTransform,
        &'static DirectionalLight,
        &'static CascadeShadowConfig,
        &'static mut Cascades,
    ),
>;

/// Returns `raw` metres rounded up to the next of [`CASCADE_STEPS`] steps an octave, then to a
/// whole metre, as Bevy keeps the size whole for a stable texel.
pub fn rounded(raw: f32) -> f32 {
    let octave = (raw.max(1.0).log2() * CASCADE_STEPS).ceil() / CASCADE_STEPS;
    octave.exp2().ceil()
}

/// Returns the cascade around `corners`, seen from the camera, for a map of `texels` a side, as
/// Bevy builds it but with a [`rounded`] size.
fn cascade(
    corners: [Vec3A; 8],
    texels: f32,
    world_from_light: Mat4,
    light_from_camera: Mat4,
) -> Cascade {
    let (mut min, mut max) = (Vec3A::splat(f32::MAX), Vec3A::splat(f32::MIN));
    for corner in corners {
        let seen = light_from_camera.transform_point3a(corner);
        (min, max) = (min.min(seen), max.max(seen));
    }
    let body = (corners[0] - corners[6]).length_squared();
    let face = (corners[4] - corners[6]).length_squared();
    let diameter = rounded(body.max(face).sqrt());
    let texel = diameter / texels;
    let snap = |a: f32, b: f32| (0.5 * (a + b) / texel).floor() * texel;
    let centre = Vec3A::new(snap(min.x, max.x), snap(min.y, max.y), max.z);
    let (cascade_from_world, world_from_cascade) = frames(world_from_light, centre);
    let clip_from_cascade = ortho(diameter, max.z - min.z);
    Cascade {
        world_from_cascade,
        clip_from_cascade,
        clip_from_world: clip_from_cascade * cascade_from_world,
        texel_size: texel,
    }
}

/// Returns the cascade from world and world from cascade matrices of a cascade centred on
/// `centre` in light space, built directly, as Bevy does, so neither comes from an inverse.
fn frames(world_from_light: Mat4, centre: Vec3A) -> (Mat4, Mat4) {
    let light_from_world = world_from_light.transpose();
    let cascade_from_world = Mat4::from_cols(
        light_from_world.x_axis,
        light_from_world.y_axis,
        light_from_world.z_axis,
        (-centre).extend(1.0),
    );
    let world_from_cascade = Mat4::from_cols(
        world_from_light.x_axis,
        world_from_light.y_axis,
        world_from_light.z_axis,
        world_from_light * centre.extend(1.0),
    );
    (cascade_from_world, world_from_cascade)
}

/// Returns the reverse-Z orthographic projection of a cascade `diameter` wide and `depth` deep.
fn ortho(diameter: f32, depth: f32) -> Mat4 {
    Mat4::from_cols(
        Vec4::new(2.0 / diameter, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 2.0 / diameter, 0.0, 0.0),
        Vec4::new(0.0, 0.0, depth.recip(), 0.0),
        Vec4::new(0.0, 0.0, 1.0, 1.0),
    )
}

/// Fills `out` with the cascades of a view seen through `projection` under `config`,
/// `light_from_camera` taking the view into light space.
fn fill_slices(
    out: &mut Vec<Cascade>,
    (projection, config): (&Projection, &CascadeShadowConfig),
    (world_from_light, light_from_camera): (Mat4, Mat4),
    texels: f32,
) {
    out.clear();
    let overlap = 1.0 - config.overlap_proportion;
    let near = [config.minimum_distance]
        .into_iter()
        .chain(config.bounds.iter().map(|bound| overlap * bound));
    out.extend(near.zip(config.bounds.iter()).map(|(near, far)| {
        let corners = projection.get_frustum_corners(-near, -far);
        cascade(corners, texels, world_from_light, light_from_camera)
    }));
}

/// Returns the cascades of a view seen through `projection` under `config`, `light_from_camera`
/// taking the view into light space.
#[cfg_attr(not(test), expect(dead_code))]
pub(super) fn slices(
    projection: &Projection,
    config: &CascadeShadowConfig,
    world_from_light: Mat4,
    light_from_camera: Mat4,
    texels: f32,
) -> Vec<Cascade> {
    let mut out = Vec::with_capacity(config.bounds.len());
    fill_slices(
        &mut out,
        (projection, config),
        (world_from_light, light_from_camera),
        texels,
    );
    out
}

/// Builds the cascades of every shadow-casting directional light again for the active game
/// cameras, with steady sizes.
pub(super) fn steady(map: Res<DirectionalLightShadowMap>, views: Views, mut lights: Lights) {
    let texels = map.size as f32;
    for (light, sun, config, mut cascades) in &mut lights {
        if !sun.shadow_maps_enabled {
            continue;
        }
        let world_from_light = Mat4::from_quat(light.rotation());
        let light_from_world = world_from_light.transpose();
        for (view, at, projection, _) in views.iter().filter(|view| view.3.is_active) {
            let light_from_camera = light_from_world * at.to_matrix();
            let list = cascades.cascades.entry(view).or_default();
            fill_slices(
                list,
                (projection, config),
                (world_from_light, light_from_camera),
                texels,
            );
        }
    }
}

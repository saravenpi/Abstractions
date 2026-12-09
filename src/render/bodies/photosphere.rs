//! The disc of the star up close: the light of its surface from its temperature, darkened toward
//! its rim, grained by its convection cells, which are born and fade on the clock of the universe,
//! marked by its spots and turning with the star. The same clock and the seed of the star draw the
//! same surface for every player. `photosphere.wesl` holds the rules the GPU runs.
//!
//! The disc is as bright as it is: about 1.8e9 cd/m2 for the Sun, a tenth of that on the game
//! scale of light, so at any exposure an eye or a camera sees it saturated, and its detail shows
//! only through a filter that takes most of its light away (see `render::exposure::Filter`).

use std::f64::consts::TAU;

use bevy::math::DQuat;
use bevy::prelude::*;
use bevy::shader::Shader;

use super::Body;
use super::material::{BodyMaterial, BodyUniform};
use super::tune::STAR_DETAIL;
use crate::render::sun::disc_luminance;
use crate::render::vantage::Scene;
use crate::universe::{Convection, SPOT_LIFE, SUPERGRANULE, StarSpec, centre, chroma, hash, limb};

mod corona;
mod corona_material;
mod corona_shape;
#[cfg(test)]
mod tests_corona;

/// Lives of a cell after which the time the shader reads wraps around: the pattern of the granules
/// of the Sun jumps once in about three weeks. Unit: lives.
const WRAP: f64 = 4096.0;

/// Returns the part of the uniform of the disc of `star` that does not move: the colour of its
/// light and the luminance of the centre of its disc, its limb darkening, the size of its cells, the
/// contrast of its granulation and its faculae, the share its spots cover and its seed.
pub fn still(star: &StarSpec) -> BodyUniform {
    let law = limb(star.temperature);
    let cells = Convection::of(star);
    let granule = cells.granule / star.radius;
    let nits = f64::from(disc_luminance(star)) * centre(law);
    let seed = (hash::mix(star.seed) >> 40) as f32 / (1u64 << 24) as f32;
    BodyUniform {
        color: chroma(star.temperature).extend(nits as f32),
        tone: Vec4::new(
            law.0 as f32,
            law.1 as f32,
            granule as f32,
            (granule * SUPERGRANULE) as f32,
        ),
        storm: Vec4::new(0.0, 0.0, 0.0, cells.spots as f32),
        spot: Vec4::new(cells.contrast as f32, cells.faculae as f32, seed, 0.0),
        ..default()
    }
}

/// Writes into `uniform` the part of the disc of `star` that moves, at `seconds` of universe time
/// with `to_render` turning the axes of the star system into render axes: the ages of its cells and
/// spots, the turn of the star, and where its ball is drawn, at `ground`.
pub fn turning(
    uniform: &mut BodyUniform,
    star: &StarSpec,
    (to_render, seconds): (DQuat, f64),
    ground: &Transform,
) {
    let cells = Convection::of(star);
    let lives = |life: f64| (seconds / life).rem_euclid(WRAP) as f32;
    let (granules, groups) = (lives(cells.granule_life), lives(cells.supergranule_life));
    uniform.storm = Vec4::new(granules, groups, lives(SPOT_LIFE), uniform.storm.w);
    let spin = DQuat::from_rotation_y(TAU * (seconds / cells.turn).rem_euclid(1.0));
    let fixed = Mat3::from_quat((to_render * spin).inverse().as_quat());
    uniform.fixed_x = fixed.x_axis.extend(0.0);
    uniform.fixed_y = fixed.y_axis.extend(0.0);
    uniform.fixed_z = fixed.z_axis.extend(0.0);
    uniform.orb = ground.translation.extend(ground.scale.x);
}

/// Turns the surface of the star and draws its true ball while its disc is at least [`STAR_DETAIL`]
/// on screen, once [`super::follow`] has placed it. A smaller disc goes back to the still material,
/// written once.
pub(super) fn shine(
    scene: Scene,
    stars: Query<(
        &Body,
        &MeshMaterial3d<BodyMaterial>,
        &Transform,
        &Visibility,
    )>,
    mut materials: ResMut<Assets<BodyMaterial>>,
) {
    let Some(near) = scene.local.0.as_ref() else {
        return;
    };
    let star = &near.system.star;
    let distance = scene.vantage.observer.eye.length();
    let large = super::angle(star.radius, distance) >= STAR_DETAIL;
    for (body, handle, ground, seen) in &stars {
        let Some(old) = materials.get(&handle.0).filter(|_| *body == Body::Star) else {
            continue;
        };
        let mut next = still(star);
        if large && *seen != Visibility::Hidden {
            let at = (scene.vantage.observer.to_render, scene.clock.seconds);
            turning(&mut next, star, at, ground);
        }
        let changed = next != old.body;
        if changed && let Some(mut material) = materials.get_mut(&handle.0) {
            material.body = next;
        }
    }
}

/// Loads the shader module `bodies.wesl` imports as `package::render::bodies::photosphere`. An app
/// without shaders, as in a test, loads nothing.
pub(super) fn plugin(app: &mut App) {
    if app.world().contains_resource::<Assets<Shader>>() {
        bevy::shader::load_shader_library!(app, "photosphere.wesl");
    }
    corona::plugin(app);
}

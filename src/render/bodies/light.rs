//! Lighting the bodies each frame: every planet and moon from its star through the shadows of
//! its family, with the light the ground gets, its clouds drifting over the ball of its real
//! surface, the storm of a gas giant turning with it, and the rings from their star.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

mod occluders;
mod relight;

#[cfg(test)]
mod tests_occluders;

use self::relight::{placed, relit};
use super::Body;
use super::material::{BodyMaterial, BodyUniform};
use super::rings::RingMaterial;
use crate::render::celestial::smoothstep;
use crate::render::clouds::CloudMaps;
use crate::render::daylight::{PlaceLight, PlaceUniform, starlight};
use crate::render::moonlight::{Moonlight, STARLIGHT};
use crate::render::scatter::peak;
use crate::render::sky::linear;
use crate::render::vantage::{Nearby, Scene};
use crate::settings::{Persistent, Settings};
use crate::universe::{BodyId, PlanetSpec};

/// Angular radii in radians between which a baked body goes from a dot in the mean colour of
/// its surface to a disc that shows the surface and its clouds: from about one pixel of the
/// game view to three, under which single triangles would flicker.
pub const DETAIL: (f32, f32) = (0.0015, 0.005);

/// Returns how much of its baked surface a body shows when its radius covers `angle` radians.
pub fn detail(angle: f32) -> f32 {
    smoothstep(DETAIL.0, DETAIL.1, angle)
}

/// Returns the linear colour of the light of a star of colour `star` times its illuminance `lux`
/// in open space: what the sun light of the ground carries there.
pub fn star_light(star: Vec3, lux: f32) -> Vec3 {
    linear(peak(star)).truncate() * lux
}

/// What the clouds of the bodies are drawn from.
#[derive(SystemParam)]
pub(super) struct Skies<'w> {
    /// The settings, which can switch the clouds off.
    settings: Option<Res<'w, Persistent<Settings>>>,
    /// The cover maps of the bodies whose clouds show.
    maps: Option<ResMut<'w, CloudMaps>>,
}

impl Skies<'_> {
    /// Returns the cover map of `body` once it is ready, and asks for it to be kept, while the
    /// body `shows` its clouds: under the camera or big enough on screen. Nothing with clouds
    /// switched off, and nothing for a body without clouds.
    fn map(&mut self, body: &PlanetSpec, shows: bool) -> Option<Handle<Image>> {
        let off = self.settings.as_ref().is_some_and(|s| !s.graphics.clouds);
        match shows && !off {
            true => self.maps.as_mut()?.want(body.id),
            false => None,
        }
    }
}

/// Writes into `uniform` where the ball of a body is drawn this frame: the centre and the size
/// `ground` gives it, and the radius `shell` its cloud shell is drawn at, 0 without one.
fn drawn(uniform: &mut BodyUniform, ground: &Transform, shell: f32) {
    uniform.orb = ground.translation.extend(ground.scale.x);
    uniform.map.x = shell;
}

/// Returns `old`, the material of the planet of `found` at its position, lit for this frame through
/// its own air as [`relit`] does, its clouds drawn when `skies` has their cover map. The planet
/// under the camera shares the night of the ground under the moonlight and the light block of the
/// ground of `below`, see [`placed`].
fn lit(
    old: &BodyMaterial,
    world: (&Scene, &Nearby),
    found: (&PlanetSpec, DVec3),
    skies: &mut Skies,
    (moon, place): (Option<&Moonlight>, Option<&PlaceUniform>),
) -> BodyMaterial {
    let (planet, pos) = found;
    let vantage = &*world.0.vantage;
    let below = vantage.is(planet.id);
    let stars = moon.filter(|_| below).map_or(STARLIGHT, starlight);
    let away = pos.distance(vantage.observer.eye).max(1.0);
    let angle = (planet.radius / away) as f32;
    let map = skies.map(planet, below || detail(angle) > 0.0);
    let mut next = relit(old, world, found, (stars, angle, map));
    placed(&mut next, below.then_some(place), away / planet.radius);
    next
}

/// Query item read per celestial body in [`planets`].
type PlanetRow<'a> = (
    &'a Body,
    &'a MeshMaterial3d<BodyMaterial>,
    &'a Visibility,
    &'a Transform,
);

/// Refills `clouds` with the world-space scale of each cloud shell in `planets`.
fn fill_clouds(clouds: &mut HashMap<BodyId, f32>, planets: &Query<PlanetRow>) {
    clouds.clear();
    clouds.extend(
        planets
            .iter()
            .filter_map(|(body, _, _, ground)| match *body {
                Body::Clouds(id) => Some((id, ground.scale.x)),
                _ => None,
            }),
    );
}

/// Ambient lighting resources and scratch cloud scale map used per frame by [`planets`].
type PlanetLights<'w, 's> = (
    Option<Res<'w, Moonlight>>,
    Option<Res<'w, PlaceLight>>,
    Local<'s, HashMap<BodyId, f32>>,
);

/// Lights every planet and moon from the direction of its star, dimmed where another body of
/// its planet hides the star, and turns its spin axis, its surface, its clouds and the storm of
/// a giant into render axes. Each is lit through its own air, and the one under the camera
/// shares the night of the ground, under `moon`, and the light block `place` of the ground, so the
/// ball and the ground give the same light. Each is told where its ball and its cloud
/// shell are drawn, once [`super::follow`] has placed them. A material is written only when
/// what it holds changes, and a body that is hidden keeps the light it was last given, but for the
/// one under the camera, whose veil is drawn from it.
pub(super) fn planets(
    scene: Scene,
    mut skies: Skies,
    (moon, place, mut clouds): PlanetLights,
    planets: Query<PlanetRow>,
    mut materials: ResMut<Assets<BodyMaterial>>,
) {
    let Some(near) = scene.local.0.as_ref() else {
        return;
    };
    fill_clouds(&mut clouds, &planets);
    let vantage = &*scene.vantage;
    for (body, handle, seen, ground) in &planets {
        let Body::Planet(id) = *body else {
            continue;
        };
        let (Some((planet, pos)), Some(old)) = (scene.body(id), materials.get(&handle.0)) else {
            continue;
        };
        if *seen == Visibility::Hidden && !vantage.is(id) && old.place != PlaceUniform::default() {
            continue;
        }
        let below = (moon.as_deref(), place.as_deref().map(|light| &light.0));
        let mut next = lit(old, (&scene, near), (planet, pos), &mut skies, below);
        drawn(
            &mut next.body,
            ground,
            clouds.get(&id).copied().unwrap_or(0.0),
        );
        let changed = next != *old;
        if changed && let Some(mut material) = materials.get_mut(&handle.0) {
            *material = next;
        }
    }
}

/// Lights the rings of every ringed planet from the direction of its star, when that changes
/// what their material holds, and not while they are hidden once they have been lit.
pub(super) fn rings(
    scene: Scene,
    rings: Query<(&Body, &MeshMaterial3d<RingMaterial>, &Visibility)>,
    mut materials: ResMut<Assets<RingMaterial>>,
) {
    for (body, handle, seen) in &rings {
        let Body::Rings(id) = *body else {
            continue;
        };
        let (Some((_, pos)), Some(old)) = (scene.body(id), materials.get(&handle.0)) else {
            continue;
        };
        if *seen == Visibility::Hidden && old.ring.light != Vec4::ZERO {
            continue;
        }
        let light = RingMaterial::light_from(pos);
        if light != old.ring.light
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.ring.light = light;
        }
    }
}

//! The veil: the ball of the planet under the camera, blended over the ground of the world through
//! the band of the hand-over instead of swapped for it.
//!
//! Between [`LEAVE`] and [`LIMIT`] radii both are drawn. The world draws its ground opaque, and the
//! sky draws the same planet over it as the veil, by a share that rises with the altitude from
//! nothing at the foot of the band to the whole ball at the hand-over, so no frame swaps one for
//! the other. The veil is lit by the same rule as the ground and baked from the same ground, so the
//! two draws give nearly the same picture and the fade between them does not show.
//!
//! The veil stands in the depth of the frame on a sphere over the highest ground, so it covers
//! every mountain of the world under it whatever the depth of each: a blend of two pictures, not of
//! two surfaces that cross. It writes the depth of that sphere, so the stars and rings drawn after it
//! stay hidden behind the planet.
//!
//! On the way down the world only comes back under the band, so the veil, whole until the ground is
//! there, fades out over [`VEIL_SECONDS`] instead.

use bevy::prelude::*;

use super::Body;
use super::material::BodyMaterial;
use super::tune::{PEAK_SHARE, PEAK_SPARE, VEIL_SECONDS};
use crate::render::smoothstep;
use crate::render::vantage::Scene;
use crate::world::globe::far::{LEAVE, LIMIT};
use crate::world::{Chunks, Planet};

/// The share of the veil drawn now over the ground of the world, from 0 to 1.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Veil {
    /// The share, 1 for the whole ball.
    pub share: f32,
}

/// Returns the share of the ball drawn over the world at `radii` radii from the centre of the
/// planet: all of it while the world does not cover the globe, else nothing under [`LEAVE`], all of
/// it from [`LIMIT`] on, and a smooth rise between.
pub fn target(radii: f64, covered: bool) -> f32 {
    match covered {
        true => smoothstep(LEAVE as f32, LIMIT as f32, radii as f32),
        false => 1.0,
    }
}

/// Returns the share after `seconds` from `share` toward `target`: up at once, so the climb is
/// followed altitude for altitude and the veil is whole by the time the world lets go of its ground,
/// and down no faster than the whole veil in [`VEIL_SECONDS`].
pub fn eased(share: f32, target: f32, seconds: f32) -> f32 {
    target.max(share - seconds / VEIL_SECONDS).clamp(0.0, 1.0)
}

/// Returns the radius, in radii of a planet of `radius` metres, of the sphere the depth of its veil
/// stands on: over its highest ground `peak` metres up and what stands on it, and under its cloud
/// shell of `shell` metres, so the veil covers the ground of the world and no cloud of the sky.
pub fn top(radius: f64, peak: f32, shell: Option<f64>) -> f32 {
    let ground = radius + f64::from(peak * PEAK_SHARE + PEAK_SPARE);
    let under = shell.map_or(ground, |shell| ground.min(shell));
    (under / radius) as f32
}

/// Moves the share of every veil toward its target for this frame: the veil of the planet under the
/// camera by its altitude and whether the world covers it, every other to nothing.
pub(super) fn fade(
    scene: Scene,
    time: Res<Time>,
    world: (Option<Res<Planet>>, Option<Res<Chunks>>),
    mut veils: Query<(&Body, &mut Veil)>,
) {
    let streamed = world
        .0
        .as_deref()
        .zip(world.1.as_deref())
        .map(|(planet, chunks)| (planet.body, chunks.covers_globe()));
    let vantage = &*scene.vantage;
    for (body, mut veil) in &mut veils {
        let Body::Veil(id) = *body else {
            continue;
        };
        let Some((planet, pos)) = scene.body(id).filter(|_| vantage.is(id)) else {
            veil.set_if_neq(Veil::default());
            continue;
        };
        let radii = pos.distance(vantage.observer.eye) / planet.radius;
        let goal = target(radii, streamed == Some((id, true)));
        let share = eased(veil.share, goal, time.delta_secs());
        veil.set_if_neq(Veil { share });
    }
}

/// Gives every veil the material of its planet as the bodies have lit it this frame, blended by its
/// share. A veil at nothing that already holds nothing is left alone.
pub(super) fn dress(
    veils: Query<(&Body, &Veil, &MeshMaterial3d<BodyMaterial>)>,
    planets: Query<(&Body, &MeshMaterial3d<BodyMaterial>), Without<Veil>>,
    mut materials: ResMut<Assets<BodyMaterial>>,
) {
    for (body, veil, handle) in &veils {
        let Body::Veil(id) = *body else {
            continue;
        };
        let old = materials.get(&handle.0);
        if veil.share <= 0.0 && old.is_none_or(|old| old.veil && old.body.veil.x <= 0.0) {
            continue;
        }
        let source = planets
            .iter()
            .find(|(found, _)| **found == Body::Planet(id));
        let Some(mut next) = source.and_then(|(_, lit)| materials.get(&lit.0)).cloned() else {
            continue;
        };
        next.veil = true;
        next.clouds = false;
        next.body.veil.x = veil.share;
        next.body.veil.y = next.top;
        let changed = materials.get(&handle.0) != Some(&next);
        if changed && let Some(mut material) = materials.get_mut(&handle.0) {
            *material = next;
        }
    }
}

/// Gives every visible cloud shell the alpha-blended material matching its planet's lighting
/// and cover map this frame.
pub(super) fn dress_clouds(
    clouds: Query<(&Body, &Visibility, &MeshMaterial3d<BodyMaterial>)>,
    planets: Query<(&Body, &MeshMaterial3d<BodyMaterial>), Without<Veil>>,
    mut materials: ResMut<Assets<BodyMaterial>>,
) {
    for (body, seen, handle) in &clouds {
        let Body::Clouds(id) = *body else {
            continue;
        };
        let synced = materials.get(&handle.0).is_some_and(|old| old.clouds);
        if *seen == Visibility::Hidden && synced {
            continue;
        }
        let source = planets
            .iter()
            .find(|(found, _)| **found == Body::Planet(id));
        let Some(mut next) = source.and_then(|(_, lit)| materials.get(&lit.0)).cloned() else {
            continue;
        };
        next.veil = false;
        next.clouds = true;
        let changed = materials.get(&handle.0) != Some(&next);
        if changed && let Some(mut material) = materials.get_mut(&handle.0) {
            *material = next;
        }
    }
}

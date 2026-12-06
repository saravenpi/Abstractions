//! Samples the terrain and the weather around the camera a couple of times per second.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::eye::Eye;
use super::ground::Ground;
use super::shed::Shedding;
use super::sky::Sky;
use crate::space::Anchor;
use crate::weather::Weather;
use crate::world::{Biome, Solid, Surface, Terrain};

/// Seconds between two samples.
const INTERVAL: f32 = 0.5;

/// Air temperature in kelvin assumed before the first sample: a mild day at home.
const MILD: f32 = 288.0;

/// Returns the unit direction from the centre of the planet of render position `at`. The legacy
/// flat world is a place on the equator.
fn direction(anchor: &Anchor, at: Vec3) -> DVec3 {
    match anchor.flat {
        true => DVec3::X,
        false => anchor.to_frame(at).normalize_or(DVec3::X),
    }
}

/// Biome and surface under the camera, what the weather drops there and what the plants nearby shed.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Sensed {
    /// Biome under the camera.
    pub biome: Biome,
    /// Surface under the camera.
    pub surface: Surface,
    /// What the weather drops around the camera.
    pub sky: Sky,
    /// The plants within reach of the particle box.
    pub shed: Shedding,
    /// Temperature of the air at the camera in kelvin, from the climate of the planet there.
    pub temperature: f32,
}

impl Default for Sensed {
    /// Starts on a grassy meadow under a clear sky, in the mild air of home.
    fn default() -> Self {
        Self {
            biome: Biome::Meadow,
            surface: Surface::Grass,
            sky: Sky::default(),
            shed: Shedding::default(),
            temperature: MILD,
        }
    }
}

/// Refreshes the sample every half second, reading the terrain view under the camera through
/// the anchor, whichever cube face the view shows, the weather and the air at the camera.
pub fn sense(
    time: Res<Time>,
    place: (Res<Anchor>, Res<Terrain>, Res<Eye>),
    weather: Option<Res<Weather>>,
    mut sensed: ResMut<Sensed>,
    mut wait: Local<f32>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = INTERVAL;
    let (anchor, terrain, eye) = place;
    let at = Ground::new(&anchor, Solid::new(&terrain, None, None), &eye).chart(eye.at);
    sensed.biome = terrain.biome(at.x, at.z);
    sensed.surface = terrain.surface(at.x, at.z);
    sensed.sky = weather.map_or(Sky::default(), |weather| Sky::of(&weather));
    sensed.temperature = terrain
        .globe()
        .air(direction(&anchor, eye.at), eye.altitude)
        .temperature;
}

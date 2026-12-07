//! The exposure of the game camera, metered from the light of the place under it.
//!
//! The sun and the moon are in lux and the ambient light in cd/m2, so the camera has an EV100.
//! A fixed EV100 cannot hold a day and a night. This one is metered from the very light the
//! ground shader works with, the place block, and moves slowly toward it, the way an eye adapts:
//! a third of each stop through dusk, then every stop of the night down to the limit of the eye.
//! Bevy's own `AutoExposure` meters the rendered image with a histogram instead, and the sky, the
//! fog and the clouds are unlit colours it would not scale: here their colours are lifted by the
//! same gain up to the dusk, past which they keep it, so the painted night sky stays a night sky.
//! Under rock the camera opens further for the dark, see [`rock`]; the unlit sky colours keep the
//! gain of the open sky, since no sky is seen there.

pub mod balance;
mod field;
mod filter;
mod gate;
pub mod rock;
mod tune;

pub use field::Field;
pub use filter::Filter;
pub use tune::{DARKEST_EV, SUN_LIGHT};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_balance;
#[cfg(test)]
mod tests_field;
#[cfg(test)]
mod tests_rock;

use std::f32::consts::PI;

use bevy::camera::Exposure;
use bevy::prelude::*;

use self::balance::Balanced;
use self::rock::sheltered;
use self::tune::{DARKEN_LIMIT, DUSK_OPEN, FOLLOW, REFERENCE_LUX, STEP, TO_BRIGHT, TO_DARK};
use super::GameCamera;
use super::daylight::{PlaceLight, PlaceUniform};
use super::palette::Palette;
use super::scatter::luminance;
use super::shelter::Shelter;
use super::vantage::Vantage;
use crate::settings::{Persistent, Settings};

/// The exposure the camera has now, as an EV100 and as the gain it puts on the picture.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Metered {
    /// Exposure value at ISO 100: a higher value darkens the picture.
    pub ev: f32,
}

impl Default for Metered {
    fn default() -> Self {
        Self {
            ev: Exposure::EV100_BLENDER,
        }
    }
}

impl Metered {
    /// Returns how many times brighter than the reference exposure the unlit colours are drawn: 1 at
    /// the reference, 2 one stop brighter, and no more than [`DUSK_OPEN`] stops, the gain the painted
    /// sky, fog and clouds were tuned at.
    pub fn gain(&self) -> f32 {
        (Exposure::EV100_BLENDER - self.ev).min(DUSK_OPEN).exp2()
    }
}

/// Returns the illuminance in lux that falls on level ground at the camera under `place`: the
/// direct light, the light of the moon `moon_lux`, and the ambient light in cd/m2 times pi. It
/// is 0 without a place, as in space.
pub fn scene_lux(place: &PlaceUniform, moon_lux: f32) -> f32 {
    let sun = luminance(place.eye_sun.truncate());
    let sky = luminance(place.eye_sky.truncate());
    sun + moon_lux.max(0.0) + PI * sky
}

/// Returns the EV100 that meters `lux`: the reference at [`REFERENCE_LUX`], [`FOLLOW`] stops
/// of exposure per stop of light down to [`DUSK_OPEN`] stops brighter, then one stop per stop, as
/// an eye opens for the night, from [`DARKEST_EV`] to [`DARKEN_LIMIT`] over the reference.
pub fn target_ev(lux: f32) -> f32 {
    let stops = (lux.max(1.0) / REFERENCE_LUX).log2();
    let dusk = (FOLLOW * stops).max(-DUSK_OPEN);
    let night = (stops + DUSK_OPEN / FOLLOW).min(0.0);
    let ev = Exposure::EV100_BLENDER + dusk + night;
    ev.clamp(DARKEST_EV, Exposure::EV100_BLENDER + DARKEN_LIMIT)
}

/// Returns `ev` moved toward `target` over `dt` seconds: quickly toward a darker exposure,
/// slowly toward a brighter one.
pub fn eased(ev: f32, target: f32, dt: f32) -> f32 {
    let time = if target > ev { TO_BRIGHT } else { TO_DARK };
    ev + (target - ev) * (1.0 - (-dt.max(0.0) / time).exp())
}

/// Returns the colour `srgb` lifted by `gain` in linear light, clamped to white. The sky, the fog
/// and the clouds are drawn unlit, so they take the gain the lit things get from the camera.
pub fn lifted(srgb: Vec3, gain: f32) -> Vec3 {
    if (gain - 1.0).abs() < 1.0e-4 {
        return srgb;
    }
    let light = Color::srgb(srgb.x, srgb.y, srgb.z).to_linear();
    let lifted = LinearRgba::rgb(light.red * gain, light.green * gain, light.blue * gain);
    let back = Srgba::from(lifted);
    Vec3::new(back.red, back.green, back.blue).min(Vec3::ONE)
}

/// The time, place light, sky palette, vantage and filters read to set camera exposure.
type MeterScene<'w> = (
    Res<'w, Time>,
    Res<'w, PlaceLight>,
    Res<'w, Palette>,
    Option<Res<'w, Vantage>>,
    (Option<Res<'w, Shelter>>, Option<Res<'w, Filter>>),
);

/// Meters the light of the place and eases the camera exposure toward it, then opens the camera
/// for the dark under rock and closes it by the stops of the [`Filter`] in front of it. With auto
/// exposure off the camera keeps the reference at once.
fn meter(
    (time, place, palette, vantage, (shelter, filter)): MeterScene<'_>,
    settings: Res<Persistent<Settings>>,
    mut metered: ResMut<Metered>,
    cameras: Query<(Entity, Option<&Exposure>), With<GameCamera>>,
    mut commands: Commands,
) {
    let live = place.0.air.z > 0.0 && settings.graphics.lighting.auto_exposure;
    let air = vantage.as_deref().map_or(1.0, |v| v.air.clamp(0.0, 1.0));
    let space_lux = place.0.shelter.y.max(1.0);
    let local_lux = scene_lux(&place.0, palette.moon_lux);
    let lux = space_lux + (local_lux - space_lux) * air;
    let target = match live {
        true => target_ev(lux),
        false => Exposure::EV100_BLENDER,
    };
    let ev = match live {
        true => eased(metered.ev, target, time.delta_secs()),
        false => target,
    };
    metered.set_if_neq(Metered { ev });
    let open = shelter.filter(|_| live).map_or(1.0, |shelter| shelter.0);
    let ev100 = sheltered(ev, open) + filter.map_or(0.0, |filter| filter.stops());
    for (camera, exposure) in &cameras {
        if exposure.is_none_or(|own| (own.ev100 - ev100).abs() > STEP / 2.0) {
            commands.entity(camera).insert(Exposure { ev100 });
        }
    }
}

/// Registers the metered exposure, which runs when the light, the shelter or the settings change
/// or while easing.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Metered>()
        .init_resource::<Balanced>()
        .init_resource::<Filter>()
        .add_systems(
            PostUpdate,
            (
                meter.run_if(
                    resource_changed::<PlaceLight>
                        .or_else(resource_changed::<Persistent<Settings>>)
                        .or_else(resource_exists_and_changed::<Shelter>)
                        .or_else(resource_exists_and_changed::<Vantage>)
                        .or_else(resource_changed::<Filter>)
                        .or_else(gate::exposure),
                ),
                balance::run.run_if(
                    resource_changed::<PlaceLight>
                        .or_else(resource_changed::<Persistent<Settings>>)
                        .or_else(gate::balance),
                ),
            )
                .after(super::PlaceLit),
        );
}

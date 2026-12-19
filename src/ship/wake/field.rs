//! What the trails of the ships are read from: the frame clock, the anchor, the air and the sky
//! of the planet at the height of each hull, the weather and the time of day at the camera.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::lay::Source;
use super::sky::{Column, column};
use super::{Air, Flown, lamp_heat, lamp_life, vortex_heat};
use crate::gear::{Look, air_density};
use crate::render::{CloudCrossing, DayClock, GameCamera, Palette, daylight};
use crate::ship::drag::SEA_DENSITY;
use crate::space::{Anchor, Frame, altitude, up};
use crate::speed::{contrail, moisture, persistence, saturation};
use crate::universe::heights;
use crate::weather::Weather;
use crate::wind::Thickness;
use crate::world::Terrain;

/// Seconds a vortex trail glows for: about a hundred metres of ribbon behind a ship at 130 m/s.
const VORTEX_LIFE: f32 = 0.8;

/// What the trails are read from, besides the ships.
#[derive(SystemParam)]
pub struct Field<'w, 's> {
    /// Frame clock.
    time: Res<'w, Time>,
    /// The render anchor.
    pub anchor: Option<Res<'w, Anchor>>,
    /// The terrain, for the height above the sea and the pull of the planet.
    terrain: Option<Res<'w, Terrain>>,
    /// How thick the air of the planet is.
    thickness: Option<Res<'w, Thickness>>,
    /// How deep the camera is in the cloud layer.
    clouds: Option<Res<'w, CloudCrossing>>,
    /// The weather at the camera.
    weather: Option<Res<'w, Weather>>,
    /// The time of day.
    clock: Option<Res<'w, DayClock>>,
    /// The colours of the sky.
    palette: Option<Res<'w, Palette>>,
    /// The game camera.
    camera: Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
}

impl Field<'_, '_> {
    /// Returns the seconds of the frame.
    pub fn dt(&self) -> f32 {
        self.time.delta_secs()
    }

    /// Returns where the game camera is in render space.
    pub fn eye(&self) -> Vec3 {
        let eye = self.camera.single();
        eye.map_or(Vec3::ZERO, |eye| eye.translation())
    }

    /// Returns the thickness of the air at the render position `at`, against the sea level at
    /// home, the pull of the planet there and the column of its air at that height. No air and
    /// no pull away from a surface.
    fn air(&self, anchor: &Anchor, at: Vec3) -> (f32, f32, Column) {
        let (Some(terrain), Frame::Surface(_)) = (self.terrain.as_deref(), anchor.frame) else {
            return (0.0, 0.0, Column::default());
        };
        let globe = terrain.globe();
        let gravity = globe.setting().gravity;
        let [top, ..] = heights(globe.record(), f64::from(gravity), globe.radius());
        let height = altitude(anchor, globe, at);
        let dense = air_density(top as f32, height) / SEA_DENSITY as f32;
        let planet = self.thickness.as_deref().map_or(1.0, |air| air.0);
        let sky = column(
            globe.record(),
            (f64::from(gravity), globe.radius()),
            f64::from(height),
        );
        (dense.min(1.0) * planet.clamp(0.0, 1.0), gravity, sky)
    }

    /// Reads the flight of the hull that is at `pos` in the frame of the anchor this frame
    /// into `flown`, and returns it with the air around it.
    pub fn read(&self, anchor: &Anchor, pos: DVec3, flown: &mut Flown) -> Air {
        let (dt, at) = (self.dt(), anchor.to_render(pos));
        let vel = match flown.was {
            Some((frame, was)) if frame == anchor.frame && dt > 0.0 => {
                Some((at - anchor.to_render(was)) / dt)
            }
            _ => None,
        };
        flown.was = Some((anchor.frame, pos));
        let (thick, gravity, sky) = self.air(anchor, at);
        let (speed, load) = flown.advance(vel, (up(anchor, at), gravity), dt);
        let depth = self.clouds.as_deref().map_or(0.0, |clouds| clouds.depth);
        let weather = self.weather.as_deref().copied().unwrap_or_default();
        let wet =
            moisture(depth, weather.cloud, weather.rain).max(saturation(sky.below, weather.cloud));
        let clock = self.clock.as_deref();
        Air {
            speed,
            load,
            thick,
            moist: wet,
            day: clock.map_or(1.0, |clock| daylight(clock.phase)),
            mach: crate::speed::mach(speed, sky.sound),
            cold: sky.cold,
            pressure: sky.pressure,
            cover: weather.cloud,
            engine: 0.0,
        }
    }

    /// Returns the linear colour of the sky straight up, white without a sky.
    fn sky(&self) -> Vec3 {
        self.palette.as_deref().map_or(Vec3::ONE, |palette| {
            let zenith = Color::srgb(palette.zenith.x, palette.zenith.y, palette.zenith.z);
            let zenith = zenith.to_linear();
            Vec3::new(zenith.red, zenith.green, zenith.blue)
        })
    }

    /// Returns how `source` glows in `air` and how its ribbon is drawn, seen from `eye`: a wing
    /// tip a pale line of the colour of the sky that widens like a vortex, a lamp a thin line of
    /// its own colour, a contrail a broad white band lit by the day that spreads as it ages.
    pub fn style(&self, source: Source, air: &Air, eye: Vec3) -> (f32, Look) {
        let (heat, width, spread, life, tint) = match source {
            Source::Vortex(_) => {
                let pale = self.sky().lerp(Vec3::ONE, 0.55) * 2.4;
                (vortex_heat(air), 0.06, 5.0, VORTEX_LIFE, pale)
            }
            Source::Lamp(_) => {
                let mist = self.sky().lerp(Vec3::ONE, 0.72) * 1.1;
                let heat = lamp_heat(air) * air.thick.clamp(0.0, 1.0);
                (heat, 0.035, 2.5, lamp_life(air.thick), mist)
            }
            Source::Contrail => {
                let lit = self.sky().lerp(Vec3::ONE, 0.75) * (0.2 + 1.4 * air.day.clamp(0.0, 1.0));
                let heat = contrail(air.cold, air.pressure, air.thick, air.engine);
                (heat, 1.2, 6.0, persistence(air.cover), lit)
            }
        };
        let look = Look {
            eye,
            width,
            spread,
            life,
            tint,
        };
        (heat, look)
    }
}

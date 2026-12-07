//! Sky, light and fog colors, derived from where the star stands and what the air does to its light.

use bevy::light::GlobalAmbientLight;
use bevy::prelude::*;

use super::SunDir;
use super::air::Air;
use super::atmosphere::horizon_dip;
use super::celestial::{smoothstep, sun_direction};
use super::clock::START_PHASE;
use super::daylight::{NIGHT_EDGE, SUN_EDGE, daylight};
use super::eclipse::skylight;
use super::exposure::{Metered, lifted};
use super::moonlight::{Moonlight, moonlit};
use super::scatter::{lit_cloud, peak, scattered, transmit};
use super::shelter::Shelter;
use super::vantage::{LocalSystem, Vantage};
use super::weather::LocalWeather;

/// Everything that changes color or strength with the height of the star.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// Sky color straight up, in sRGB.
    pub zenith: Vec3,
    /// Sky color at the horizon, in sRGB. The distance fog uses it too.
    pub horizon: Vec3,
    /// Ambient light color, in sRGB.
    pub ambient: Vec3,
    /// Ambient light brightness.
    pub ambient_brightness: f32,
    /// Sun light color, in sRGB.
    pub sun_color: Vec3,
    /// Sun illuminance in lux.
    pub sun_lux: f32,
    /// Illuminance in lux of the moon that lights the night. Until [`moonlit`] has weighed the real
    /// moons it is what a full moon high in the sky would give, and no moon gives none.
    pub moon_lux: f32,
    /// Cloud color, in sRGB.
    pub cloud: Vec3,
    /// Star visibility from 0 to 1.
    pub stars: f32,
    /// Unit vector pointing at the sun.
    pub sun_dir: Vec3,
    /// Unit vector pointing at the moon that lights the night, when there is one.
    pub moon_dir: Vec3,
}

/// Converts an sRGB triple to a color.
pub fn srgb(v: Vec3) -> Color {
    Color::srgb(v.x, v.y, v.z)
}

/// Sky color straight up at night, in sRGB.
const NIGHT_ZENITH: Vec3 = Vec3::new(0.015, 0.025, 0.08);

/// Sky color at the horizon at night, in sRGB.
const NIGHT_HORIZON: Vec3 = Vec3::new(0.05, 0.08, 0.18);

/// Ambient light color at night, in sRGB.
pub const NIGHT_AMBIENT_COLOR: Vec3 = Vec3::new(0.35, 0.45, 0.9);

/// Cloud color at night, in sRGB.
const NIGHT_CLOUD: Vec3 = Vec3::new(0.12, 0.14, 0.24);

/// Share of white in the sky toward the horizon, where the long path through the air has
/// scattered every colour.
const HAZE: f32 = 0.6;

/// Power of the reddening of the light of the star that tints the whole horizon, 1 for as red as
/// the direct light. Low, the horizon away from a setting star stays pale, and the orange is the
/// band the dome and the haze draw on the side of the star (`sunset_band` in `sky.wesl`). A power.
const HORIZON_WARMTH: f32 = 0.45;

impl Palette {
    /// Illuminance in lux of a full moon as large as the old painted one when it stands high. The
    /// night of the game runs a thousand times brighter than the Earth's, whose full moon gives 0.05 to
    /// 0.3 lux: at the darkest exposure of the eye a full moon shows the ground about as the old
    /// moonlit night did, and a 300 lumen flashlight still outshines it within 5 m. At 350 the moon
    /// outshone every lamp the robot carries.
    pub const MOON_LUX: f32 = 50.0;

    /// Ambient brightness at night from the airglow of the air, which a moon does not wash out: half of
    /// the light of a clear moonless night, the other half being the stars, see
    /// [`super::moonlight::STARLIGHT`]. On the Earth that night gives 0.002 lux, a twenty-fifth of a
    /// dim full moon, so here the whole moonless night is [`Self::MOON_LUX`] / 25, 2 lux on level
    /// ground, pi times 0.64. At 40 the night was brighter than a lamp's pool at 5 m and a lamp read as
    /// nothing. Unit: cd/m2.
    pub const NIGHT_AMBIENT: f32 = 0.32;

    /// Ambient brightness of the full day: the light of the blue sky, which fills the shadows. Under
    /// it level ground gets pi times as much, about 2,000 lux against the 12,000 of the star, a key
    /// to fill of 6 to 1, where a clear day on the Earth gives 4 to 8 to 1. At 350 the shadows were
    /// 11 times darker than the sunlit ground and read black.
    pub const DAY_AMBIENT: f32 = 650.0;

    /// Illuminance in lux, in the game scale, of the Sun in open space one astronomical unit away,
    /// and straight overhead through the air. The game scale is a tenth of the real light, whose
    /// Sun gives about 125,000 lux there: every star at every distance is drawn on this scale, see
    /// `render::sun::insolation`.
    pub const SPACE_LUX: f32 = 12_000.0;

    /// Share of the ambient light left in space and under no air. By day it stands for the light the
    /// sunlit ground sends back into the shadows: dark rock of albedo 0.12, as on the Moon, gives a face
    /// turned to it 0.12 times 12,000 over 2 lux, 0.35 of the fill of the day sky, so 0.2 is no brighter
    /// than the ground makes it. At night it leaves a fifth of the airglow and no stars, under the
    /// starlight a world without air keeps: an airless night is black but for its lamps.
    pub const SPACE_AMBIENT: f32 = 0.2;

    /// Returns the palette at the ground of the home planet under a star of linear colour `star`
    /// whose height above the horizon has the sine `height`.
    pub fn lit(height: f32, star: Vec3) -> Self {
        Self::through(height, star, &Air::HOME)
    }

    /// Returns the palette at the ground under a star of linear colour `star` whose height
    /// above the horizon has the sine `height`, seen through `air` at its full pressure.
    ///
    /// The colour of the star enters the sky once, in what the air scatters out of its light, and
    /// the path of the light through the air reddens it by itself. Counting the star again made the
    /// sky of a red star redder than its light, and the clouds, which take the light, blue against it.
    ///
    /// Nothing here is keyed on the hour. The star light is what the air lets through on its
    /// path, so it reddens and dims as the star sinks, the more so the thicker the air; the sky
    /// is what the air scatters out of it, stained by what the air carries; the ambient light
    /// and the clouds take their colour from both. Thin air is left to [`Palette::seen`].
    ///
    /// The direct light and the share of day sky come from [`daylight`], the rule the shaders
    /// of the ground, the sea and the far bodies apply at every point they draw.
    pub fn through(height: f32, star: Vec3, air: &Air) -> Self {
        let depth = air.depth();
        let light = daylight(height, star, depth);
        let (tint, day) = (light.tint, light.sky);
        let dusk = smoothstep(-0.2, 0.1, height);
        let white = HAZE + (1.0 - HAZE) * (1.0 - 1.0 / depth);
        let blue = scattered(star).lerp(peak(star), 0.1) * peak(transmit(height, 0.2 * depth));
        let haze = scattered(star).lerp(peak(star), white)
            * peak(transmit(height, depth)).powf(HORIZON_WARMTH);
        let zenith = air.stain(NIGHT_ZENITH.lerp(blue * 0.92, day), star);
        let horizon = air.stain(NIGHT_HORIZON.lerp(haze * 0.95, dusk), star);
        let sky = peak(zenith + horizon).lerp(Vec3::ONE, 0.4);
        let swing = Self::DAY_AMBIENT - Self::NIGHT_AMBIENT;
        Self {
            zenith,
            horizon,
            ambient: NIGHT_AMBIENT_COLOR.lerp(sky, day),
            ambient_brightness: Self::NIGHT_AMBIENT + swing * day,
            sun_color: tint,
            sun_lux: Self::SPACE_LUX * light.through * light.risen,
            moon_lux: Self::MOON_LUX * smoothstep(NIGHT_EDGE.0, NIGHT_EDGE.1, -height),
            cloud: NIGHT_CLOUD.lerp(lit_cloud(tint), day) * air.tint,
            stars: 1.0 - smoothstep(-0.2, 0.0, height),
            sun_dir: Vec3::Y,
            moon_dir: Vec3::NEG_Y,
        }
    }

    /// Returns the palette for a clock phase under a white star, with the sun on its plain path
    /// and the light of a full moon by night, before the real moons are weighed.
    pub fn at(phase: f32) -> Self {
        let sun_dir = sun_direction(phase);
        Self {
            sun_dir,
            ..Self::lit(sun_dir.y, Vec3::ONE)
        }
    }

    /// Returns this palette as seen from the camera: the sun stands where the star really is,
    /// and with `air` going from 1 under a whole home sky to 0 in space or on a planet without
    /// air, the sky turns black, the stars come out and the star shines in its own colour
    /// `star`, undimmed unless the planet hides it. The direct light is as strong as the star is
    /// at the camera, [`SunDir::lux`], against the Sun from one astronomical unit.
    pub fn seen(mut self, sun: &SunDir, air: f32, star: Vec3) -> Self {
        self.sun_dir = sun.dir;
        self.zenith *= air;
        self.horizon *= air;
        self.ambient_brightness *= Self::SPACE_AMBIENT + (1.0 - Self::SPACE_AMBIENT) * air;
        self.sun_color = peak(star).lerp(self.sun_color, air);
        let open = sun.lux / Self::SPACE_LUX;
        self.sun_lux = (Self::SPACE_LUX * sun.lit * (1.0 - air) + self.sun_lux * air) * open;
        self.moon_lux *= air;
        self.stars = self.stars.max(1.0 - air);
        self
    }

    /// Returns the palette at the ground under the camera: lit by the star of `local` at its
    /// real height over the horizon the camera sees, which drops as the camera climbs, through
    /// the air of the planet below.
    pub fn under(sun: &SunDir, vantage: &Vantage, local: &LocalSystem) -> (Self, Vec3) {
        let star = local
            .0
            .as_ref()
            .map_or(Vec3::ONE, |near| near.system.star.color);
        let dip = horizon_dip(vantage.altitude, vantage.radius);
        let air = local.air_below(vantage);
        (Self::through(sun.height + dip, star, &air), star)
    }
}

/// Recomputes the palette from where the star stands for the camera, the weather around it and
/// the real moon that lights its night, or the stars alone, and applies it to the ambient light,
/// dimmed by the shelter of the camera under the ground, and the clear color.
fn update_palette(
    place: (Res<SunDir>, Res<Vantage>, Res<LocalSystem>, Res<Moonlight>),
    (weather, metered, shelter): (Res<LocalWeather>, Res<Metered>, Res<Shelter>),
    mut palette: ResMut<Palette>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear: ResMut<ClearColor>,
) {
    let (sun, vantage, local, moon) = place;
    let (ground, star) = Palette::under(&sun, &vantage, &local);
    let look = weather.look();
    let seen = moonlit(look.sky(ground).seen(&sun, vantage.air, star), &moon);
    let day = smoothstep(SUN_EDGE.0, SUN_EDGE.1, sun.height) * vantage.air;
    let sky = skylight(sun.covered, day);
    let gain = metered.gain() * sky;
    let next = Palette {
        zenith: lifted(seen.zenith, gain),
        horizon: lifted(seen.horizon, gain),
        cloud: lifted(seen.cloud, gain),
        ambient_brightness: seen.ambient_brightness * sky,
        ..seen
    };
    palette.set_if_neq(next);
    let ambient_color = srgb(next.ambient);
    if ambient.color != ambient_color {
        ambient.color = ambient_color;
    }
    let brightness = next.ambient_brightness * shelter.0;
    if ambient.brightness != brightness {
        ambient.brightness = brightness;
    }
    let horizon = srgb(next.horizon);
    if clear.0 != horizon {
        clear.0 = horizon;
    }
}

/// Registers the palette resource and its update, and the weather report the sky draws: the
/// sky owns [`LocalWeather`] and this is the one place that creates it. The weather module
/// writes it and clears it.
pub(super) fn plugin(app: &mut App) {
    app.insert_resource(Palette::at(START_PHASE))
        .init_resource::<LocalWeather>()
        .init_resource::<Metered>()
        .init_resource::<Shelter>()
        .add_plugins(super::exposure::plugin)
        .add_systems(Update, update_palette);
}

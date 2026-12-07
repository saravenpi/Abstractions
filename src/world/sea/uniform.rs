//! The values the water shader reads: sky colors, light, fog and waves, refreshed every frame.

use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use super::blend;
use super::liquid::Liquid;
use super::wake::SeaWakes;
use super::waves::waves_for;
use crate::render::Palette;
use crate::universe::PlanetRecord;
use crate::wind::Wind;
use crate::world::lands::Lands;

/// Uniform block read by `water.wesl`. Every field is a `vec4`, or a block of them, so the layout never needs padding.
///
/// Wave directions are in sea coordinates, the chart of the seat, not in render axes.
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct WaterUniform {
    /// Linear sky color straight up.
    pub zenith: Vec4,
    /// Linear sky color at the horizon.
    pub horizon: Vec4,
    /// Linear fog color in xyz.
    pub fog: Vec4,
    /// Sun direction in xyz and its visibility in w.
    pub sun: Vec4,
    /// Linear sun color in xyz and the daylight factor in w.
    pub sun_color: Vec4,
    /// Moon direction in xyz and its visibility in w.
    pub moon: Vec4,
    /// First wave: direction x, direction z, wave number, amplitude.
    pub wave_a: Vec4,
    /// Second wave, same layout.
    pub wave_b: Vec4,
    /// Third wave, same layout.
    pub wave_c: Vec4,
    /// Fourth wave, same layout.
    pub wave_d: Vec4,
    /// Time in seconds, wind strength, fog start and fog end.
    pub params: Vec4,
    /// Sea coordinates of the floor map center in xy and of the mesh center in zw.
    pub map: Vec4,
    /// Render position of the planet center in xyz and the sea level radius in w.
    pub globe: Vec4,
    /// Render direction of sea coordinate x at the seat in xyz, and in w the distance from the
    /// camera at which the near sea has faded out.
    pub frame: Vec4,
    /// Linear colour a thin layer of the liquid scatters back in xyz, and in w the light it gives off by itself.
    pub shallow: Vec4,
    /// Linear colour a thick layer of the liquid scatters back in xyz, and in w the share of the sky it mirrors.
    pub deep: Vec4,
    /// Linear colour of the foam in xyz, and in w the least opacity of the surface.
    pub foam: Vec4,
    /// Texture coordinates of the texel of the flat sea of the terrain in the colour lookup, in xy: the
    /// ground shader draws the open sea where a triangle reads it, see `offing.rs`.
    pub far: Vec4,
    /// The hand-over in xy, see [`blend::packed`], and the sea coordinates of the wide floor map center
    /// in zw.
    pub blend: Vec4,
    /// Render position of the focus in xyz and its height above sea level in metres in w.
    pub eye: Vec4,
    /// Unit vector away from the planet centre at the focus, in render axes, in xyz, and in w the height `a`
    /// of the focus folded with the radius `R` as `a * a + 2 * R * a`, worked out in 64 bits.
    pub upward: Vec4,
    /// The water mirror: 1 in x when the mirror image holds the actors this frame, else 0, the
    /// distances in metres from the camera at which it starts and ends fading in y and z, and in
    /// w the metres the waves move it per unit of slope.
    pub mirror: Vec4,
    /// The wakes that stir the sea, see [`SeaWakes`].
    pub wake: SeaWakes,
}

/// Sines of the height of the star between which the water goes from its night look to its day
/// look. `water.wesl` holds the same pair under the same name, for the water far from the camera.
pub const DAY_EDGE: (f32, f32) = (-0.1, 0.3);

/// Sines of the height of the star between which its glitter on the water comes on, the same
/// pair as in `water.wesl`.
pub const SUN_UP_EDGE: (f32, f32) = (-0.05, 0.12);

/// Distance fog of the camera, in the units the shader needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogLook {
    /// Linear fog color.
    pub color: Vec4,
    /// Distance where the fog starts.
    pub start: f32,
    /// Distance where the fog hides everything.
    pub end: f32,
}

/// Converts an sRGB triple to a linear color vector.
fn linear(v: Vec3) -> Vec4 {
    Color::srgb(v.x, v.y, v.z).to_linear().to_vec4()
}

impl FogLook {
    /// Reads the camera fog, or falls back to a horizon colored fog without a camera.
    pub fn from_fog(fog: Option<&DistanceFog>, horizon: Vec3) -> Self {
        let Some(fog) = fog else {
            return Self {
                color: linear(horizon),
                start: 120.0,
                end: 420.0,
            };
        };
        let (start, end) = match fog.falloff {
            FogFalloff::Linear { start, end } => (start, end),
            FogFalloff::Exponential { density } => (0.0, 3.0 / density.max(1e-4)),
            FogFalloff::ExponentialSquared { density } => (0.0, 1.8 / density.max(1e-4)),
            FogFalloff::Atmospheric { extinction, .. } => {
                let density = (extinction.x + extinction.y + extinction.z) / 3.0;
                (0.0, 3.0 / density.max(1e-6))
            }
        };
        Self {
            color: fog.color.to_linear().to_vec4(),
            start,
            end,
        }
    }
}

impl WaterUniform {
    /// Builds the uniform for a palette, the wind in sea coordinates, a time in seconds and the
    /// camera fog, drawing the water of home. The map, globe and frame values are left for the caller.
    pub fn new(palette: &Palette, wind: &Wind, time: f32, fog: &FogLook) -> Self {
        let [a, b, c, d] = waves_for(wind).map(|wave| wave.packed());
        let sun_up = smooth(SUN_UP_EDGE.0, SUN_UP_EDGE.1, palette.sun_dir.y);
        let water = Self {
            zenith: linear(palette.zenith),
            horizon: linear(palette.horizon),
            fog: fog.color,
            sun: palette.sun_dir.extend(sun_up),
            sun_color: linear(palette.sun_color).truncate().extend(smooth(
                DAY_EDGE.0,
                DAY_EDGE.1,
                palette.sun_dir.y,
            )),
            moon: palette
                .moon_dir
                .extend((palette.moon_lux / Palette::MOON_LUX).clamp(0.0, 1.0)),
            wave_a: a,
            wave_b: b,
            wave_c: c,
            wave_d: d,
            params: Vec4::new(time, wind.strength, fog.start, fog.end),
            blend: blend::packed(),
            ..Self::default()
        };
        water
            .of(&Liquid::WATER)
            .over(Lands::of(&PlanetRecord::TEMPERATE))
    }

    /// Returns these values with the sea stirred by `wake`.
    pub fn stirred(self, wake: SeaWakes) -> Self {
        Self { wake, ..self }
    }

    /// Returns these values with the wide floor map centered on sea coordinates `centre`.
    pub fn sounded(self, centre: Vec2) -> Self {
        let turn = self.blend.truncate().truncate();
        Self {
            blend: turn.extend(centre.x).extend(centre.y),
            ..self
        }
    }

    /// Returns these values over the flat sea of `lands` in place of the one they had.
    pub fn over(self, lands: Lands) -> Self {
        Self {
            far: lands.sea_key().extend(0.0).extend(0.0),
            ..self
        }
    }

    /// Returns these values drawing `liquid` in place of the liquid they had.
    pub fn of(self, liquid: &Liquid) -> Self {
        Self {
            shallow: liquid.shallow.extend(liquid.glow),
            deep: liquid.deep.extend(liquid.mirror),
            foam: liquid.foam.extend(liquid.cover),
            ..self
        }
    }
}

/// Hermite interpolation of `x` between `a` and `b`, clamped to 0..1.
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
#[path = "tests_uniform.rs"]
mod tests;

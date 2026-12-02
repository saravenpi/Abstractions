//! The colours of the lands: the palette of home on a world of seas and islands, the look of the class elsewhere.

use bevy::color::{LinearRgba, Srgba};
use bevy::math::{Vec2, Vec3};

use super::Lands;
use crate::world::biome::{Biome, ground_rgb};
use crate::world::shapes::srgb;
use crate::world::surface::Surface;
use crate::world::{SEA_LEVEL, colormap};

/// sRGB colour of the flat sea of a mesh of water, where no shader draws the open sea over it: the planet
/// baked for the far view. It is a full blue, darker and less green than the sky it once copied, and no
/// less blue over red in linear light than that one was, so a world of water reads blue as a ball.
const WATER_RGB: [f32; 3] = [0.10, 0.45, 0.78];

/// How much darker than the open ground steep and high rock is.
const ROCK_SHADE: f32 = 0.72;

/// How much of the liquid colour the floor of a basin of molten rock keeps once it is dry.
const EMBER: f32 = 0.2;

/// Returns the sRGB colour of a linear one.
fn srgb_of(linear: Vec3) -> Vec3 {
    let c = Srgba::from(LinearRgba::rgb(linear.x, linear.y, linear.z));
    Vec3::new(c.red, c.green, c.blue)
}

impl Lands {
    /// Returns the sRGB colour of the low ground the liquid of the class fills or once filled.
    fn basin(self) -> Vec3 {
        let look = self.class.look();
        let (land, sea) = (srgb_of(look.land), srgb_of(look.sea));
        match look.glow > 0.0 {
            true => land.lerp(sea, EMBER),
            false => sea,
        }
    }

    /// Returns the sRGB colour of bare ground of the class: its land colour, darker on rock, and the colour
    /// of its basins on the floors and where `low` ground lies dry below the sea level.
    pub(super) fn bare(self, surface: Surface, low: bool) -> Vec3 {
        let land = srgb_of(self.class.look().land);
        let base = match surface {
            Surface::Rock => land * ROCK_SHADE,
            Surface::Water => self.basin() * 0.6,
            Surface::Shallows | Surface::Reef | Surface::River => self.basin() * 0.9,
            Surface::Pond => self.basin() * 0.8,
            Surface::Sand | Surface::Grass if low => self.basin(),
            _ => land,
        };
        let tint = Vec3::from_array(self.tint.map(|c| f32::from(c) / 100.0));
        (base * tint).clamp(Vec3::ZERO, Vec3::ONE)
    }

    /// Returns the base sRGB colour of `surface` in `biome` at `height` above the sea level.
    ///
    /// A world of seas and islands has the palette of home. Every other class is painted from its look, so
    /// the ground seen from afar is the colour the far view and the sky expect.
    pub fn rgb(self, surface: Surface, biome: Biome, height: f32) -> (f32, f32, f32) {
        if self.temperate() {
            return ground_rgb(surface, biome);
        }
        let c = self.bare(surface, height <= SEA_LEVEL);
        (c.x, c.y, c.z)
    }

    /// Returns the sRGB colour of the flat sea a coarse mesh draws: water as at home, or the liquid of the class.
    pub fn sea_rgb(self) -> [f32; 3] {
        match self.watery() {
            true => WATER_RGB,
            false => srgb_of(self.class.look().sea).to_array(),
        }
    }

    /// Returns the texture coordinates of the texel of the colour lookup that every triangle of the flat
    /// sea of a mesh reads. The ground shader knows the flat sea by it and draws the open sea there.
    pub fn sea_key(self) -> Vec2 {
        let [r, g, b] = self.sea_rgb();
        Vec2::from_array(colormap::uv(srgb(r, g, b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::universe::{PlanetClass, PlanetRecord};

    /// The record of a world with a sea, whose class each test sets.
    const WET: PlanetRecord = PlanetRecord {
        ocean: 0.4,
        ..PlanetRecord::TEMPERATE
    };

    /// The key of the flat sea is the middle of the texel a sea triangle reads, and that texel holds the
    /// colour of the sea within a step of the lookup.
    #[test]
    fn the_key_of_the_sea_is_the_texel_of_the_flat_sea() {
        let image = colormap::image();
        let (data, size) = (image.data.as_ref().unwrap(), image.texture_descriptor.size);
        for class in PlanetClass::ALL {
            let lands = Lands::of(&PlanetRecord { class, ..WET });
            let (rgb, key) = (lands.sea_rgb(), lands.sea_key());
            let at = key * Vec2::new(size.width as f32, size.height as f32);
            assert_eq!(at.fract(), Vec2::splat(0.5), "{class:?}");
            let texel = (at.y as usize * size.width as usize + at.x as usize) * 4;
            for (channel, want) in rgb.into_iter().enumerate() {
                let stored = f32::from(data[texel + channel]) / 255.0;
                assert!((stored - want).abs() <= 1.0 / 31.0, "{class:?}: {stored}");
            }
        }
    }

    /// On a world whose sea glows, no ground colour under any tone of a triangle reads the texel of the
    /// sea, so the glow of that texel lights the sea alone.
    #[test]
    fn no_ground_of_a_glowing_world_reads_the_sea_texel() {
        let glowing = PlanetClass::ALL.into_iter().filter(|c| c.look().glow > 0.0);
        for lands in glowing.map(|class| Lands::of(&PlanetRecord { class, ..WET })) {
            let [r, g, b] = lands.sea_rgb();
            let sea = colormap::uv(srgb(r, g, b));
            let surfaces = [
                Surface::Water,
                Surface::Shallows,
                Surface::Pond,
                Surface::Sand,
            ];
            let spots = surfaces.into_iter().chain([Surface::Grass, Surface::Rock]);
            for (surface, step) in spots.flat_map(|s| (0..=64).map(move |k| (s, k))) {
                let t = 0.92 + 0.16 * step as f32 / 64.0;
                for height in [-8.0, 12.0] {
                    let (r, g, b) = lands.rgb(surface, Biome::Desert, height);
                    assert_ne!(colormap::uv(srgb(r * t, g * t, b * t)), sea, "{surface:?}");
                }
            }
        }
    }
}

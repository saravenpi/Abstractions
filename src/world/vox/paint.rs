//! The colours of dug ground: the top keeps the colour the land has around it, read cell by cell as the
//! near chunk mesh reads it, and the ground under it is soil, then the stone of the planet.

use bevy::prelude::*;

use super::brick::matter;
use super::key::{RegionKey, dir};
use crate::world::colormap;
use crate::world::shapes::srgb;
use crate::world::{Globe, Reading, Surface};

/// sRGB colour of the soil under the surface: the colour dug craters are tinted toward.
const SOIL_RGB: (f32, f32, f32) = (0.24, 0.19, 0.14);

/// First 2 m cell painted along each axis, one past the low edge of the region.
const FIRST: i32 = -1;

/// Last 2 m cell painted along each axis, one past the high edge of the region.
const LAST: i32 = 32;

/// Cells painted along each axis.
const SIDE: i32 = LAST - FIRST + 1;

/// The colour lookups of the ground of a region.
#[derive(Debug, Clone, PartialEq)]
pub struct Paint {
    /// The colour of the top of each 2 m cell.
    tops: Vec<[f32; 2]>,
    /// The colour of soil.
    soil: [f32; 2],
    /// The colour of the stone of the planet.
    stone: [f32; 2],
}

/// Returns the colour lookup of sRGB colour `rgb`.
fn lookup(rgb: (f32, f32, f32)) -> [f32; 2] {
    colormap::uv(srgb(rgb.0, rgb.1, rgb.2))
}

/// Returns the colour of the land over 2 m cell `(i, j)` of region `key` of `globe`, whose original
/// heights `land` gives at metres from the low corner of the region.
fn top(
    globe: &Globe,
    key: RegionKey,
    land: &dyn Fn(f32, f32) -> f32,
    (i, j): (i32, i32),
) -> [f32; 2] {
    let (x, z) = (i as f32 * 2.0 + 1.0, j as f32 * 2.0 + 1.0);
    let way = dir(
        key,
        globe.leaf_level(),
        f64::from(i * 4 + 2),
        f64::from(j * 4 + 2),
    );
    let rise = Vec2::new(
        land(x + 1.0, z) - land(x - 1.0, z),
        land(x, z + 1.0) - land(x, z - 1.0),
    );
    let reading = Reading {
        height: land(x, z),
        slope: rise.length() * 0.5,
    };
    let biome = globe.biome(way);
    let locale = globe.locale(way);
    let bed = globe.mark(way, 0.0);
    let (rgb, _) = globe
        .lands()
        .colour(reading, [biome; 2], Some(&locale), bed);
    lookup(rgb)
}

/// Paints region `key` of `globe`, whose original heights `land` gives at metres from its low corner.
pub fn paint(globe: &Globe, key: RegionKey, land: &dyn Fn(f32, f32) -> f32) -> Paint {
    let cells = (FIRST..=LAST).flat_map(|i| (FIRST..=LAST).map(move |j| (i, j)));
    let tops = cells.map(|cell| top(globe, key, land, cell)).collect();
    let middle = dir(key, globe.leaf_level(), 64.0, 64.0);
    let rock = globe
        .lands()
        .rgb(Surface::Rock, globe.biome(middle), land(32.0, 32.0));
    Paint {
        tops,
        soil: lookup(SOIL_RGB),
        stone: lookup(rock),
    }
}

impl Paint {
    /// Returns the colour lookup of material `stuff` at `(i, j)` in 2 m cells from the low corner.
    pub fn of(&self, stuff: u8, i: f32, j: f32) -> [f32; 2] {
        match stuff {
            matter::TOP => {
                let (i, j) = (i.floor() as i32, j.floor() as i32);
                let (i, j) = (i.clamp(FIRST, LAST) - FIRST, j.clamp(FIRST, LAST) - FIRST);
                self.tops[(i * SIDE + j) as usize]
            }
            matter::SOIL => self.soil,
            _ => self.stone,
        }
    }
}

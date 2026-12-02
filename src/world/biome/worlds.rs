//! The tracts of the worlds that are not alive like home: the dunes, salt pans and badlands of a desert
//! world, the ice of an ice world, the lava and ash of a molten world, and the dust, dark basin floors and
//! pale highlands of a world without air, <https://en.wikipedia.org/wiki/Lunar_mare>.

use super::families::{badlands, salt};
use super::locale::Locale;
use super::rules::{Weights, add};
use super::tract::Tract;
use super::tune::{BASIN, HIGHLAND, ICE_WARM};
use crate::world::islands::smooth;

/// Kelvin under which a desert world is a cold desert, and fully so.
const COLD_DESERT: (f32, f32) = (276.0, 268.0);

/// Metres under the old sea level of a dry world at which its floor is salt, and fully so: its seas dried.
const DRIED: (f32, f32) = (0.0, -30.0);

/// Adds the weights of a desert world and returns the tract of a place that weighs nothing.
pub fn desert(weights: &mut Weights, l: &Locale) -> Tract {
    add(weights, Tract::Dunes, smooth(0.2, 0.06, l.slope));
    add(
        weights,
        Tract::Badlands,
        badlands(l).max(smooth(0.15, 0.45, l.slope)),
    );
    add(
        weights,
        Tract::SaltFlat,
        salt(l) + 2.0 * smooth(DRIED.0, DRIED.1, l.height),
    );
    add(
        weights,
        Tract::ColdDesert,
        2.0 * smooth(COLD_DESERT.0, COLD_DESERT.1, l.temperature),
    );
    Tract::Dunes
}

/// Adds the weights of an ice world: the ice sheet, blue ice where the wind sweeps the snow off, and tundra
/// where a summer thaws its edges. Returns the tract of a place that weighs nothing.
pub fn ice(weights: &mut Weights, l: &Locale) -> Tract {
    add(weights, Tract::IceSheet, 1.0);
    let swept = smooth(0.3, 0.8, l.character) + smooth(0.2, 0.6, l.slope);
    add(weights, Tract::BlueIce, swept);
    add(
        weights,
        Tract::Tundra,
        2.0 * smooth(ICE_WARM, ICE_WARM + 4.0, l.warm),
    );
    Tract::IceSheet
}

/// Adds the weights of a molten world, `volcano` being how volcanic the place is: ash over the high ground,
/// fresh lava round the low ground and the volcanoes. Returns the tract of a place that weighs nothing.
pub fn lava(weights: &mut Weights, l: &Locale, volcano: f32) -> Tract {
    add(weights, Tract::AshPlain, 1.0);
    add(
        weights,
        Tract::LavaField,
        1.5 * smooth(40.0, 0.0, l.height) + 2.0 * volcano,
    );
    Tract::AshPlain
}

/// Adds the weights of a world without air, `pit` being the depth of an impact basin there in metres:
/// dust, the dark lava floors of the basins and of the low ground, and the pale highlands. Returns the tract
/// of a place that weighs nothing.
pub fn airless(weights: &mut Weights, l: &Locale, pit: f32) -> Tract {
    add(weights, Tract::DustPlain, 1.0);
    let floor = smooth(BASIN.0, BASIN.1, pit) + smooth(0.0, -500.0, l.height);
    add(weights, Tract::DarkPlain, 2.0 * floor);
    add(
        weights,
        Tract::Highland,
        1.5 * smooth(HIGHLAND.0, HIGHLAND.1, l.height),
    );
    Tract::DustPlain
}

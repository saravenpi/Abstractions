//! The tracts inside each biome of a living world and the weight of each, from the warm season, the wetness,
//! the distance from the sea, the slope and the slow character noise. Boundaries follow the Whittaker and
//! Köppen tables: rainforest over about 250 cm of rain and savanna under it, no trees under a 10 C summer,
//! <https://en.wikipedia.org/wiki/Biome>, <https://en.wikipedia.org/wiki/K%C3%B6ppen_climate_classification>.

use super::Biome;
use super::locale::Locale;
use super::tract::Tract;
use super::tune::{ICE_WARM, TREE_WARM};
use crate::world::islands::smooth;

/// Weight of the tract a biome holds where nothing else is called for: a little under the full weight of a
/// tract whose conditions are fully met, so that one wins outright.
const BASE: f32 = 0.8;

/// The tracts of one biome and their weights at a place.
type Kinds = [(Tract, f32); 4];

/// Returns the tracts of `family` and their weights at `locale`.
pub fn kinds(family: Biome, locale: &Locale) -> Kinds {
    match family {
        Biome::Forest | Biome::Tropical | Biome::Taiga => wet(family, locale),
        Biome::Meadow | Biome::Cherry | Biome::Desert => dry(family, locale),
    }
}

/// Returns the tracts of the forest, the tropics and the taiga: the trees thin to woodland in drier air,
/// to boreal forest in the cold, to savanna in the dry season of the tropics, and give way to tundra and
/// ice where the summer is too short.
fn wet(family: Biome, l: &Locale) -> Kinds {
    let m = l.moisture;
    match family {
        Biome::Forest => [
            (Tract::Forest, BASE),
            (Tract::Woodland, smooth(0.5, 0.3, m)),
            (Tract::BorealForest, smooth(276.0, 270.0, l.temperature)),
            (Tract::Woodland, 0.0),
        ],
        Biome::Tropical => [
            (Tract::Rainforest, smooth(0.9, 1.4, m)),
            (Tract::Savanna, smooth(1.4, 0.9, m)),
            (Tract::Shrubland, smooth(0.55, 0.4, m)),
            (Tract::Savanna, 0.0),
        ],
        _ => [
            (
                Tract::BorealForest,
                smooth(TREE_WARM - 2.0, TREE_WARM + 2.0, l.warm),
            ),
            (
                Tract::Tundra,
                smooth(TREE_WARM + 2.0, TREE_WARM - 2.0, l.warm),
            ),
            (
                Tract::IceSheet,
                2.0 * smooth(ICE_WARM + 2.0, ICE_WARM - 2.0, l.warm),
            ),
            (Tract::ColdDesert, smooth(0.12, 0.04, m)),
        ],
    }
}

/// Returns the tracts of the meadow, the cherry grove and the desert: grass that turns to steppe far
/// inland, to shrubland in dry air and to badlands on dry steep ground, open woods in the cool dry groves,
/// and dunes, salt flats and badlands in the desert.
fn dry(family: Biome, l: &Locale) -> Kinds {
    let m = l.moisture;
    match family {
        Biome::Meadow => [
            (Tract::Grassland, BASE),
            (Tract::Steppe, steppe(l)),
            (
                Tract::Shrubland,
                smooth(0.125, 0.025, m) + 0.5 * smooth(0.3, 0.7, l.character),
            ),
            (Tract::Badlands, badlands(l)),
        ],
        Biome::Cherry => [
            (Tract::Woodland, BASE),
            (Tract::Shrubland, smooth(0.2, 0.08, m)),
            (Tract::Steppe, steppe(l)),
            (Tract::Woodland, 0.0),
        ],
        _ => [
            (Tract::Dunes, smooth(0.2, 0.06, l.slope)),
            (Tract::Badlands, badlands(l)),
            (Tract::SaltFlat, salt(l)),
            (Tract::Shrubland, smooth(0.25, 0.4, m)),
        ],
    }
}

/// Returns the weight of steppe: deep inland, where the sea no longer evens out the year, and in the middle
/// of the dry range of the meadow, between the tall grass of its wetter part and the shrubland of its
/// driest, as the Whittaker table orders them.
fn steppe(l: &Locale) -> f32 {
    let m = l.moisture;
    smooth(0.2, 0.6, l.inland) * smooth(0.25, 0.18, m) * smooth(0.03, 0.1, m)
}

/// Returns the weight of badlands: dry steep ground, gullied where the character noise says so.
pub fn badlands(l: &Locale) -> f32 {
    smooth(0.15, 0.45, l.slope + 0.2 * l.character) * smooth(0.45, 0.2, l.moisture)
}

/// Returns the weight of a salt flat: a flat low floor deep inland, where the water that runs in only
/// leaves by drying, <https://en.wikipedia.org/wiki/Dry_lake>.
pub fn salt(l: &Locale) -> f32 {
    2.0 * smooth(0.5, 0.8, l.inland) * smooth(0.03, 0.005, l.slope) * smooth(60.0, 10.0, l.height)
}

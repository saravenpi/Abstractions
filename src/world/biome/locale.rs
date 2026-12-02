//! Locales: the one answer to "what is this place", read by the terrain colour, the globe from orbit, the
//! map, the computer and the weather. A locale holds the fields of the place and the blend of tracts they
//! give, each a consequence of the climate, the shape of the ground and the class of the planet.

use super::Biome;
use super::blend::Blend;
use super::tract::Tract;
use super::tune::CLIFF;
use crate::world::surface::{Lines, Surface};

/// Inland measure under which steep rock by the sea is a sea cliff.
const COAST: f32 = 0.15;

/// What one place of a planet is: its fields, its biome and its tracts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Locale {
    /// Annual mean air temperature in kelvin, with the warmth a slope facing the equator gains.
    pub temperature: f32,
    /// Mean air temperature of the warm season in kelvin: the annual mean plus the swing of the year, which
    /// grows with the tilt, the latitude and the distance from the sea.
    pub warm: f32,
    /// Wetness, 1 being the wetness of the coasts of home, after the rain shadow of ranges upwind.
    pub moisture: f32,
    /// How deep the place lies in the rain shadow of a range upwind, from 0 to 1.
    pub shadow: f32,
    /// How far inland the place is, from about -1 out at sea to about 1 deep inland.
    pub inland: f32,
    /// Height of the ground in metres above the sea level.
    pub height: f32,
    /// Rise over run of the ground.
    pub slope: f32,
    /// The slow noise that tells two tracts of one climate apart, from about -1 to 1.
    pub character: f32,
    /// Where trees stop, rock lies bare and snow lasts, here.
    pub lines: Lines,
    /// True when a liquid fills the low ground of the planet.
    pub sea: bool,
    /// The biome of the place: what plants, creatures and sounds follow.
    pub family: Biome,
    /// The tracts of the place and their shares.
    pub blend: Blend,
}

impl Locale {
    /// Returns the tract of the place on open ground: the one of largest share.
    pub fn tract(&self) -> Tract {
        self.blend.main()
    }

    /// Returns the tract of the place where `surface` covers it: the water, the rock, the snow and the beach
    /// name the place before its climate does.
    pub fn tract_on(&self, surface: Surface) -> Tract {
        match surface {
            Surface::Water | Surface::Shallows => Tract::Sea,
            Surface::Reef => Tract::Reef,
            Surface::River => Tract::River,
            Surface::Pond => Tract::Pond,
            Surface::Snow => self.frozen(),
            Surface::Rock => self.rocky(),
            Surface::Sand if self.sea && self.family != Biome::Desert => Tract::Beach,
            Surface::Sand | Surface::Grass => self.tract(),
        }
    }

    /// Returns the tract of snow that lies all year: the ice of an ice world, a glacier elsewhere.
    fn frozen(&self) -> Tract {
        match self.tract() {
            Tract::IceSheet | Tract::BlueIce => self.tract(),
            _ => Tract::Glacier,
        }
    }

    /// Returns the tract of bare rock: the lava of a volcano, a cliff by the sea, bare rock elsewhere.
    fn rocky(&self) -> Tract {
        let tract = self.tract();
        if matches!(tract, Tract::Volcano | Tract::LavaField | Tract::BlueIce) {
            tract
        } else if self.sea && self.height < CLIFF && self.inland < COAST {
            Tract::SeaCliff
        } else {
            Tract::BareRock
        }
    }
}

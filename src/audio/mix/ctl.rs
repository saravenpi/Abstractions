//! What the ambience, the flight gear and the ships follow, read from the smoothed shared values.

use super::Mixer;
use crate::audio::ambience::AirCtl;
use crate::audio::planet::class;
use crate::audio::shared::Param;
use crate::audio::spatial::Absorb;
use crate::audio::suit::SuitCtl;
use crate::universe::PlanetClass;

impl Mixer {
    /// Returns what the ambience follows.
    pub(super) fn air_ctl(&self) -> AirCtl {
        let world = class(self.targets[Param::Class as usize]);
        AirCtl {
            wind: self.at(Param::Wind),
            shore: self.at(Param::Shore),
            shore_side: self.at(Param::ShoreSide) * 2.0 - 1.0,
            molten: world == PlanetClass::Lava,
            deep: world == PlanetClass::GasGiant,
            submerged: self.at(Param::Submerged),
            cabin: self.at(Param::Cabin),
            space: self.at(Param::Space),
            rain: self.at(Param::Rain),
            dust: self.at(Param::Dust),
            chirr: self.at(Param::Chirr),
            day: self.at(Param::Day),
        }
    }

    /// Returns what the flight gear follows.
    pub(super) fn suit_ctl(&self) -> SuitCtl {
        SuitCtl {
            rush: self.at(Param::Rush),
            boost: self.at(Param::Boost),
            flutter: self.at(Param::Flutter),
            speed: self.at(Param::Speed),
            buffet: self.at(Param::Buffet),
        }
    }

    /// Returns how the air around the listener takes the high end with distance.
    pub(super) fn absorb(&self) -> Absorb {
        Absorb {
            far: self.targets[Param::AirFar as usize],
            slope: self.targets[Param::AirSlope as usize],
        }
    }
}

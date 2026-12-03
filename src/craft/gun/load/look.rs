//! How a load reads: the stone of its core, the colour its tracer glows and its impact throws, and
//! the kind of blow the effects and the sounds of a fight play for it.

use super::Load;
use crate::combat::Blow;
use crate::craft::matter::Mineral;

impl Load {
    /// Returns the stone the core of a special round is, the one every recipe of the load asks for
    /// exactly once: its density sets the energy of the round, its hardness what it goes through,
    /// and its colour the picture of the item. A plain round keeps the stone it was cast from.
    pub fn core(self) -> Option<Mineral> {
        match self {
            Load::Plain => None,
            Load::Piercing => Some(Mineral::Flint),
            Load::Explosive => Some(Mineral::Copper),
            Load::Poison => Some(Mineral::Malachite),
            Load::Fire => Some(Mineral::Pyrite),
            Load::Sleep => Some(Mineral::Amethyst),
            Load::Shock => Some(Mineral::Quartz),
        }
    }

    /// Returns the linear RGB colour the tracer of the load glows and its impact throws: steel
    /// white for piercing, orange for explosive, sickly green for poison, red for fire, violet for
    /// sleep, cold white blue for shock. A plain round glows the colour of its stone.
    pub fn hint(self) -> Option<[f32; 3]> {
        match self {
            Load::Plain => None,
            Load::Piercing => Some([0.85, 0.88, 0.95]),
            Load::Explosive => Some([1.0, 0.45, 0.08]),
            Load::Poison => Some([0.42, 0.9, 0.12]),
            Load::Fire => Some([1.0, 0.25, 0.04]),
            Load::Sleep => Some([0.62, 0.45, 1.0]),
            Load::Shock => Some([0.55, 0.9, 1.0]),
        }
    }

    /// Returns the blow a round of this load lands, for the marks and the sounds of a fight: a
    /// blast for the burst of a shell or an explosive round, else a shot for a plain round, a
    /// thrust for a piercing one, spit for poison and sleep, a blunt hot blow for fire and a slash
    /// of white for shock.
    pub fn blow(self, blast: bool) -> Blow {
        if blast {
            return Blow::Blast;
        }
        match self {
            Load::Plain => Blow::Shot,
            Load::Piercing => Blow::Pierce,
            Load::Explosive => Blow::Blast,
            Load::Poison | Load::Sleep => Blow::Spit,
            Load::Fire => Blow::Blunt,
            Load::Shock => Blow::Slash,
        }
    }
}

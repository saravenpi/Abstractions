//! The kinds of cave a planet makes and the mouths they open by. The ground over a site says which:
//! ice where it freezes, lava tubes where volcanoes or lava are, sea caves in coastal cliffs, crevices
//! in steep dry rock, karst in wet ground, and crystal grottos in the dry rock left over. Sources:
//! sea caves, <https://www.nps.gov/subjects/caves/sea-or-littoral-caves.htm>; dolines,
//! <https://en.wikipedia.org/wiki/Doline>; lava tube skylights,
//! <https://www.britannica.com/science/cave/Volcanic-and-tectonic-caves>; glacier caves,
//! <https://en.wikipedia.org/wiki/Glacier_cave>.

use super::plan::CaveBiome;
use super::tune::{CANYON, CLIFF, CONE, FROST, GENTLE, SHORE, SHORE_TOP, VARIETY, WET};
use crate::universe::PlanetClass;
use crate::world::biome::Tract;
use crate::world::globe::Crust;

/// What shapes a cave: the rock it is cut in and the way it was cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaveKind {
    /// Dissolved in wet limestone ground: a winding tunnel to a tall chamber with columns.
    Karst,
    /// Left by a drained lava flow: a long, wide, low tube that barely falls.
    LavaTube,
    /// Melted through ice by water: smooth blue walls hung with icicles.
    Ice,
    /// Cut by waves into a coastal cliff: short, wide and level, kept above the sea.
    Sea,
    /// A joint opened in steep dry rock: a narrow slot far taller than wide.
    Crevice,
    /// A crystal grotto in old dry rock: the cave the game first had.
    Grotto,
}

impl CaveKind {
    /// Every kind, in a stable order.
    pub const ALL: [CaveKind; 6] = [
        CaveKind::Karst,
        CaveKind::LavaTube,
        CaveKind::Ice,
        CaveKind::Sea,
        CaveKind::Crevice,
        CaveKind::Grotto,
    ];
}

/// How a cave opens to the surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mouth {
    /// In the side of a steep slope, under an overhanging brow: the way in runs into the hill.
    Cliff,
    /// A collapse in fairly flat ground with a rim of rubble: a doline, a lava skylight or a moulin.
    Sinkhole,
    /// On a middling slope under a rock arch that spans the hole.
    Arch,
}

/// What a cave site reads of the ground over it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// Annual mean air temperature in kelvin.
    pub temperature: f32,
    /// Wetness, 1 being the wetness of the coasts of home.
    pub moisture: f32,
    /// How far inland, from about -1 out at sea to about 1 deep inland.
    pub inland: f32,
    /// Height of the ground in metres above sea level.
    pub height: f32,
    /// Rise over run of the ground at the site.
    pub slope: f32,
    /// True when a liquid sea fills the low ground of the planet.
    pub sea: bool,
    /// The tract of the place, or nothing on the legacy plane.
    pub tract: Option<Tract>,
    /// Height of the volcanoes there as a share of the highest mountains, from the plates.
    pub cone: f32,
    /// The crust of the plate there, or nothing on a world too small for plates.
    pub crust: Option<Crust>,
}

impl Ground {
    /// Returns true when the ground freezes: an ice world, ice or tundra tracts, or cold air.
    fn frozen(&self, class: PlanetClass) -> bool {
        let icy = matches!(
            self.tract,
            Some(Tract::IceSheet | Tract::BlueIce | Tract::Glacier | Tract::Tundra)
        );
        class == PlanetClass::Ice || icy || self.temperature < FROST
    }

    /// Returns true when the ground is volcanic: a molten world, a volcano cone, lava or basin lava.
    fn volcanic(&self, class: PlanetClass) -> bool {
        let lava = matches!(
            self.tract,
            Some(Tract::Volcano | Tract::LavaField | Tract::AshPlain | Tract::DarkPlain)
        );
        class == PlanetClass::Lava || lava || self.cone > CONE
    }

    /// Returns true when the site is a cliff over the sea.
    fn coastal(&self) -> bool {
        self.sea && self.inland < SHORE && self.height < SHORE_TOP && self.slope >= CLIFF
    }

    /// Returns true when the site is steep dry rock: a canyon wall or a bare scarp.
    fn rocky(&self) -> bool {
        let bare = matches!(
            self.tract,
            Some(Tract::Badlands | Tract::BareRock | Tract::ColdDesert | Tract::Highland)
        );
        self.slope >= CANYON || (bare && self.slope >= GENTLE)
    }

    /// Returns true when the ground is wet enough on an oceanic or continental shelf for limestone to
    /// form and dissolve.
    fn soluble(&self, class: PlanetClass) -> bool {
        let watered = matches!(class, PlanetClass::Island | PlanetClass::Ocean);
        watered && self.moisture >= WET && self.crust != Some(Crust::Oceanic)
    }
}

/// Returns the kind of cave `ground` of a planet of `class` holds, `roll` in `0..1` being the dice of
/// the cave: below [`VARIETY`] it is a crystal grotto whatever the ground.
pub fn pick(class: PlanetClass, ground: &Ground, roll: f64) -> CaveKind {
    if roll < VARIETY {
        CaveKind::Grotto
    } else if ground.frozen(class) {
        CaveKind::Ice
    } else if ground.volcanic(class) {
        CaveKind::LavaTube
    } else if ground.coastal() {
        CaveKind::Sea
    } else if ground.rocky() {
        CaveKind::Crevice
    } else if ground.soluble(class) {
        CaveKind::Karst
    } else {
        CaveKind::Grotto
    }
}

/// Returns the mouth a cave of `kind` opens by on ground of rise over run `slope`, or nothing when the
/// ground cannot hold one: a sea cave, a crevice or a grotto never opens in flat ground. Steep ground
/// takes a cliff mouth, middling ground an arch, flat ground a collapse.
pub fn mouth_for(kind: CaveKind, slope: f32) -> Option<Mouth> {
    let collapses = matches!(kind, CaveKind::Karst | CaveKind::LavaTube | CaveKind::Ice);
    if slope >= CLIFF {
        Some(Mouth::Cliff)
    } else if slope >= GENTLE {
        let arched = matches!(kind, CaveKind::LavaTube | CaveKind::Ice);
        Some(if arched { Mouth::Cliff } else { Mouth::Arch })
    } else {
        collapses.then_some(Mouth::Sinkhole)
    }
}

/// Returns the life that glows in a cave of `kind`, `alive` when the planet carries life and `roll`
/// in `0..1` its dice: fungi and glowing vines where life is, crystals where it is not.
pub fn biome_for(kind: CaveKind, alive: bool, roll: f64) -> CaveBiome {
    match (kind, alive) {
        (CaveKind::Ice | CaveKind::Grotto, _) | (_, false) => CaveBiome::CrystalSpire,
        (CaveKind::Sea, true) => CaveBiome::BioluminescentGrotto,
        (CaveKind::Karst, true) if roll < 0.5 => CaveBiome::BioluminescentGrotto,
        _ => CaveBiome::MycelialDepths,
    }
}

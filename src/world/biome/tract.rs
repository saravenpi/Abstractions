//! Tracts: the kinds of land a place can be, each a consequence of the climate, the shape of the ground and
//! the class of its planet, with the short plain name the map, the computer and the journey show.

/// The kind of land at a place. A tract never picks the plants: the [`super::Biome`] of the place does, and
/// every living tract lies inside one biome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tract {
    /// Hot and very wet: closed tall forest.
    Rainforest,
    /// Hot with a dry season: grass with scattered trees.
    Savanna,
    /// A flat hot coast at the tide line: trees standing in mud.
    Mangrove,
    /// Mild and wet: broadleaf woods.
    Forest,
    /// Mild and drier: open woods with glades.
    Woodland,
    /// Mild and fairly dry: tall grass.
    Grassland,
    /// Dry and far from the sea: short grass under wide skies.
    Steppe,
    /// Dry: low bushes on thin soil.
    Shrubland,
    /// Hot and dry: sand piled by the wind.
    Dunes,
    /// Dry, steep and soft: gullied bare slopes.
    Badlands,
    /// A dry closed basin: a white crust of salt.
    SaltFlat,
    /// Cold and dry: gravel and frost-shattered stone.
    ColdDesert,
    /// Cold with a short warm season: dark conifers.
    BorealForest,
    /// Too cold a summer for trees: moss, lichen and sedge.
    Tundra,
    /// Above the tree line of a mountain: grass and flowers.
    AlpineMeadow,
    /// A flat wet lowland: reeds and standing water.
    Marsh,
    /// The flanks of a volcano: dark lava and ash.
    Volcano,
    /// Ice that never melts over the land.
    IceSheet,
    /// Ice swept bare of snow by the wind.
    BlueIce,
    /// The fine grey dust of a world without air.
    DustPlain,
    /// The dark lava floor of an old impact basin on a world without air.
    DarkPlain,
    /// The pale old ground of a world without air, high above its basins.
    Highland,
    /// Fresh lava around the low ground of a molten world.
    LavaField,
    /// Ash and cinder over a molten world.
    AshPlain,
    /// The cloud deck of a world with no ground.
    CloudDeck,
    /// Sand at the edge of the sea.
    Beach,
    /// Steep rock over the sea.
    SeaCliff,
    /// Rock too steep or too high for soil.
    BareRock,
    /// Snow and ice that last the year round on the land.
    Glacier,
    /// Open water.
    Sea,
    /// Coral on a shallow sea floor.
    Reef,
    /// The bed of a river.
    River,
    /// A small pond inland.
    Pond,
}

/// Number of tracts.
pub const COUNT: usize = 33;

/// The plain name of each tract, in the order of the variants.
#[rustfmt::skip]
const NAMES: [&str; COUNT] = [
    "Rainforest", "Savanna", "Mangrove", "Forest", "Woodland", "Grassland", "Steppe", "Shrubland",
    "Dunes", "Badlands", "Salt flat", "Cold desert", "Boreal forest", "Tundra", "Alpine meadow", "Marsh",
    "Volcano", "Ice sheet", "Blue ice", "Dust plain", "Dark plain", "Highland", "Lava field", "Ash plain",
    "Cloud deck", "Beach", "Sea cliff", "Bare rock", "Glacier", "Sea", "Reef", "River", "Pond",
];

impl Tract {
    /// Every tract, in the order of the variants.
    #[rustfmt::skip]
    pub const ALL: [Tract; COUNT] = [
        Tract::Rainforest, Tract::Savanna, Tract::Mangrove, Tract::Forest, Tract::Woodland,
        Tract::Grassland, Tract::Steppe, Tract::Shrubland, Tract::Dunes, Tract::Badlands, Tract::SaltFlat,
        Tract::ColdDesert, Tract::BorealForest, Tract::Tundra, Tract::AlpineMeadow, Tract::Marsh,
        Tract::Volcano, Tract::IceSheet, Tract::BlueIce, Tract::DustPlain, Tract::DarkPlain,
        Tract::Highland, Tract::LavaField, Tract::AshPlain, Tract::CloudDeck, Tract::Beach,
        Tract::SeaCliff, Tract::BareRock, Tract::Glacier, Tract::Sea, Tract::Reef, Tract::River,
        Tract::Pond,
    ];

    /// Returns the short plain name of the tract, such as "Boreal forest", for the map, the computer and
    /// the journey.
    pub fn name(self) -> &'static str {
        NAMES[self as usize]
    }

    /// Returns true when the ground of the tract is bare: no plant cover holds the dust down, so the wind
    /// can lift it.
    pub fn bare(self) -> bool {
        matches!(
            self,
            Tract::Dunes
                | Tract::Badlands
                | Tract::SaltFlat
                | Tract::ColdDesert
                | Tract::DustPlain
                | Tract::DarkPlain
                | Tract::Highland
                | Tract::AshPlain
                | Tract::Beach
        )
    }

    /// Returns true when the tract is water rather than land.
    pub fn water(self) -> bool {
        matches!(self, Tract::Sea | Tract::Reef | Tract::River | Tract::Pond)
    }
}

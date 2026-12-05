//! Tuning constants of the rocks: when a quarried rock is drawn again, where a stone comes to rest,
//! and where and how often each ore lies underground.

use super::Mineral;
use crate::universe::PlanetClass;
use crate::world::propmesh::Plant;

/// Share of its size a quarried rock must lose before its chunk draws it smaller, unitless: a rebuild
/// of the props of a chunk is not worth a smaller rock than that.
pub const SHRINK_STEP: f32 = 0.01;

/// Most mass in kilograms a rock gives before it is gone: a few blows break any rock, and every blow
/// shrinks it in view.
pub const QUARRY_MAX: f32 = 20.0;

/// Most mass in kilograms a crystal of dug ground or a mineral node of a cave gives before it is
/// gone: one good find of about twenty units of ore, not a pack full.
pub const NODE_MAX: f32 = 5.0;

/// Mass in kilograms under which what is left of a rock counts as nothing: the rock is gone.
pub const LEAST: f32 = 1.0e-3;

/// Angle of repose of every stone that rests on the ground, in degrees: the steepest slope it lies on
/// without rolling or sliding off. Blocky basalt and crystals hold steepest, rounded nodules and slick
/// ice least; rock on rock sits near 35 degrees.
pub const REPOSE: [(Plant, f32); 13] = [
    (Plant::Rock, 38.0),
    (Plant::Quartz, 37.0),
    (Plant::Obsidian, 36.0),
    (Plant::Ironstone, 36.0),
    (Plant::Brimstone, 35.0),
    (Plant::Boulder, 34.0),
    (Plant::Jade, 34.0),
    (Plant::Sandstone, 33.0),
    (Plant::Malachite, 33.0),
    (Plant::Flint, 32.0),
    (Plant::Siderite, 32.0),
    (Plant::IceRock, 28.0),
    (Plant::SmoothRock, 28.0),
];

/// Radius of the ring of ground a stone is weighed against, in metres: three cells of the finest mesh.
pub const RING: f32 = 6.0;

/// Height in metres a spot may stand over the mean of its ring and still hold a stone: past it the
/// spot is a crest, a ridge or a peak a stone would roll off.
pub const CREST: f32 = 0.6;

/// Most stones a hollow holds against flat ground, unitless: a hollow as deep under its ring as
/// [`CREST`] gathers this many times the stones of flat ground.
pub const HOLLOW: f32 = 2.0;

/// Step of the difference that measures the slope under a stone on the legacy plane, in metres.
pub const STEP: f32 = 1.0;

/// The hard stones a plain rock of the tables can be, each with its share where they all lie: basalt
/// most, then flint, then obsidian, plus planetary minerals where the record allows them.
pub const LODES: [(Mineral, f32); 9] = [
    (Mineral::Basalt, 0.5),
    (Mineral::Flint, 0.3),
    (Mineral::Obsidian, 0.2),
    (Mineral::Quartz, 0.28),
    (Mineral::Jade, 0.16),
    (Mineral::Ironstone, 0.24),
    (Mineral::Malachite, 0.14),
    (Mineral::Brimstone, 0.18),
    (Mineral::Siderite, 0.12),
];

/// Share of the pick of a hard stone that is drawn at random rather than read from the lode, unitless:
/// a field of rocks is mostly one stone with a few others in it.
pub const LODE_MIX: f32 = 0.25;

/// Frequency of the lode field, per metre: one field of a stone is about a hundred metres across.
pub const LODE_FREQ: f64 = 0.012;

/// Every solid class of world, for a seam found under all of them.
const SOLID: &[PlanetClass] = &[
    PlanetClass::Ocean,
    PlanetClass::Island,
    PlanetClass::Desert,
    PlanetClass::Ice,
    PlanetClass::Lava,
    PlanetClass::Barren,
];

/// The underground seams: the shallowest depth in metres a vein of each ore starts at, and the
/// classes of world it lies under. Copper, quartz, siderite and corundum lie under every solid world,
/// so the pickaxe ladder climbs on any of them: copper lies 0.6 m down where a stone pick reaches,
/// siderite 2 m where a copper pick reaches, corundum 3.5 m where a siderite pick reaches. Lonsdaleite
/// lies 9 m down, under the 8.5 m a corundum pick digs to, so only the moissanite pick, which digs
/// without limit, reaches its veins.
pub const SEAMS: [(Mineral, f32, &[PlanetClass]); 16] = [
    (Mineral::Copper, 0.6, SOLID),
    (Mineral::Quartz, 1.0, SOLID),
    (Mineral::Siderite, 2.0, SOLID),
    (Mineral::Corundum, 3.5, SOLID),
    (Mineral::Cryolite, 0.7, &[PlanetClass::Ice]),
    (
        Mineral::Pyrite,
        0.8,
        &[PlanetClass::Island, PlanetClass::Desert, PlanetClass::Lava],
    ),
    (
        Mineral::Cinnabar,
        1.0,
        &[PlanetClass::Desert, PlanetClass::Lava],
    ),
    (
        Mineral::Galena,
        1.2,
        &[PlanetClass::Island, PlanetClass::Ice, PlanetClass::Barren],
    ),
    (
        Mineral::Amethyst,
        1.5,
        &[PlanetClass::Ocean, PlanetClass::Island],
    ),
    (
        Mineral::Cobaltite,
        1.6,
        &[PlanetClass::Ocean, PlanetClass::Ice, PlanetClass::Barren],
    ),
    (
        Mineral::Ilmenite,
        1.8,
        &[PlanetClass::Desert, PlanetClass::Lava, PlanetClass::Barren],
    ),
    (
        Mineral::Chromite,
        2.2,
        &[PlanetClass::Desert, PlanetClass::Lava, PlanetClass::Barren],
    ),
    (
        Mineral::Wolframite,
        3.2,
        &[PlanetClass::Ice, PlanetClass::Lava, PlanetClass::Barren],
    ),
    (
        Mineral::Osmium,
        5.0,
        &[PlanetClass::Ice, PlanetClass::Lava, PlanetClass::Barren],
    ),
    (
        Mineral::Moissanite,
        5.5,
        &[PlanetClass::Desert, PlanetClass::Lava, PlanetClass::Barren],
    ),
    (
        Mineral::Lonsdaleite,
        9.0,
        &[
            PlanetClass::Desert,
            PlanetClass::Ice,
            PlanetClass::Lava,
            PlanetClass::Barren,
        ],
    ),
];

/// Depth in metres under which a surface stone other than basalt, flint or ice is found by digging
/// where it crops out.
pub const OUTCROP_ROOT: f32 = 0.9;

/// How often a vein of each stone turns up where it can, unitless weights of the pick among the
/// veins open at a depth: common rock most, the deep crystals least, so a lonsdaleite vein is about
/// one in fifty of the veins open at 9 m and not one in twenty. The ores the pickaxe ladder climbs
/// on are kept findable on the home world, where a vein holds one mineral over [`VEIN_METRES`]:
/// copper, the first rung, weighs as much as basalt and is one vein in three at 0.7 m and still one
/// in five or six at 2 m, siderite is one in eighteen at 2 m and corundum one in twenty-eight at
/// 3.5 m, so the tunnel that finds the next rung is some hundreds of metres long and not a
/// kilometre.
pub const RARITY: [(Mineral, f32); 24] = [
    (Mineral::Basalt, 1.0),
    (Mineral::Obsidian, 0.6),
    (Mineral::Flint, 0.8),
    (Mineral::Ice, 1.0),
    (Mineral::Quartz, 0.8),
    (Mineral::Jade, 0.3),
    (Mineral::Ironstone, 0.6),
    (Mineral::Malachite, 0.3),
    (Mineral::Brimstone, 0.5),
    (Mineral::Siderite, 0.3),
    (Mineral::Copper, 1.0),
    (Mineral::Pyrite, 0.4),
    (Mineral::Galena, 0.35),
    (Mineral::Cobaltite, 0.25),
    (Mineral::Cinnabar, 0.2),
    (Mineral::Amethyst, 0.2),
    (Mineral::Ilmenite, 0.25),
    (Mineral::Cryolite, 0.3),
    (Mineral::Chromite, 0.2),
    (Mineral::Wolframite, 0.12),
    (Mineral::Corundum, 0.2),
    (Mineral::Osmium, 0.04),
    (Mineral::Moissanite, 0.03),
    (Mineral::Lonsdaleite, 0.02),
];

/// Metres of the wavelength of the Perlin field the veins of a planet follow.
pub const VEIN_SPAN: f64 = 9.0;

/// Value of the vein field under which a point lies in a vein, unitless: a band about a metre wide.
pub const VEIN_WIDTH: f32 = 0.11;

/// Metres of soil over the rock, measured down the normal from the drawn ground: no vein shows in it.
pub const SOIL_DEPTH: f32 = 0.6;

/// Share of the colour of its mineral the middle of a vein takes on a wall, from 0 to 1.
pub const VEIN_TINT: f32 = 0.85;

/// Size of the cells of planet space one mineral fills along a vein, in metres: a vein changes its
/// mineral at most this often along its band.
pub const VEIN_METRES: f64 = 18.0;

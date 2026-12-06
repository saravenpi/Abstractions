//! Tuning constants of the forests and of the trees in them: how wide forests are, where they thin out, how
//! close their trees stand, how old and how tall the trees grow, and what a chunk of forest may hold.

use crate::world::Tract;

/// Wavelengths in metres of the two noises a forest is read from: the regions that carry one, and the
/// clearings inside it.
pub const SPANS: [f64; 2] = [1100.0, 170.0];

/// Salts of the planet seed the two forest noises are drawn from.
pub const SALTS: [u32; 2] = [0xF0E5, 0x61AE];

/// Forest level a planet is cut at when its plant cover is the patchiest, and how much lower the lushest
/// planet cuts it, unitless: a lush world is wooded over most of its covered land, a patchy one in a few
/// regions.
pub const CUT: (f32, f32) = (0.78, 0.4);

/// Half the width of the easing from open ground to dense forest, in forest level: with the region noise it
/// makes a forest edge about 150 m of woodland wide.
pub const EDGE: f32 = 0.13;

/// Forest level a unit of moisture past [`DAMP`] adds, unitless.
pub const RAIN: f32 = 0.6;

/// Moisture, where 1 is the wetness of the coasts of home, at which rain neither helps nor hinders a forest.
pub const DAMP: f32 = 0.45;

/// Moisture under which no forest grows, and by which a forest has all the water it needs.
pub const THIRST: (f32, f32) = (0.12, 0.32);

/// Kelvin at which trees stop for the cold, and by which they stand as thick as elsewhere.
pub const CHILL: (f32, f32) = (255.0, 268.0);

/// Kelvin from which a forest thins for the heat, and at which it is gone.
pub const SCORCH: (f32, f32) = (312.0, 326.0);

/// Value of the clearing noise under which a glade is bare of forest, and over which the forest is whole.
pub const GLADE: (f32, f32) = (-0.42, -0.26);

/// Kelvin under which a forest is boreal, and over which a wet one is a rainforest.
pub const BANDS: (f32, f32) = (277.0, 296.0);

/// Moisture under which a forest is a dry woodland, and over which a warm one is a rainforest.
pub const WET: (f32, f32) = (0.35, 0.8);

/// Slope, rise over run, from which a forest thins, and at which no forest holds.
pub const STEEP: (f32, f32) = (0.45, 0.95);

/// Metres above the sea under which no forest stands, and by which it is whole: the shore margin.
pub const STRAND: (f32, f32) = (0.6, 4.0);

/// Metres from the reserved ground of the home base within which no forest stands, and by which it is whole:
/// room to land, to build and to see the sky.
pub const HOME: (f32, f32) = (40.0, 120.0);

/// Metres from the reserved ground of the home base within which no tree stands at all, and by which lone
/// trees stand as thick as elsewhere: the ship comes down past them.
pub const HOME_TREES: (f32, f32) = (20.0, 50.0);

/// Surface pressure, in the units of the planet record (1 at home), under which no forest grows: an airless
/// world dries a leaf out.
pub const AIRLESS: f32 = 0.05;

/// Share of the tree chance of open ground a tree keeps outside a forest, and how many times that chance it
/// gets in a dense one, unitless: scattered trees on the plains, crowns that touch in the forest.
pub const TREES: (f32, f32) = (0.45, 3.2);

/// How much thicker shrubs and rosettes grow under the densest forest, unitless.
pub const UNDERGROWTH: f32 = 0.7;

/// Times more tries the pass of the big props makes on a chunk of dense forest, unitless.
pub const FOREST_TRIES: f32 = 2.0;

/// Most big props on one chunk of `CHUNK_SIZE` metres of dense forest, rocks and shrubs included: about 140
/// trees a hectare, against 300 to 600 in a real forest, so the robot and the animals can walk through.
pub const FOREST_CAP: usize = 80;

/// Most triangles the plain far meshes of the big props of one chunk of `CHUNK_SIZE` metres add up to: a
/// forest chunk costs at most 1.2 times the 13,000 of a full chunk of open land before forests.
pub const PROP_TRIS: usize = 16_000;

/// Share of its size a stone on rock ground gains per metre above the sea, and the most times the size of a
/// lowland stone it reaches, unitless: boulders of 2 to 4 m on the high rock, never the size of a hill. Without
/// the ceiling a stone on a plateau 3 km up grew 180 times, taller than the hills around it.
pub const BOULDER: (f32, f32) = (0.06, 3.0);

/// Deepest a standing prop of scale 1 sinks into the finest mesh so it never floats over the coarser meshes its
/// chunk is drawn with farther off, in metres: its base hides in the ground near, and touches it far.
pub const SINK: f32 = 0.8;

/// Least and most lean of a tree off the vertical, rise over run: 1 to 3 degrees, each tree its own way.
pub const LEAN: (f32, f32) = (0.017, 0.052);

/// Share of the room a tree keeps round its trunk that it gives up in a dense forest, unitless.
pub const CLOSE: f32 = 0.45;

/// Least metres between the trunks of two trees, bark to bark: room for the robot, 0.7 m wide, and for the
/// animals that steer between them.
pub const PASS: f32 = 1.4;

/// Share of the plants of a species at each age, unitless: young, grown and old. Grown trees fill a forest,
/// old ones stand among them and saplings fill its gaps.
pub const AGE_SHARE: [f32; 3] = [0.18, 0.52, 0.3];

/// Least and most size of a plant at each age against the typical height of its species, unitless.
pub const AGE_SIZE: [(f32, f32); 3] = [(0.55, 0.8), (0.82, 1.1), (1.05, 1.3)];

/// Share of the old trees that are giants, and the most size a giant reaches against the typical height of
/// its species, unitless.
pub const GIANT: (f32, f32) = (0.12, 1.7);

/// Height of a tree in the open against its species, and how much taller in the densest forest, unitless:
/// trees grown among others reach up for the light.
pub const REACH_UP: (f32, f32) = (0.85, 0.3);

/// Tallest a tree may stand on a world of the gravity of Earth, in metres: the pull of the water column in
/// its wood stops a tree there (Koch and others, 2004, put it at 122 to 130 m). It falls as the gravity
/// rises.
pub const CEILING: f32 = 120.0;

/// Share of the ground the crowns of the densest forest shade from above, unitless.
pub const CLOSURE: f32 = 0.9;

/// Share of the forest density and of the lone trees of open ground each tract keeps, unitless; a tract not
/// listed keeps both whole. Closed forest in the forest tracts, open woods with glades in the woodland and
/// the grassland, thin woods with many lone trees on the savanna, the marsh, the steppe and the shrubland,
/// whose dry air the forest field already thins, few on the badlands and the deserts, and no tree on the
/// tundra and the alpine meadow, whose warm season is too cold for one, <https://en.wikipedia.org/wiki/Tree_line>.
pub const ROOM: [(Tract, [f32; 2]); 15] = [
    (Tract::Rainforest, [1.0, 1.0]),
    (Tract::Forest, [1.0, 1.0]),
    (Tract::BorealForest, [1.0, 1.0]),
    (Tract::Mangrove, [1.0, 1.0]),
    (Tract::Woodland, [0.5, 1.0]),
    (Tract::Savanna, [0.4, 0.9]),
    (Tract::Grassland, [0.5, 1.0]),
    (Tract::Marsh, [0.4, 0.7]),
    (Tract::Steppe, [0.25, 0.8]),
    (Tract::Shrubland, [0.3, 0.8]),
    (Tract::Badlands, [0.1, 0.3]),
    (Tract::Dunes, [0.0, 0.1]),
    (Tract::ColdDesert, [0.0, 0.1]),
    (Tract::Tundra, [0.0, 0.0]),
    (Tract::AlpineMeadow, [0.0, 0.0]),
];

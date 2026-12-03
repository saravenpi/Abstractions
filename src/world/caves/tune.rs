//! Tuning of the caves: where they open, which kind the ground makes and how they stream in.

/// Kelvin of annual mean air under which the ground holds ice caves.
pub const FROST: f32 = 268.0;

/// Volcano height, as a share of the highest mountains, over which the ground holds lava tubes.
pub const CONE: f32 = 0.08;

/// Inland measure under which a cliff stands over the sea.
pub const SHORE: f32 = 0.12;

/// Metres above the sea under which a coastal cliff can hold a sea cave.
pub const SHORE_TOP: f32 = 60.0;

/// Wetness, 1 being the coasts of home, over which wet ground dissolves into karst.
pub const WET: f32 = 0.45;

/// Rise over run from which a slope holds a cliff mouth under an overhang (about 29 degrees).
pub const CLIFF: f32 = 0.55;

/// Rise over run from which a slope holds an arch or a crevice in bare rock (about 14 degrees).
pub const GENTLE: f32 = 0.25;

/// Rise over run from which any rock opens in a crevice (about 35 degrees).
pub const CANYON: f32 = 0.7;

/// Share of caves that are crystal grottos whatever the ground.
pub const VARIETY: f64 = 0.2;

/// Share of the 320 m cells of dry land that try for a cave.
pub const SPAWN_CHANCE: f64 = 0.5;

/// Places tried in one cell for the mouth of its cave: the steepest that suits wins.
pub const TRIES: usize = 6;

/// Metres either side of a place over which its slope is read.
pub const RUN: f32 = 5.0;

/// Metres the player moves before the caves around are looked for again.
pub const RESCAN_M: f64 = 8.0;

/// Built caves put in the world per frame in play: each costs entities and an upload, not geometry.
pub const SPAWNS_PER_FRAME: usize = 1;

/// Metres of air kept between the floor of any cave and the sea level: no cave floods.
pub const DRY: f32 = 1.0;

/// Passes of the quarter, half, quarter blur over the half-sizes of the rings along a cave tube: three
/// spread a change of size over about 2 m of wall on each side of a ring. A count of passes.
pub const EASE: usize = 3;

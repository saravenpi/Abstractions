//! Tuning of the tracts: where the warm season stops trees, bares rock and keeps ice, how much a range
//! upwind dries the air, and how wide each soft border is.
//!
//! The season limits follow the Köppen classes, <https://en.wikipedia.org/wiki/K%C3%B6ppen_climate_classification>:
//! a climate whose warmest month stays under 10 C has no trees (ET), one under 0 C keeps its ice (EF).
//! The tree line itself tracks a growing season near 6 C, <https://en.wikipedia.org/wiki/Tree_line>.

/// Kelvin of the warm season under which no tree stands: the Köppen limit of the tundra, 10 C.
pub const TREE_WARM: f32 = 283.15;

/// Kelvin of the warm season under which the ground is bare rock and scree: 3 C, the top of the tundra.
pub const BARE_WARM: f32 = 276.15;

/// Kelvin of the warm season under which snow never melts and ice lies all year: the ice cap, 0 C.
pub const ICE_WARM: f32 = 273.15;

/// Metres of height over which an alpine meadow fades in below and above the tree line.
pub const ALPINE_BAND: f32 = 150.0;

/// How much more the year swings deep inland than on the coast: the swing is times `1 + 0.6 * inland`.
/// Continental interiors of the Earth swing two to three times more than its coasts,
/// <https://en.wikipedia.org/wiki/Continental_climate>.
pub const CONTINENTAL: f32 = 0.6;

/// Kelvin a slope gains per unit of rise over run facing the equator, and loses facing the pole.
/// Equator-facing slopes are warmer and drier, <https://en.wikipedia.org/wiki/Aspect_(geography)>.
pub const ASPECT_HEAT: f32 = 2.0;

/// Share of its wetness a slope loses per unit of rise over run facing the equator, and gains facing the pole.
pub const ASPECT_DRY: f32 = 0.3;

/// Metres a range upwind must stand over a place to dry it fully.
pub const SHADOW_RISE: f32 = 1500.0;

/// Share of its wetness the lee of a full range keeps out of: the Southern Alps and the Olympics keep 85 to
/// 90 percent of the rain on their windward side, <https://en.wikipedia.org/wiki/Rain_shadow>.
pub const SHADOW_DEPTH: f32 = 0.8;

/// Distance upwind, in radians of arc, at which a range is looked for: a little over half the width of a
/// range, the 255 km of a range on an Earth being 0.04 rad, so the lee of its crest is found.
pub const UPWIND: f64 = 0.025;

/// Metres across the patches of the slow noise that tells two neighbouring tracts of one climate apart.
pub const CHARACTER_SIZE: f64 = 2400.0;

/// Seed number of that noise among the noises of the planet.
pub const CHARACTER_SEED: u32 = 40;

/// Metres of the lattice the slow fields of a place are read on and remembered by: the fields change over
/// kilometres, so a whole chunk reads a few lattice points.
pub const LATTICE: f64 = 32.0;

/// Share of the mountains a volcano must reach for the ground around it to be volcanic, and to be fully so.
pub const CONE: (f32, f32) = (0.03, 0.2);

/// Metres of depth of an impact basin from which its floor is a dark plain, and fully so.
pub const BASIN: (f32, f32) = (-100.0, -800.0);

/// Metres of height from which the ground of an airless world is highland, and fully so.
pub const HIGHLAND: (f32, f32) = (800.0, 2500.0);

/// Metres above the sea under which a flat wet coast is a marsh or a mangrove, fully under the second.
pub const LOWLAND: (f32, f32) = (6.0, 1.0);

/// Height in metres under which steep rock on a coast is a sea cliff.
pub const CLIFF: f32 = 40.0;

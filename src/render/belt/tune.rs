//! Tuning of how rocks and comets are drawn, each value with its unit.

/// Reach of the rock query around the camera, in metres: 200,000 km, where a dark 1 km rock of a
/// belt is about as bright as the faintest star the naked eye sees.
pub const ROCK_REACH: f64 = 2.0e8;

/// Seconds of universe time between two rock queries. Rocks cross under 20 km in that time, a
/// ten-thousandth of the reach.
pub const ASK_EVERY: f64 = 1.0;

/// Share of [`ROCK_REACH`] the camera may move before the rocks are asked again.
pub const ASK_MOVE: f64 = 0.1;

/// Most rocks drawn at once, the nearest. The middle of a real belt holds about a hundred rocks
/// over 10 m in a ball of 200,000 km, nearly all too small and too far to see: the nearest are
/// the ones that can show.
pub const MOST_ROCKS: usize = 64;

/// Faintest apparent magnitude for which a rock too small to see is drawn as a dot: the naked
/// eye's limit.
pub const FAINTEST: f64 = 6.5;

/// Diameter in metres of a body of absolute magnitude 0 and albedo 1: `D = 1329 km / sqrt(p) *
/// 10^(-H / 5)` (Fowler and Chillemi 1992).
pub const MAGNITUDE_SIZE: f64 = 1.329e6;

/// Angular radius in radians of a dot: about a pixel, as the bodies draw far planets.
pub const DOT_ANGLE: f64 = 0.0035;

/// Radius of a coma in metres at unit activity.
pub const COMA: f64 = 2.5e7;

/// Minimum angular coma radius in radians for an awake comet so active comets remain visible
/// from across a star system.
pub const COMA_MIN_ANGLE: f32 = 0.0045;

/// Speed in metres per second at which dust leaves the nucleus sideways, which sets how wide the
/// dust tail spreads with age.
pub const SPREAD: f64 = 120.0;

/// Radius in metres of the ion tail at the nucleus: the width of the coma it grows from.
pub const ION_WIDTH: f64 = 1.6e7;

/// Points along the dust tail.
pub const TAIL_POINTS: usize = 16;

/// Sides of the tube a tail is drawn as.
pub const TAIL_SIDES: u32 = 16;

/// Seconds of universe time between two rebuilds of the tail curves: they change over days.
pub const TAIL_EVERY: f64 = 30.0;

/// Glow scale of a comet coma and tails at unit activity and 1 AU of light.
pub const TAIL_GLOW: f32 = 0.45;

/// Maximum linear glow scalar for a comet coma so perihelion comets stay luminous without flat clipping.
pub const COMA_CAP: f32 = 1.1;

/// Maximum linear glow scalar for a comet tail.
pub const TAIL_CAP: f32 = 0.55;

/// Albedo of a comet nucleus: as dark as charcoal, about 0.04 (Halley, Giotto 1986).
pub const NUCLEUS_ALBEDO: f32 = 0.04;

/// Share of the nucleus albedo each patch may differ by, either way: 0.45 makes the darkest
/// patches 0.55 and the brightest 1.45 times the mean, as bare ice shows against dust.
pub const NUCLEUS_PATCH: f32 = 0.45;

/// Seed of the albedo patches of a nucleus, the same mottling for every comet.
pub const NUCLEUS_SEED: u64 = 0x5EED_C03E;

/// Jets per comet: the streams of gas and dust that the sunlit side of the nucleus throws out.
pub const JETS: u32 = 3;

/// Angle in radians between a jet and the direction of the star: about 50 degrees.
pub const JET_TILT: f64 = 0.9;

/// Length of a jet as a share of the coma radius at its activity: a fifth of the coma.
pub const JET_REACH: f64 = 0.2;

/// Width of a jet at its tip, as a share of its length.
pub const JET_WIDTH: f64 = 0.08;

/// Distance from the nucleus centre where a jet starts, in nucleus radii: just above the surface.
pub const JET_START: f64 = 1.2;

/// Glow scale of a jet, relative to the brightness of a tail.
pub const JET_GLOW: f32 = 0.5;

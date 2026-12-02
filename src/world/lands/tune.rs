//! Tuning of the strata the colour lays over the open ground of a known place: bare rock, scree, lasting
//! snow and ground soaked by the sea.
//!
//! The slope limits follow the mechanics of loose ground: dry scree rests at its angle of repose, 30 to
//! 37 degrees, <https://en.wikipedia.org/wiki/Angle_of_repose>, and snow slides off slopes past about
//! 45 degrees, <https://en.wikipedia.org/wiki/Avalanche>.

/// Slope angle in degrees from the horizontal above which ground is rock, the `ROCK_SLOPE` of 1 in
/// `surface.rs`. Unit: degrees.
pub const ROCK_ANGLE: f32 = 45.0;

/// Width in degrees of the band around [`ROCK_ANGLE`] over which ground turns to rock by a smooth step, so a
/// hillside of small cliffs reads as a rock-tinted slope and not as single triangles of rock. Unit: degrees.
pub const ROCK_BAND: f32 = 20.0;

/// Share of the alpine band of the lines over which the rock and the snow fade in around their lines, so
/// no height draws a straight edge across a range. A share of 1.
pub const FADE: f32 = 0.5;

/// Least half width of that fade, for the small worlds whose lines are a few metres apart. Unit: metres.
pub const FADE_LEAST: f32 = 3.0;

/// How far, in fade widths, the snow line drops on flat ground and rises on steep ground: snow lies on
/// ledges and in hollows and slides off faces. A share of the fade width.
pub const SHED: f32 = 1.2;

/// Slopes, rise over run, between which the snow line moves from its flat to its steep height: 14 to
/// 45 degrees.
pub const SHED_SLOPE: (f32, f32) = (0.25, 1.0);

/// Slopes, rise over run, over which lasting snow lets go entirely: from 42 to 54 degrees.
pub const HOLD: (f32, f32) = (0.9, 1.4);

/// Slopes, rise over run, of scree: rising from 19 to 31 degrees, falling from 37 to 44 degrees, so it
/// lies at its angle of repose and gives way to rock above.
pub const REPOSE: [f32; 4] = [0.35, 0.6, 0.75, 0.95];

/// Slopes, rise over run, of the ground over a region grid step of 125 m at which a place has cliffs
/// near enough to shed scree, and fully so.
pub const CRAG: (f32, f32) = (0.35, 0.8);

/// Share of the sand colour in scree: broken rock lies paler and mixed with grit. A share of 1.
pub const SCREE_SAND: f32 = 0.3;

/// Factor on the colour of scree: loose stone is lighter than the face it fell from. A factor.
pub const SCREE_LIGHT: f32 = 1.06;

/// Metres above the sea up to which the sea soaks the ground, the swash zone of a beach. Unit: metres.
pub const SOAK: f32 = 1.0;

/// Share of its value soaked ground loses: wet sand is about a fifth darker than dry. A share of 1.
pub const SOAK_DARK: f32 = 0.2;

/// Share of its value the ground gains or loses with the slow character of the place, from -1 to 1: the
/// colour masses a few kilometres wide that keep a large plain from reading as one flat paint. A share
/// of 1.
pub const MASS: f32 = 0.04;

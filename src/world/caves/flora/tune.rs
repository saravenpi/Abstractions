//! Tuning of the giant fungi of a cave: the shape of their caps and stems and how a cluster varies.

/// Sides around the cap of a fungus: few enough that its facets show, as the game draws its life. A count.
pub const SIDES: usize = 12;

/// Rings of the upper face of a cap from its crown to its rim. A count.
pub const RINGS: usize = 5;

/// Height of the crown of a cap over the top of its stem, as a share of its radius. Unit: none.
pub const DOME: f32 = 0.42;

/// How far the rim of a cap curls down under the top of its stem, as a share of its radius. Unit: none.
pub const DROOP: f32 = 0.12;

/// Depth of the gills under a cap, as a share of its radius, every other side deeper so the gills ridge.
/// Unit: none.
pub const GILL_DEPTH: f32 = 0.07;

/// Share of the radius of a cap where the gills run from, out from the stem. Unit: none.
pub const GILL_INNER: f32 = 0.2;

/// Radius of the foot of a stem, its bulb, and of its top, as shares of the radius of its cap. The foot
/// is the one `feet::fungus_foot` seats. Unit: none.
pub const STEM: (f32, f32) = (0.22, 0.13);

/// Most lean of a fungus from the upright, as the tangent of its angle: about 12 degrees. Unit: none.
pub const TILT: f32 = 0.22;

/// Most sideways bow of a stem at its middle, as a share of its height. Unit: none.
pub const BEND: f32 = 0.12;

/// Most small fungi growing at the foot of a giant one, and the least and most of its size they take.
/// A count, and shares.
pub const KIN: (u32, f32, f32) = (3, 0.25, 0.55);

/// Most a fungus shifts the colour of its kind, up or down, as a share. Unit: none.
pub const TINT: f32 = 0.12;

/// Share of the colour of a cap its gills and the underside keep: they are in the shade. Unit: none.
pub const UNDER: f32 = 0.45;

/// Share of the glow of the cave flora the upper face of a cap and its stem give; the gills give all of
/// it. Unit: none.
pub const CAP_GLOW: f32 = 0.18;

/// The pale colour a stem takes, in linear RGB, mixed with the colour of its cap by [`STEM_PALE`].
pub const BONE: [f32; 3] = [0.62, 0.58, 0.5];

/// Share of [`BONE`] in the colour of a stem. Unit: none.
pub const STEM_PALE: f32 = 0.65;

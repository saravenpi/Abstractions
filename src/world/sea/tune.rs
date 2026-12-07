//! Tuning of how the sea looks: how fast the water takes the light, how it meets the shore, and where the
//! terrain starts to paint it. `offing.wesl` and `water.wesl` hold the same numbers, and tests keep them
//! equal. The numbers only the shaders use serve the CPU twins of the tests.

use bevy::math::Vec3;

/// Light each metre of water takes away, red, green and blue, in 1/m: the Beer-Lambert extinction of clear
/// coastal water. Pure water absorbs about 0.45/m at 680 nm, 0.06/m at 550 nm and 0.01/m at 450 nm (Pope
/// and Fry 1997); scattering and what floats in coastal water add the rest. Red is gone in two metres,
/// green and blue light the bed to about six, and from twelve the water is its own deep colour.
/// `OFFING_EXTINCTION` in `offing.wesl`.
pub const EXTINCTION: Vec3 = Vec3::new(0.40, 0.17, 0.16);

/// Index of refraction of water, a ratio: the view bends toward the vertical under the surface, so a
/// grazing look still crosses the water at most 1.5 times its depth. `OFFING_IOR` in `offing.wesl`.
pub const IOR: f32 = 1.333;

/// How fast the light the water scatters back turns from its shallow tint to its deep colour along the path
/// of the light through it, in 1/m. `OFFING_SCATTER_RATE` in `offing.wesl`.
pub const SCATTER_RATE: f32 = 0.5;

/// Linear albedo of the bed the near sea takes to lie under it, a pale sand. The near sea blends over the bed
/// with one alpha for all three channels, so it adds what the per-channel absorption would leave of this bed
/// on top: over sand the shallows come out as the terrain draws them from afar. `BED` in `water.wesl`.
#[cfg(test)]
pub const BED: Vec3 = Vec3::new(0.45, 0.38, 0.26);

/// Least depth in metres over which the water fades in at the waterline, so the edge of the sea is soft:
/// one pixel wider where the shore is steep on screen. `OFFING_EDGE` in `offing.wesl`.
#[cfg(test)]
pub const EDGE: f32 = 0.08;

/// Height in metres above sea level up to which the shore is wet and darker: the reach of the swash.
/// `OFFING_WET_HEIGHT` in `offing.wesl`.
#[cfg(test)]
pub const WET_HEIGHT: f32 = 0.4;

/// Depth in metres under sea level below which the ground is no longer drawn wet, so a cave floor deep
/// under the sea keeps its colour. `OFFING_WET_FLOOR` in `offing.wesl`.
#[cfg(test)]
pub const WET_FLOOR: f32 = 1.5;

/// Share of its light wet sand keeps, a ratio: wet sand reflects about half what dry sand does (Angstrom,
/// 0.09 against 0.18). `OFFING_WET_DARK` in `offing.wesl`.
#[cfg(test)]
pub const WET_DARK: f32 = 0.55;

/// Share of the hand-over distance from which the terrain paints the sea itself, a ratio: it paints all of
/// it before the near sea starts to fade out at `HAND_SOFT`, so no bare bed shows through the fade.
/// `OFFING_PAINT_START` in `offing.wesl`.
#[cfg(test)]
pub const PAINT_START: f32 = 0.75;

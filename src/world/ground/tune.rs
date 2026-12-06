//! Tuning of the ground materials: how large a texture lies on the ground, how far each scale of it shows and
//! where the ground turns to its plain colour.

/// Side of one repeat of each ground material on the ground, in the order of `lands::KINDS`: rock, cliff,
/// soil, sand, grass, snow, scree, beach. The photographed sets cover about 2 m; a rock face reads larger.
/// Each is a power of two that divides [`PERIOD`]. Unit: metres.
pub const TILES: [f32; 8] = [4.0, 8.0, 2.0, 2.0, 2.0, 4.0, 2.0, 4.0];

/// Factor from the near repeat of a material to its far one, the vista scale that keeps the middle distance
/// from repeating. A power of two. A factor.
pub const FAR: f32 = 8.0;

/// Period of the planet frame the shader wraps its texture coordinates by, so they keep their precision on a
/// planet of any size: a whole number of far repeats of every material and of every noise cell. Unit: metres.
pub const PERIOD: f64 = 4096.0;

/// Distances from the camera between which the near scale gives way to the far one. Unit: metres.
pub const NEAR_TO_FAR: (f32, f32) = (12.0, 48.0);

/// Distances from the camera between which the detail of the materials fades and the ground keeps only its
/// colour, which is the mean of the same materials. Unit: metres.
pub const TO_PLAIN: (f32, f32) = (600.0, 2400.0);

/// Most anisotropic samples a texel of the ground takes at a grazing view. A count.
pub const ANISOTROPY: u16 = 16;

/// Least perceptual roughness of dry ground, on the terrain near and far and on the ball of the planet: dry soil,
/// sand, grass and rock are matte from any distance, and only the soaked foot of a beach shines.
/// `GROUND_MATTE` in `layers.wesl`. A perceptual roughness, from 0 to 1.
#[cfg(test)]
pub const MATTE: f32 = 0.8;
/// Width of one grain of the host rock of a stone and of the fine relief that bumps its faces. The
/// `GRAIN_CELL` of `ground/stone.wesl`. Unit: metres.
#[cfg(test)]
pub const GRAIN_CELL: f32 = 0.05;

/// Depth of the fine relief of a stone face, which tilts its normal. The `BUMP` of `ground/stone.wesl`.
/// Unit: metres.
#[cfg(test)]
pub const BUMP: f32 = 0.006;

/// Width of one cell of the noise whose middle line draws an ore vein through host rock. The `VEIN_CELL`
/// of `ground/stone.wesl`. Unit: metres.
#[cfg(test)]
pub const VEIN_CELL: f32 = 0.6;

/// Half width of an ore vein, as a share of the noise it follows. The `VEIN_WIDTH` of
/// `ground/stone.wesl`. Unit: none.
#[cfg(test)]
pub const VEIN_WIDTH: f32 = 0.05;

/// Side of one speck of ore in host rock, and the share of specks that are ore. The `FLECK_CELL` and
/// `FLECK_SHARE` of `ground/stone.wesl`. Units: metres, none.
#[cfg(test)]
pub const FLECK: (f32, f32) = (0.03, 0.12);

/// Spacing of the growth bands of a banded mineral such as malachite. The `BAND_CELL` of
/// `ground/stone.wesl`. Unit: metres.
#[cfg(test)]
pub const BAND_CELL: f32 = 0.04;

/// Width of one patch of weathered crust. The `CRUST_CELL` of `ground/stone.wesl`. Unit: metres.
#[cfg(test)]
pub const CRUST_CELL: f32 = 0.25;

/// Perceptual roughness of host rock and of weathered crust: both dull. The `HOST_ROUGH` and
/// `CRUST_ROUGH` of `ground/stone.wesl`. Unit: none.
#[cfg(test)]
pub const DULL: (f32, f32) = (0.9, 0.85);

/// Share of a host face that shows ore once its veins and specks are too fine to draw, so a far rock
/// keeps a tint of its ore. The `ORE_MEAN` of `ground/stone.wesl`. Unit: none.
#[cfg(test)]
pub const ORE_MEAN: f32 = 0.08;

/// Distances from the camera between which the grain, veins and relief of a stone fade to its painted
/// faces, before they turn to shimmer. The `FADE` of `ground/stone.wesl`. Unit: metres.
#[cfg(test)]
pub const STONE_FADE: (f32, f32) = (40.0, 120.0);

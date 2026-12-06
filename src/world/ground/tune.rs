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

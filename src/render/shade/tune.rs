//! Tuning constants of the shading by distance. The shader constants of the same names in
//! `daylight.wesl` hold the same numbers, and a test keeps them equal.

/// Share of the last shadow cascade, counted back from its far end, over which the ground shader
/// fades the shadows out, so they end in a fade and not at a line. A share of 1.
pub const SHADOW_FADE: f32 = 0.2;

/// Distances from the camera in metres between which the ground shader fades ambient occlusion
/// out: full up to the first, gone from the second. The effect is made of what is near, and it
/// halos at the seams of far chunks.
pub const OCCLUSION_RANGE: (f32, f32) = (30.0, 90.0);

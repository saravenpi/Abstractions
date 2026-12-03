//! Tuning of the shape of the ring of dust of a stomp.

/// The cross-section of the ridge, from its inner foot to its outer foot: for each ring of vertices,
/// how far out it lies as a share of the half width `WAVE_WIDTH`, how high as a share of the crest
/// height `WAVE_HIGH`, and how opaque as a share of the whole ring. The shoulders round its top, so the
/// crest is a soft swell and not a sharp line.
pub const PROFILE: [(f32, f32, f32); 5] = [
    (-1.0, 0.0, 0.0),
    (-0.45, 0.7, 0.55),
    (0.0, 1.0, 1.0),
    (0.45, 0.7, 0.55),
    (1.0, 0.0, 0.0),
];

/// Rings of vertices across the ridge.
pub const RINGS: usize = PROFILE.len();

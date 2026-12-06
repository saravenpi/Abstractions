//! How the dive tells shapes apart: a factor at one end of its morph.

/// Returns true when `factor` is within `most` of `end`, one frame of morph past the swap, or there
/// is no factor: a mesh with no other shape.
pub fn at(factor: Option<f32>, end: f32, most: f32) -> bool {
    factor.is_none_or(|f| (f - end).abs() <= most)
}

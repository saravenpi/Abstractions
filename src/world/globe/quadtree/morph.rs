//! The morph factor: how far the children of a node have taken its shape, by the distance of the focus.
//!
//! A node splits when the focus comes within its range, the distance at which its cells grow past a
//! fixed size on the screen, and merges a hysteresis farther. Its four children are drawn in between.
//! Over the far end of that range they move onto the grid of the node, in proportion to the distance,
//! so that they are the node, vertex for vertex, when it replaces them. The distance is the straight
//! line from the focus, so the factor follows the height of a climbing focus without a step.

/// Share of the range of a node at which its children start to take its shape: the near edge of
/// their morph. Nearer, they are drawn whole. A share of 1.
///
/// The children of a child are only drawn while that child is within 1.2 of its own range, which
/// keeps it within about 0.78 of the range of the node. It is then still whole, so they can turn
/// into it too.
pub const NEAR: f64 = 0.8;

/// Share of the range of a node at which its children have its shape whole: the far edge of their
/// morph, the distance at which the node splits. A share of 1.
pub const FAR: f64 = 1.0;

/// Returns the morph factor of the children of a node `distance` metres from the focus whose range
/// is `range` metres: 0 up to the near edge, 1 from the far edge, and in proportion in between.
pub fn factor(distance: f64, range: f64) -> f32 {
    let (near, far) = (range * NEAR, range * FAR);
    ((distance - near) / (far - near)).clamp(0.0, 1.0) as f32
}

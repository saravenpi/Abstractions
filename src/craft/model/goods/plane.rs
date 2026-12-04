//! The planes and axes the tables of the goods are laid on.

/// The plane of a view from above: the first coordinate of an outline runs across +X, the second
/// along +Z.
pub(super) const TOP: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

/// The axis that starts at `at` and runs up +Y.
pub(super) const fn up(at: [f32; 3]) -> [[f32; 3]; 2] {
    [at, [0.0, 1.0, 0.0]]
}

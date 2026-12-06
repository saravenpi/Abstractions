//! Checks that the leaves, which stay out of the prepasses, read nothing of them in their main pass: no
//! normal and no ambient occlusion of the scene behind them.

use bevy::pbr::MaterialExtension;

use super::sway::Swaying;

/// The leaves stay out of the prepasses, and their pipeline strips the reads of the prepasses through the
/// shared [`crate::render::own_shading`].
#[test]
fn a_leaf_reads_nothing_of_the_prepasses() {
    assert!(!Swaying::enable_prepass());
    assert!(include_str!("sway.rs").contains("own_shading(descriptor);"));
}

//! Tuning of the crystal clusters: the proportions of a prism, the size of the core of each archetype
//! and where its prisms grow.
//!
//! Slots give a root as a share of the extent of the core (x right, y up, z back, the front is -z),
//! a direction in the frame of the core and a length in body length scales. Only the right one of a
//! pair is listed. The longest prisms stand on the back and the top, the short ones low at the front,
//! so a cluster crowds one side of its core instead of bristling evenly.

use bevy::math::Vec3;

use super::prism::Slot;

/// Width of a prism over its length, unitless: a quartz point runs about four to five times as long as
/// it is wide.
pub const GIRTH: f32 = 0.22;

/// Length of the pointed termination of a prism over its width, unitless.
pub const POINT: f32 = 0.9;

/// Width of a shaft at its end over its width at its root, unitless: a prism barely narrows.
pub const TAPER: f32 = 0.85;

/// Share either way the dice stretch or shorten each prism, unitless.
pub const SPREAD: f32 = 0.15;

/// Extent of the bed of a druse over the body length scale, unitless: low, broad and long, so it sits
/// flat. Its width also follows the build.
pub const BED: Vec3 = Vec3::new(0.7, 0.32, 0.8);

/// Extent of the ball of a geode over the body length scale, unitless. Its width also follows the
/// build.
pub const GEODE: Vec3 = Vec3::new(0.9, 0.8, 0.9);

/// The prisms of a druse: two on the centre line and four pairs, crowded on the back half of the bed,
/// from a tall crown over the rump to a short point low on each flank at the front.
pub const DRUSE: [Slot; 6] = [
    Slot::new(Vec3::new(0.0, 0.5, 0.3), Vec3::new(0.0, 1.0, 0.6), 0.8),
    Slot::new(Vec3::new(0.0, 0.5, -0.05), Vec3::new(0.0, 1.0, 0.1), 0.42),
    Slot::new(Vec3::new(0.18, 0.5, 0.22), Vec3::new(0.35, 1.0, 0.45), 0.62),
    Slot::new(Vec3::new(0.3, 0.42, 0.38), Vec3::new(0.75, 0.8, 0.85), 0.46),
    Slot::new(Vec3::new(0.26, 0.5, 0.02), Vec3::new(0.6, 1.0, 0.05), 0.32),
    Slot::new(Vec3::new(0.42, 0.25, -0.2), Vec3::new(1.0, 0.45, -0.3), 0.2),
];

/// The prisms of a geode: a fan out of its back, from straight up down past its rump, longest up and
/// back, with one short pair forward over the shoulders. Each root lies on the ball along its prism.
pub const GEODE_PRISMS: [Slot; 6] = [
    Slot::new(Vec3::new(0.0, 0.31, 0.39), Vec3::new(0.0, 0.8, 1.0), 0.55),
    Slot::new(Vec3::new(0.0, 0.49, -0.1), Vec3::new(0.0, 1.0, -0.2), 0.32),
    Slot::new(Vec3::new(0.22, 0.39, 0.22), Vec3::new(0.5, 0.9, 0.5), 0.45),
    Slot::new(Vec3::new(0.25, 0.1, 0.42), Vec3::new(0.6, 0.25, 1.0), 0.38),
    Slot::new(
        Vec3::new(0.22, -0.22, 0.39),
        Vec3::new(0.5, -0.5, 0.9),
        0.28,
    ),
    Slot::new(Vec3::new(0.35, 0.3, -0.2), Vec3::new(0.7, 0.6, -0.4), 0.2),
];

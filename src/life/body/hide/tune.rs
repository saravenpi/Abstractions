//! Tuning of the hide: the grid it is grown on, how wide its joints blend, how thin a part may be and
//! which bodies grow one.

/// Cells of the grid along the body length of the near hide: about 4 cm on a 2 m animal, near the
/// 5 cm a feature needs to read at 540 rows.
pub const NEAR_CELLS: f32 = 48.0;

/// Cells of the grid along the body length of the far hide.
pub const FAR_CELLS: f32 = 20.0;

/// Blend radius of a joint of the trunk, the neck or the tail, as a share of the smaller radius of
/// the two parts that meet there.
pub const BLEND: f32 = 0.35;

/// Blend radius of a joint of a limb, as a share of the smaller radius there. Small, so a bent knee
/// keeps its shape under linear blend skinning.
pub const LIMB_BLEND: f32 = 0.25;

/// Blend radius where a neck or a tail leaves the trunk, as a share of the smaller radius there.
/// Large, so the neck widens into the chest and the tail into the haunch.
pub const ROOT_BLEND: f32 = 0.5;

/// Blend radius where a lobe of a slime grows from the lobe under it, as a share of the smaller radius
/// there. The largest of all, so the lobes run into each other as one mass with no crease.
pub const SOFT_BLEND: f32 = 0.9;

/// Blend radius of a mass of muscle or fat with the part it sits on, as a share of the smaller radius
/// of the two. Large, so a shoulder, a haunch or a thigh runs into its part with no crease.
pub const MASS_BLEND: f32 = 0.6;

/// Least share of a point a part holds: a fainter one is dropped and the rest of the point is shared
/// again, so no point drags a part it hardly follows.
pub const FAINT: f32 = 0.03;

/// Most triangles of a far hide. One that comes out larger is grown once more on wider cells: a body
/// with a deep trunk, a sail or many limbs has more surface for its length than the far grid allows
/// for.
pub const FAR_TRIANGLES: usize = 2_400;

/// Thinnest a solid part is drawn, in cells of the grid: thinner ones would fall between samples.
pub const THINNEST: f32 = 1.5;

/// Shortest body in metres that grows a hide: under it an animal is a speck at any distance it is
/// drawn from, and keeps the meshes of its parts.
pub const SHORTEST: f32 = 0.05;

/// Body length in metres under which a near hide is grown on [`SMALL_CELLS`]: a swarm member or an
/// insect is many and small on screen, so it gets fewer triangles than a large animal.
pub const SMALL: f32 = 0.3;

/// Cells of the grid along the body length of the near hide of a body shorter than [`SMALL`]: about
/// 8 mm on a 0.3 m animal, still some 20 cells across its trunk.
pub const SMALL_CELLS: f32 = 36.0;

/// Most corners of the grid of one hide, a cap on its build time for a tall or wide body.
pub const MOST_CORNERS: usize = 160_000;

/// Width of the fall of a joint weight, as a factor of the blend radius of that joint.
pub const SPREAD: f32 = 1.5;

/// Rounding of the edges of a block, as a share of its smallest half extent.
pub const ROUNDING: f32 = 0.35;

/// Empty cells kept around the body on every side of the grid, so the surface never meets its edge.
pub const PAD: f32 = 2.0;

/// Least and most of where a section of a lofted trunk is widest, from 0 on its belly line to 1 on its
/// back line, unitless: outside it one half of the section would be a sliver.
pub const WIDEST: (f32, f32) = (0.25, 0.75);

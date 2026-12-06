//! Where the flora of a cave grows: the vines of its mouth and grotto roofs, the crystal spires and the
//! giant fungi of its floor, each seated on the rock of its tube, see [`Rock::seat`]. The drawn mesh
//! and the colliders both read this one list, so what the player sees is what the player meets.

use bevy::prelude::*;

use super::feet::{crystal_foot, fungus_foot};
use super::rest::Rock;
use crate::universe::hash::{Rng, child};
use crate::world::caves::plan::{CaveBiome, CavePlan, SpineNode};

/// One growth of the flora of a cave, in the cave frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Growth {
    /// A leaf vine hanging from `top` for `len` metres, swaying by `seed`; the second colour when
    /// `second`.
    Vine {
        /// Where it hangs from, on the roof.
        top: Vec3,
        /// Its length in metres.
        len: f32,
        /// The seed of its sway and leaves.
        seed: u64,
        /// True when it takes the second colour.
        second: bool,
    },
    /// A five-sided crystal spire from `base` along the unit `axis`, `radius` wide at its foot and `len`
    /// long.
    Crystal {
        /// The middle of its foot.
        base: Vec3,
        /// The way it grows.
        axis: Vec3,
        /// The radius of its foot and its length, in metres.
        size: (f32, f32),
        /// True when it takes the second colour.
        second: bool,
    },
    /// A giant fungus: a tapered stem `height` metres tall from `base` under a cap `cap` metres wide.
    Fungus {
        /// The middle of the foot of its stem.
        base: Vec3,
        /// The height of its stem and the radius of its cap, in metres.
        size: (f32, f32),
    },
}

/// Returns the level unit vector square to the main tube of `spine` at node `i`, to its right.
fn across(spine: &[SpineNode], i: usize) -> Vec3 {
    let (back, ahead) = (spine[i - 1].pos, spine[(i + 1).min(spine.len() - 1)].pos);
    let flat = Vec2::new(ahead.x - back.x, ahead.z - back.z)
        .normalize_or(Vec2::X)
        .perp();
    Vec3::new(flat.x, 0.0, flat.y)
}

/// Metres from the rock within which a growth must find it under every point of its foot to grow:
/// one with no rock that near hangs over an opening, and does not grow.
const SLACK: f32 = 1.5;

/// Metres into the main tube from its first ring that the vines of the mouth hang: the first ring
/// opens into the mouth, so a ray there may miss the roof.
const INTO: f32 = 0.6;

/// One node of the main tube a growth grows at.
struct Spot {
    /// The node.
    node: SpineNode,
    /// The level unit vector square to the tube there, to its right.
    across: Vec3,
    /// 1 for the right of the way along the floor, -1 for its left.
    side: f32,
}

/// Returns a vine hanging from the roof over `spot`, seated on `rock`, drawn from `rng`, swaying by `seed`.
fn vine_at(rock: &Rock, spot: &Spot, rng: &mut Rng, (seed, second): (u64, bool)) -> Option<Growth> {
    let node = spot.node;
    let off = Vec3::new(rng.unit() as f32 - 0.5, 0.0, rng.unit() as f32 - 0.5) * node.rx * 0.9;
    let near = node.pos + off + Vec3::Y * (node.ry * 0.86);
    let top = rock.fit(near, &[Vec3::ZERO], (Vec3::Y, node.ry * 0.5), SLACK)?;
    let len = 1.4 + rng.unit() as f32 * 2.0;
    Some(Growth::Vine {
        top,
        len,
        seed,
        second,
    })
}

/// Returns a crystal spire beside the way along the floor at `spot`, leaning in, seated on `rock`.
fn crystal_at(rock: &Rock, spot: &Spot, rng: &mut Rng, second: bool) -> Option<Growth> {
    let (node, across, side) = (spot.node, spot.across, spot.side);
    let near = node.pos + across * (side * node.rx * 0.72) - Vec3::Y * (node.ry * 0.38);
    let lean = Vec3::Y.cross(across) * ((rng.unit() as f32 - 0.5) * 0.4);
    let axis = (Vec3::Y - across * (side * 0.35) + lean).normalize();
    let size = (
        0.28 + rng.unit() as f32 * 0.24,
        1.5 + rng.unit() as f32 * 2.1,
    );
    let feet = crystal_foot(Vec3::ZERO, axis, size.0);
    let base = rock.fit(near, &feet, (Vec3::NEG_Y, node.ry * 0.5), SLACK)?;
    Some(Growth::Crystal {
        base,
        axis,
        size,
        second,
    })
}

/// Returns a giant fungus beside the way along the floor at `spot`, seated on `rock`.
fn fungus_at(rock: &Rock, spot: &Spot, rng: &mut Rng) -> Option<Growth> {
    let (node, across, side) = (spot.node, spot.across, spot.side);
    let near = node.pos + across * (side * node.rx * 0.66) - Vec3::Y * (node.ry * 0.42);
    let size = (
        0.9 + rng.unit() as f32 * 1.3,
        0.55 + rng.unit() as f32 * 0.75,
    );
    let feet = fungus_foot(Vec3::ZERO, size.1);
    let base = rock.fit(near, &feet, (Vec3::NEG_Y, node.ry * 0.5), SLACK)?;
    Some(Growth::Fungus { base, size })
}

/// Returns the growth of node `i` of the main tube `spine` of a cave of `biome`, drawn from `seed` and
/// seated on `rock`: a vine hanging from the roof, a crystal or a fungus beside the way along the floor.
fn at_node(
    rock: &Rock,
    biome: CaveBiome,
    spine: &[SpineNode],
    (i, seed): (usize, u64),
) -> Option<Growth> {
    let mut rng = Rng::new(child(seed, 0x1000 + i as u64));
    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
    let spot = Spot {
        node: spine[i],
        across: across(spine, i),
        side,
    };
    match biome {
        CaveBiome::BioluminescentGrotto => {
            let sway = (child(seed, 0x2000 + i as u64), i % 2 == 1);
            vine_at(rock, &spot, &mut rng, sway)
        }
        CaveBiome::CrystalSpire => crystal_at(rock, &spot, &mut rng, i % 3 == 0),
        CaveBiome::MycelialDepths => fungus_at(rock, &spot, &mut rng),
    }
}

/// Returns the eight vines across the roof of the first ring of the main tube of `plan`, seated on `rock`.
fn mouth_vines(rock: &Rock, plan: &CavePlan) -> impl Iterator<Item = Growth> {
    let (first, across) = (plan.main_spine[0], plan.forward().perp());
    let next = plan.main_spine.get(1).map_or(first.pos, |n| n.pos);
    let into = (next - first.pos).with_y(0.0).normalize_or_zero() * INTO;
    (0..8).filter_map(move |k| {
        let side = (k as f32 - 3.5) / 3.5 * 0.8;
        let reach = side * first.rx;
        let rise = Vec3::Y * (first.ry * (1.0 - side * side).sqrt());
        let lip = first.pos + into + Vec3::new(across.x * reach, 0.0, across.y * reach) + rise;
        let top = rock.fit(lip, &[Vec3::ZERO], (Vec3::Y, first.ry * 0.5), SLACK)?;
        let seed = child(plan.seed, 0xE00 + k as u64);
        Some(Growth::Vine {
            top,
            len: 1.4 + (k % 3) as f32 * 0.4,
            seed,
            second: false,
        })
    })
}

/// Returns the growths of the main tube of `plan` past its mouth, seated on `rock`, each with the node of
/// the tube it grows at: the glowing life the lights of the cave shine from.
pub fn tended(rock: &Rock, plan: &CavePlan) -> Vec<(SpineNode, Growth)> {
    let spine = &plan.main_spine;
    let at = |i: usize| at_node(rock, plan.biome, spine, (i, plan.seed)).map(|g| (spine[i], g));
    (2..spine.len()).filter_map(at).collect()
}

/// Returns every growth of the flora of `plan`, seated on the rock of its main tube.
pub fn growths(plan: &CavePlan) -> Vec<Growth> {
    let rock = Rock::of(plan);
    let nodes = tended(&rock, plan).into_iter().map(|(_, growth)| growth);
    mouth_vines(&rock, plan).chain(nodes).collect()
}

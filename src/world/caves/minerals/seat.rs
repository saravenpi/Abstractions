//! The seat of a mineral node on the rock of its cave: the node grows along the way into the cave from
//! its site, and is moved along that way until every corner of the feet of its spires lies in the rock
//! of the built shell, so no spire hangs over a swell of the wall, a roof or the edge of a window.

use bevy::prelude::*;

use super::{NODE_SALT, Site};
use crate::universe::hash::{Rng, child};
use crate::world::caves::flora::rest::Rock;
use crate::world::caves::node::node_foot;
use crate::world::caves::plan::CavePlan;
use crate::world::rocks::RockId;

/// Metres back into the cave from a foot that the ray finding the rock under it starts.
const LIFT: f32 = 0.6;

/// Metres from the rock within which every foot of a node must lie for the node to grow there.
const SLACK: f32 = 0.5;

/// Returns the stable identifier of node number `idx` of the cave of `plan`.
pub fn id_of(plan: &CavePlan, idx: usize) -> RockId {
    RockId(child(plan.seed ^ NODE_SALT, idx as u64))
}

/// Returns the full scale of node `id` growing `depth` metres deep: bigger the deeper it grows.
pub fn scale_of(id: RockId, depth: f32) -> f32 {
    0.7 + Rng::new(id.0).unit() as f32 * 0.5 + (depth / 20.0).min(0.6)
}

/// Returns `site`, node number `idx` of the cave of `plan`, with its foot seated on `rock` along its
/// way into the cave so the feet of its node at full scale lie in the rock; nothing when one of them
/// finds no rock within [`SLACK`], as over an opening or past an edge.
pub fn seated(rock: &Rock, plan: &CavePlan, idx: usize, site: Site) -> Option<Site> {
    let id = id_of(plan, idx);
    let turn = Quat::from_rotation_arc(Vec3::Y, site.inward);
    let scale = scale_of(id, site.depth);
    let feet: Vec<Vec3> = node_foot(site.mineral, id.0)
        .into_iter()
        .map(|p| turn * (p * scale))
        .collect();
    let foot = rock.fit(site.pos, &feet, (-site.inward, LIFT), SLACK)?;
    Some(Site { foot, ..site })
}

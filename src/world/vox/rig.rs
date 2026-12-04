//! A shared test setup: a small planet, the region in the middle of one face, and a hole dug into it.

use std::sync::Arc;

use super::base::Base;
use super::contour::{Lattice, contour};
use super::key::RegionKey;
use super::live::Live;
use super::mend::site_of;
use super::op::Op;
use super::region::holds;
use super::store::Vox;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::globe::{ChunkId, Face};

/// Returns a small planet, quick to sample.
pub fn globe() -> Arc<Globe> {
    Arc::new(Globe::new(9, 6000.0, 22.0))
}

/// Returns the region in the middle of face +Y of `globe`, far from every face edge.
pub fn middle(globe: &Globe) -> RegionKey {
    let level = globe.leaf_level();
    let half = 1u32 << (level - 1);
    RegionKey::of(ChunkId {
        face: Face::PosY,
        level,
        x: half,
        y: half,
    })
}

/// Returns a sphere of `radius` cells whose centre lies `under` cells below the ground at `(x, z)` cells
/// of region `key` of `globe`.
pub fn hole(
    globe: &Arc<Globe>,
    key: RegionKey,
    (x, z): (i32, i32),
    (under, radius): (i32, u16),
) -> Op {
    let ground = Base::of(globe, key, &[]).floor(x as f32, z as f32).round() as i32;
    Op::Sphere {
        centre_q4: [x * 4, (ground - under) * 4, z * 4],
        r_q4: radius * 4,
    }
}

/// Returns the regions of `globe` once a hole six metres wide is dug in the middle of the middle region,
/// with that region brought to life.
pub fn dug(globe: &Arc<Globe>, digs: &Digs) -> (Vox, Live) {
    let key = middle(globe);
    let mut vox = Vox::default();
    let op = hole(globe, key, (64, 64), (2, 6));
    let body = BodyId::default();
    vox.carve(globe, (body, key), op, digs)
        .expect("the middle region is far from every edge");
    let region = vox.region(body, key).expect("the dig opened the region");
    let live = Live::warm(
        globe,
        body,
        (region, vox.feet(body, key)),
        site_of(globe, key),
    );
    (vox, live)
}

/// Returns the surface of every brick `live` draws.
pub fn drawn(live: &Live) -> Vec<Lattice> {
    let held = live
        .bricks
        .keys()
        .filter(|brick| holds(live.foot, bevy::math::IVec2::new(brick.x, brick.z)));
    held.map(|brick| contour(&live.view(*brick), *brick))
        .collect()
}

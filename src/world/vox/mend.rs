//! Keeping the living regions up with their op logs: regions brought to life when their chunk loads, the
//! brick an op hit meshed again in the frame of the op, the others off the main thread and put in place
//! in the fixed step, before the physics reads their colliders.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;

use super::brick::holding;
use super::collide::Kit;
use super::embed::Site;
use super::key::RegionKey;
use super::lit::{Job, Landed, Lit, mesh_all, meshed, warmed};
use super::live::Live;
use super::op::Op;
use super::paint::leaf;
use super::store::Vox;
use crate::world::globe::ChunkId;
use crate::world::mesh::Frame;
use crate::world::rocks::Vein;
use crate::world::scatter::chunk_center;
use crate::world::{Chunks, Globe, Planet};

/// Asks the chunk of a leaf to cut its height field again: the footprint of its region grew.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Recut(pub ChunkId);

/// Returns where the lattice of region `key` of `globe` lies: in the frame its chunk is built in.
pub fn site_of(globe: &Arc<Globe>, key: RegionKey) -> Site {
    let level = globe.leaf_level();
    let (view, coord) = leaf(globe, key);
    let frame = Frame::at(&view, chunk_center(coord));
    Site {
        key,
        level,
        radius: globe.radius(),
        frame,
        vein: Vein::new(globe.record(), globe.seed()),
    }
}

/// Brings to life, off the main thread, every region of the streamed planet whose chunk is loaded,
/// and lets go of those whose chunk went.
pub fn warm(mut lit: ResMut<Lit>, vox: Res<Vox>, planet: Res<Planet>, chunks: Res<Chunks>) {
    let scale = (planet.globe.leaf_level(), planet.globe.radius());
    if lit.body != Some(planet.body) {
        lit.reset(planet.body, scale);
    }
    let level = scale.0;
    lit.regions
        .retain(|key, _| chunks.leaf(key.id(level)).is_some());
    lit.shown
        .retain(|key, _| chunks.leaf(key.id(level)).is_some());
    let pool = AsyncComputeTaskPool::get();
    for (key, region) in vox.regions(planet.body) {
        let started = lit.regions.contains_key(key) || lit.jobs.iter().any(|job| job.key() == *key);
        if started || chunks.leaf(key.id(level)).is_none() {
            continue;
        }
        let (globe, body, region, key) = (planet.globe.clone(), planet.body, region.clone(), *key);
        let feet = vox.feet(body, key);
        let task =
            pool.spawn(async move { warmed(&globe, body, (&region, feet), site_of(&globe, key)) });
        lit.jobs.push(Job::Warm(key, task));
    }
}

/// Returns the brick the newest op with a shape after the first `from` of `ops` lies in.
fn struck(ops: &[Op], from: usize) -> Option<IVec3> {
    let newest = ops.get(from..)?.iter().rev().find_map(Op::shape)?;
    Some(holding((newest.0 + newest.1) / 2))
}

/// Brings living region `key` up to `vox`: the brick the newest op hit, or every brick when its
/// footprint or one beside it grew, meshed now, the others queued. Returns nothing when it must be
/// brought to life again.
fn mend_one(
    lit: &mut Lit,
    kit: &mut Kit,
    (vox, key): (&Vox, RegionKey),
    recut: &mut MessageWriter<Recut>,
) -> Option<()> {
    let (region, feet) = (vox.region(lit.body?, key)?, vox.feet(lit.body?, key));
    let live = lit.regions.get_mut(&key)?;
    if live.applied == region.ops.len() && live.taken == region.taken && live.feet == feet {
        return Some(());
    }
    let (hit, grown) = (struck(&region.ops, live.applied), live.feet != feet);
    let cut = live.foot != region.foot;
    let dirty = live.catch_up((region, feet))?;
    let now = |brick: &IVec3| grown || Some(*brick) == hit;
    let (now, later): (Vec<IVec3>, Vec<IVec3>) = dirty.into_iter().partition(now);
    let shown = lit.shown.entry(key).or_default();
    for brick in now {
        shown.newer(brick, live.applied);
        kit.install(shown, (brick, meshed(&live.view(brick), &live.site, brick)));
    }
    queue(&mut lit.jobs, live, (key, later));
    if cut {
        recut.write(Recut(key.id(live.site.level)));
    }
    Some(())
}

/// Queues the meshing of `bricks` of living region `key` off the main thread.
fn queue(jobs: &mut Vec<Job>, live: &Live, (key, bricks): (RegionKey, Vec<IVec3>)) {
    if bricks.is_empty() {
        return;
    }
    let views: Vec<_> = bricks
        .iter()
        .map(|brick| (*brick, live.view(*brick)))
        .collect();
    let site = live.site;
    let task = AsyncComputeTaskPool::get().spawn(async move { mesh_all(&views, &site) });
    jobs.push(Job::Mesh(key, live.applied, task));
}

/// Brings every living region up to its op log and footprint. A region that must be warmed again drops
/// the meshing it still runs and takes the meshes of its warming, even made from a shorter log.
pub fn mend(mut lit: ResMut<Lit>, vox: Res<Vox>, mut kit: Kit, mut recut: MessageWriter<Recut>) {
    let keys: Vec<RegionKey> = lit.regions.keys().copied().collect();
    for key in keys {
        if mend_one(&mut lit, &mut kit, (&vox, key), &mut recut).is_none() {
            lit.regions.remove(&key);
            lit.jobs.retain(|job| job.key() != key);
            if let Some(shown) = lit.shown.get_mut(&key) {
                shown.fresh.clear();
            }
        }
    }
}

/// Applies one finished warming or meshing job to `lit` and `kit`.
fn apply_landed(lit: &mut Lit, kit: &mut Kit, recut: &mut MessageWriter<Recut>, landed: Landed) {
    let (key, applied, shapes, warm) = match landed {
        Landed::Warm(key, live, shapes) => (key, live.applied, shapes, Some(live)),
        Landed::Mesh(key, applied, shapes) => (key, applied, shapes, None),
    };
    if warm.is_some() {
        lit.shown.entry(key).or_default();
    }
    let Some(shown) = lit.shown.get_mut(&key) else {
        return;
    };
    for shaped in shapes {
        if shown.newer(shaped.0, applied) {
            kit.install(shown, shaped);
        }
    }
    if let Some(live) = warm {
        recut.write(Recut(key.id(live.site.level)));
        lit.regions.insert(key, *live);
    }
}

/// Puts the finished work in place, in the fixed step before the physics reads the colliders: a region
/// brought to life is drawn and its chunk cut, bricks meshed again are swapped in.
pub fn land(mut lit: ResMut<Lit>, mut kit: Kit, mut recut: MessageWriter<Recut>) {
    for job in std::mem::take(&mut lit.jobs) {
        match job.poll() {
            Err(job) => lit.jobs.push(job),
            Ok(landed) => apply_landed(&mut lit, &mut kit, &mut recut, landed),
        }
    }
}

//! Off-thread warming and brick meshing jobs for dug ground regions.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::tasks::futures_lite::future::poll_once;
use bevy::tasks::{Task, block_on};

use super::contour::contour;
use super::embed::{Shape, Site, shape};
use super::key::RegionKey;
use super::live::Live;
use super::region::{Region, holds};
use super::view::View;
use crate::universe::BodyId;
use crate::world::Globe;

/// The surfaces of bricks built off the main thread: none for a brick without one.
pub type Shapes = Vec<(IVec3, Option<Shape>)>;

/// Work on a region running off the main thread.
pub enum Job {
    /// A region brought to life with every brick of its footprint meshed.
    Warm(RegionKey, Task<(Live, Shapes)>),
    /// Bricks of a living region meshed again, from its log when it held this many ops.
    Mesh(RegionKey, usize, Task<Shapes>),
}

/// What a finished job gave.
pub enum Landed {
    /// A region brought to life.
    Warm(RegionKey, Box<Live>, Shapes),
    /// Bricks meshed again, from the log when it held this many ops.
    Mesh(RegionKey, usize, Shapes),
}

impl Job {
    /// Returns the region the job works on.
    pub fn key(&self) -> RegionKey {
        match self {
            Job::Warm(key, _) | Job::Mesh(key, _, _) => *key,
        }
    }

    /// Returns what the job gave once it is done, else the job again.
    pub fn poll(mut self) -> Result<Landed, Job> {
        let landed = match &mut self {
            Job::Warm(key, task) => block_on(poll_once(task))
                .map(|(live, shapes)| Landed::Warm(*key, Box::new(live), shapes)),
            Job::Mesh(key, applied, task) => {
                block_on(poll_once(task)).map(|shapes| Landed::Mesh(*key, *applied, shapes))
            }
        };
        landed.ok_or(self)
    }
}

/// Returns the surface of brick `brick` read through `view`, placed at `site`.
pub fn meshed(view: &View, site: &Site, brick: IVec3) -> Option<Shape> {
    shape(&contour(view, brick), site, view)
}

/// Brings region `key` of `body` on `globe` to life at `site` against footprints `feet` of it and the
/// regions around it, and meshes every brick of its footprint.
pub fn warmed(
    globe: &Arc<Globe>,
    body: BodyId,
    (region, feet): (&Region, [u64; 9]),
    site: Site,
) -> (Live, Shapes) {
    let live = Live::warm(globe, body, (region, feet), site);
    let drawn = live
        .bricks
        .keys()
        .filter(|brick| holds(live.foot, brick.xz()));
    let shapes = drawn.map(|brick| (*brick, meshed(&live.view(*brick), &live.site, *brick)));
    let shapes = shapes.collect();
    (live, shapes)
}

/// Returns the surfaces of `views`, each placed at `site`.
pub fn mesh_all(views: &[(IVec3, View)], site: &Site) -> Shapes {
    views
        .iter()
        .map(|(brick, view)| (*brick, meshed(view, site, *brick)))
        .collect()
}
